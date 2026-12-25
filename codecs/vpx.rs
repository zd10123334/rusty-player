// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::timing::Timestamp;
use crate::videodecoder::{self, DecodedVideoFrame, RgbaVideoFrame, VideoHeaders};

struct RawRgbaVideoDecoder {
    width: u32,
    height: u32,
}

impl RawRgbaVideoDecoder {
    fn new(
        _: &dyn VideoHeaders,
        width: i32,
        height: i32,
    ) -> Result<Box<dyn videodecoder::VideoDecoder + 'static>, ()> {
        if width <= 0 || height <= 0 {
            return Err(());
        }
        Ok(Box::new(Self {
            width: width as u32,
            height: height as u32,
        }))
    }
}

impl videodecoder::VideoDecoder for RawRgbaVideoDecoder {
    fn decode_frame(
        &mut self,
        data: &[u8],
        presentation_time: &Timestamp,
    ) -> Result<Box<dyn DecodedVideoFrame + 'static>, ()> {
        let expected = (self.width as usize) * (self.height as usize) * 4;
        if data.len() < expected {
            return Err(());
        }
        Ok(Box::new(RgbaVideoFrame {
            width: self.width,
            height: self.height,
            rgba: data[..expected].to_vec(),
            pts: *presentation_time,
        }))
    }
}

pub const VIDEO_DECODER: videodecoder::RegisteredVideoDecoder =
    videodecoder::RegisteredVideoDecoder {
        id: *b"RGBA",
        constructor: RawRgbaVideoDecoder::new,
    };
