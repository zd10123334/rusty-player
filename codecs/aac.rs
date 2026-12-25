// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::audiodecoder::AudioHeaders;

#[derive(Clone, Debug)]
pub struct AacHeaders {
    pub esds_chunk: Vec<u8>,
}

impl AudioHeaders for AacHeaders {
    fn aac_headers(&self) -> Option<&AacHeaders> {
        Some(self)
    }
}
