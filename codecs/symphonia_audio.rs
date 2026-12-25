// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::audiodecoder;
use byteorder::{LittleEndian, ReadBytesExt};
use libc::c_int;
use std::io::Cursor;

struct PcmAudioDecoderInfo {
    channels: u16,
}

impl PcmAudioDecoderInfo {
    pub fn new(
        _headers: &dyn audiodecoder::AudioHeaders,
        _sample_rate: f64,
        channels: u16,
    ) -> Box<dyn audiodecoder::AudioDecoderInfo + 'static> {
        Box::new(Self {
            channels: channels.max(1),
        })
    }
}

impl audiodecoder::AudioDecoderInfo for PcmAudioDecoderInfo {
    fn create_decoder(self: Box<Self>) -> Box<dyn audiodecoder::AudioDecoder + 'static> {
        Box::new(PcmAudioDecoder {
            channels: self.channels as usize,
            packet_queue: Vec::new(),
        })
    }
}

struct PcmAudioDecoder {
    channels: usize,
    packet_queue: Vec<Vec<Vec<f32>>>,
}

impl audiodecoder::AudioDecoder for PcmAudioDecoder {
    fn decode(&mut self, data: &[u8]) -> Result<(), ()> {
        if data.is_empty() || data.len() % 4 != 0 {
            return Err(());
        }
        let mut cursor = Cursor::new(data);
        let total_samples = data.len() / 4;
        let frames = total_samples / self.channels;
        let mut planar = vec![Vec::with_capacity(frames); self.channels];
        for _ in 0..frames {
            for ch in 0..self.channels {
                let sample = cursor.read_f32::<LittleEndian>().map_err(|_| ())?;
                planar[ch].push(sample);
            }
        }
        self.packet_queue.push(planar);
        Ok(())
    }

    fn decoded_samples<'a>(
        &'a mut self,
    ) -> Result<Box<dyn audiodecoder::DecodedAudioSamples + 'a>, ()> {
        if self.packet_queue.is_empty() {
            return Err(());
        }
        Ok(Box::new(PcmDecodedSamples {
            planar: self.packet_queue.remove(0),
        }))
    }

    fn acknowledge(&mut self, _sample_count: c_int) {}
}

struct PcmDecodedSamples {
    planar: Vec<Vec<f32>>,
}

impl audiodecoder::DecodedAudioSamples for PcmDecodedSamples {
    fn samples(&self, channel: i32) -> Option<&[f32]> {
        if channel < 0 {
            return None;
        }
        self.planar.get(channel as usize).map(|v| v.as_slice())
    }
}

pub const AUDIO_DECODER_PCM: audiodecoder::RegisteredAudioDecoder =
    audiodecoder::RegisteredAudioDecoder {
        id: *b"f32l",
        constructor: PcmAudioDecoderInfo::new,
    };
