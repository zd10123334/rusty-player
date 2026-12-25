// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::audiodecoder;
use lewton::audio::{self, PreviousWindowRight};
use lewton::header::{self, CommentHeader, HeaderReadError, IdentHeader, SetupHeader};
use libc::c_int;

pub struct DecodedHeaders {
    pub ident: IdentHeader,
    #[allow(dead_code)]
    pub comment: CommentHeader,
    pub setup: SetupHeader,
}

impl DecodedHeaders {
    pub fn from_encoded(headers: &dyn audiodecoder::AudioHeaders) -> Result<Self, HeaderReadError> {
        if let Some(hdrs) = headers.vorbis_headers() {
            let ident = header::read_header_ident(hdrs.id())?;
            let comment = header::read_header_comment(hdrs.comment())?;
            let setup = header::read_header_setup(
                hdrs.setup(),
                ident.audio_channels,
                (ident.blocksize_0, ident.blocksize_1),
            )?;
            Ok(DecodedHeaders {
                ident,
                comment,
                setup,
            })
        } else {
            Err(HeaderReadError::NotVorbisHeader)
        }
    }
}

#[derive(Clone, Debug)]
pub struct VorbisHeaders {
    pub data: Vec<u8>,
    pub id_size: usize,
    pub comment_size: usize,
}

impl VorbisHeaders {
    pub fn id(&self) -> &[u8] {
        &self.data[0..self.id_size]
    }
    pub fn comment(&self) -> &[u8] {
        &self.data[self.id_size..self.id_size + self.comment_size]
    }
    pub fn setup(&self) -> &[u8] {
        &self.data[self.id_size + self.comment_size..]
    }
}

impl audiodecoder::AudioHeaders for VorbisHeaders {
    fn vorbis_headers(&self) -> Option<&VorbisHeaders> {
        Some(self)
    }
}

struct AudioDecoderInfoImpl {
    headers: DecodedHeaders,
}

impl AudioDecoderInfoImpl {
    pub fn new(
        headers: &dyn audiodecoder::AudioHeaders,
        _: f64,
        _: u16,
    ) -> Box<dyn audiodecoder::AudioDecoderInfo + 'static> {
        let decoded_headers = DecodedHeaders::from_encoded(headers).unwrap();
        Box::new(AudioDecoderInfoImpl {
            headers: decoded_headers,
        })
    }
}

impl audiodecoder::AudioDecoderInfo for AudioDecoderInfoImpl {
    fn create_decoder(self: Box<Self>) -> Box<dyn audiodecoder::AudioDecoder + 'static> {
        Box::new(AudioDecoderImpl {
            headers: self.headers,
            pwr: PreviousWindowRight::new(),
            packet_queue: Vec::new(),
        })
    }
}

struct AudioDecoderImpl {
    headers: DecodedHeaders,
    pwr: PreviousWindowRight,
    packet_queue: Vec<Vec<Vec<i16>>>,
}

impl audiodecoder::AudioDecoder for AudioDecoderImpl {
    fn decode(&mut self, data: &[u8]) -> Result<(), ()> {
        match audio::read_audio_packet(
            &self.headers.ident,
            &self.headers.setup,
            data,
            &mut self.pwr,
        ) {
            Ok(pck) => self.packet_queue.push(pck),
            Err(_) => return Err(()),
        }
        Ok(())
    }

    fn decoded_samples<'b>(
        &'b mut self,
    ) -> Result<Box<dyn audiodecoder::DecodedAudioSamples + 'b>, ()> {
        if self.packet_queue.is_empty() {
            return Err(());
        }
        Ok(Box::new(DecodedAudioSamplesImpl {
            pck_samples: self
                .packet_queue
                .remove(0)
                .into_iter()
                .map(|c| c.into_iter().map(|s| s as f32 / 32768.0).collect())
                .collect(),
        }))
    }

    fn acknowledge(&mut self, _: c_int) {}
}

struct DecodedAudioSamplesImpl {
    pck_samples: Vec<Vec<f32>>,
}

impl audiodecoder::DecodedAudioSamples for DecodedAudioSamplesImpl {
    fn samples(&self, channel: i32) -> Option<&[f32]> {
        if channel < 0 {
            return None;
        }
        self.pck_samples.get(channel as usize).map(|s| s.as_slice())
    }
}

pub const AUDIO_DECODER: audiodecoder::RegisteredAudioDecoder =
    audiodecoder::RegisteredAudioDecoder {
        id: [b'v', b'o', b'r', b'b'],
        constructor: AudioDecoderInfoImpl::new,
    };
