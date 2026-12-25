// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::codecs::aac::AacHeaders;
use crate::codecs::vorbis::{self, VorbisHeaders};
use libc::c_int;

pub trait AudioHeaders {
    fn vorbis_headers(&self) -> Option<&VorbisHeaders> {
        None
    }
    fn aac_headers(&self) -> Option<&AacHeaders> {
        None
    }
    fn raw_extra_data(&self) -> Option<&[u8]> {
        None
    }
}

pub trait AudioDecoderInfo {
    fn create_decoder(self: Box<Self>) -> Box<dyn AudioDecoder + 'static>;
}

pub trait AudioDecoder {
    fn decode(&mut self, data: &[u8]) -> Result<(), ()>;
    fn decoded_samples<'a>(&'a mut self) -> Result<Box<dyn DecodedAudioSamples + 'a>, ()>;
    fn acknowledge(&mut self, sample_count: c_int);
}

pub trait DecodedAudioSamples {
    fn samples(&self, channel: i32) -> Option<&[f32]>;
}

/// For codecs that require no headers, or as a placeholder.
#[derive(Copy, Clone)]
pub struct EmptyAudioHeadersImpl;

impl AudioHeaders for EmptyAudioHeadersImpl {}

#[derive(Clone)]
pub struct RawAudioHeadersImpl {
    pub extra: Vec<u8>,
}

impl AudioHeaders for RawAudioHeadersImpl {
    fn raw_extra_data(&self) -> Option<&[u8]> {
        Some(&self.extra)
    }
}

#[allow(missing_copy_implementations)]
pub struct RegisteredAudioDecoder {
    pub id: [u8; 4],
    pub constructor: fn(
        headers: &dyn AudioHeaders,
        sample_rate: f64,
        channels: u16,
    ) -> Box<dyn AudioDecoderInfo + 'static>,
}

impl RegisteredAudioDecoder {
    pub fn get(codec_id: &[u8]) -> Result<&'static RegisteredAudioDecoder, ()> {
        for decoder in AUDIO_DECODERS.iter() {
            if decoder.id == codec_id {
                return Ok(decoder);
            }
        }
        Err(())
    }

    pub fn new(
        &self,
        headers: &dyn AudioHeaders,
        sample_rate: f64,
        channels: u16,
    ) -> Box<dyn AudioDecoderInfo + 'static> {
        (self.constructor)(headers, sample_rate, channels)
    }

    pub fn id(&self) -> [u8; 4] {
        self.id
    }
}

pub static AUDIO_DECODERS: [RegisteredAudioDecoder; 2] = [
    vorbis::AUDIO_DECODER,
    crate::codecs::symphonia_audio::AUDIO_DECODER_PCM,
];
