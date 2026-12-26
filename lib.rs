// Copyright 2015 The Servo Project Developers.
// Enhanced & Modernized for Rusty Player (2026).
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option.

pub mod audiodecoder;
pub mod audioformat;
pub mod container;
pub mod dsp;
pub mod engine;
pub mod installer;
pub mod media_server;
pub mod pixelformat;
pub mod playback;
pub mod streaming;
pub mod timing;
pub mod tools;
pub mod updater;
pub mod videodecoder;

pub mod codecs {
    pub mod aac;
    pub mod h264;
    pub mod symphonia_audio;
    pub mod vorbis;
    pub mod vpx;
}

pub mod containers {
    pub mod gif;
    pub mod mkv;
    pub mod mp4;
    pub mod ogg;
    pub mod symphonia_container;
}
