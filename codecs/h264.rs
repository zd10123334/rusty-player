// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::videodecoder::VideoHeaders;

/// Constructs an AVCC chunk from a set of decoder headers.
pub fn create_avcc_chunk(headers: &dyn VideoHeaders) -> Vec<u8> {
    let seq_headers = headers.h264_seq_headers().unwrap_or_default();
    let pict_headers = headers.h264_pict_headers().unwrap_or_default();
    if seq_headers.is_empty() || seq_headers[0].len() < 4 {
        return Vec::new();
    }

    let mut avcc = Vec::new();
    avcc.extend_from_slice(&[
        0x01,
        seq_headers[0][1],
        seq_headers[0][2],
        seq_headers[0][3],
        0xff, // 4 bytes per NALU
        (seq_headers.len() as u8) | 0b11100000,
    ]);

    for seq_header in &seq_headers {
        avcc.extend_from_slice(&[(seq_header.len() >> 8) as u8, seq_header.len() as u8]);
        avcc.extend_from_slice(seq_header);
    }

    avcc.push(pict_headers.len() as u8);
    for pict_header in &pict_headers {
        avcc.extend_from_slice(&[(pict_header.len() >> 8) as u8, pict_header.len() as u8]);
        avcc.extend_from_slice(pict_header);
    }

    avcc
}
