// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::containers::gif;
use crate::pixelformat::PixelFormat;
use crate::timing::Timestamp;
use libc::{c_int, c_uint};

pub trait VideoDecoder {
    fn decode_frame(
        &mut self,
        data: &[u8],
        presentation_time: &Timestamp,
    ) -> Result<Box<dyn DecodedVideoFrame + 'static>, ()>;
}

pub trait VideoHeaders {
    fn h264_seq_headers(&self) -> Option<Vec<&[u8]>> {
        None
    }
    fn h264_pict_headers(&self) -> Option<Vec<&[u8]>> {
        None
    }
}

pub trait DecodedVideoFrame: Send {
    fn width(&self) -> c_uint;
    fn height(&self) -> c_uint;
    fn stride(&self, plane_index: usize) -> c_int;
    fn presentation_time(&self) -> Timestamp;
    fn pixel_format(&self) -> PixelFormat<'_>;
    fn lock<'a>(&'a self) -> Box<dyn DecodedVideoFrameLockGuard + 'a>;
}

pub trait DecodedVideoFrameLockGuard {
    fn pixels(&self, plane_index: usize) -> &[u8];
}

/// Owned RGBA32 video frame for hardware-accelerated rendering and screenshots.
#[derive(Clone, Debug)]
pub struct RgbaVideoFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub pts: Timestamp,
}

struct RgbaLockGuard<'a> {
    rgba: &'a [u8],
}

impl<'a> DecodedVideoFrameLockGuard for RgbaLockGuard<'a> {
    fn pixels(&self, _plane_index: usize) -> &[u8] {
        self.rgba
    }
}

impl DecodedVideoFrame for RgbaVideoFrame {
    fn width(&self) -> c_uint {
        self.width
    }

    fn height(&self) -> c_uint {
        self.height
    }

    fn stride(&self, _plane_index: usize) -> c_int {
        (self.width * 4) as c_int
    }

    fn presentation_time(&self) -> Timestamp {
        self.pts
    }

    fn pixel_format(&self) -> PixelFormat<'_> {
        PixelFormat::Rgba32
    }

    fn lock<'a>(&'a self) -> Box<dyn DecodedVideoFrameLockGuard + 'a> {
        Box::new(RgbaLockGuard { rgba: &self.rgba })
    }
}

/// For codecs that require no headers, or as a placeholder.
#[derive(Copy, Clone)]
pub struct EmptyVideoHeadersImpl;

impl VideoHeaders for EmptyVideoHeadersImpl {}

#[allow(missing_copy_implementations)]
pub struct RegisteredVideoDecoder {
    pub id: [u8; 4],
    pub constructor: fn(
        headers: &dyn VideoHeaders,
        width: i32,
        height: i32,
    ) -> Result<Box<dyn VideoDecoder + 'static>, ()>,
}

impl RegisteredVideoDecoder {
    pub fn get(codec_id: &[u8]) -> Result<&'static RegisteredVideoDecoder, ()> {
        for decoder in VIDEO_DECODERS.iter() {
            if decoder.id == codec_id {
                return Ok(decoder);
            }
        }
        Err(())
    }

    pub fn new(
        &self,
        headers: &dyn VideoHeaders,
        width: i32,
        height: i32,
    ) -> Result<Box<dyn VideoDecoder + 'static>, ()> {
        (self.constructor)(headers, width, height)
    }

    pub fn id(&self) -> [u8; 4] {
        self.id
    }
}

pub static VIDEO_DECODERS: [RegisteredVideoDecoder; 2] = [
    gif::VIDEO_DECODER,
    crate::codecs::vpx::VIDEO_DECODER,
];
