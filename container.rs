// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::audiodecoder;
use crate::containers::{gif, mkv, mp4, ogg, symphonia_container};
use crate::pixelformat::PixelFormat;
use crate::streaming::StreamReader;
use crate::timing::Timestamp;
use crate::videodecoder;

use libc::{c_double, c_int, c_long};
use std::path::Path;
use std::str;

pub trait ContainerReader {
    fn track_count(&self) -> u16;
    fn track_by_index<'a>(&'a self, index: u16) -> Box<dyn Track + 'a>;
    fn track_by_number<'a>(&'a self, number: c_long) -> Box<dyn Track + 'a>;
}

pub trait Track {
    fn track_type(&self) -> TrackType;
    fn cluster_count(&self) -> Option<c_int>;
    fn number(&self) -> c_long;
    fn codec(&self) -> Option<Vec<u8>>;
    fn cluster<'a>(&'a self, cluster_index: i32) -> Result<Box<dyn Cluster + 'a>, ()>;
    fn as_video_track<'a>(&'a self) -> Result<Box<dyn VideoTrack + 'a>, ()>;
    fn as_audio_track<'a>(&'a self) -> Result<Box<dyn AudioTrack + 'a>, ()>;
}

pub trait VideoTrack: Track {
    fn width(&self) -> u16;
    fn height(&self) -> u16;
    fn frame_rate(&self) -> c_double;
    fn pixel_format(&self) -> PixelFormat<'static>;
    fn headers(&self) -> Box<dyn videodecoder::VideoHeaders>;
}

pub trait AudioTrack: Track {
    fn sampling_rate(&self) -> c_double;
    fn channels(&self) -> u16;
    fn headers(&self) -> Box<dyn audiodecoder::AudioHeaders>;
}

pub trait Cluster {
    fn read_frame<'a>(
        &'a self,
        frame_index: i32,
        track_number: c_long,
    ) -> Result<Box<dyn Frame + 'a>, ()>;
}

pub trait Frame {
    fn len(&self) -> c_long;
    fn read(&self, buffer: &mut [u8]) -> Result<(), ()>;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn track_number(&self) -> c_long;
    fn time(&self) -> Timestamp;
    fn rendering_offset(&self) -> i64;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackType {
    Video,
    Audio,
    Other,
}

pub trait TrackExt {
    fn debug(&self) -> String;
}

impl<'a, 'b> TrackExt for &'a (dyn Track + 'b) {
    fn debug(&self) -> String {
        let mut result = format!("Track {}\n", self.number());
        result.push_str(&format!("  Type: {:?}\n", self.track_type()));
        if let Some(codec) = self.codec() {
            if let Ok(codec) = str::from_utf8(&codec) {
                result.push_str(&format!("  Codec: {}\n", codec));
            }
        }

        match self.track_type() {
            TrackType::Video => {
                if let Ok(video_track) = self.as_video_track() {
                    result.push_str(&format!("  Width: {}\n", video_track.width()));
                    result.push_str(&format!("  Height: {}\n", video_track.height()));
                    result.push_str(&format!("  Frame Rate: {}\n", video_track.frame_rate()));
                    if let Some(cluster_count) = video_track.cluster_count() {
                        result.push_str(&format!("  Cluster Count: {}\n", cluster_count));
                    }
                }
            }
            TrackType::Audio => {
                if let Ok(audio_track) = self.as_audio_track() {
                    result.push_str(&format!("  Channels: {}\n", audio_track.channels()));
                    result.push_str(&format!("  Rate: {}\n", audio_track.sampling_rate()));
                    if let Some(cluster_count) = audio_track.cluster_count() {
                        result.push_str(&format!("  Cluster Count: {}\n", cluster_count));
                    }
                }
            }
            _ => {}
        }
        result
    }
}

#[allow(missing_copy_implementations)]
pub struct RegisteredContainerReader {
    pub mime_types: &'static [&'static str],
    pub read: fn(reader: Box<dyn StreamReader>) -> Result<Box<dyn ContainerReader + 'static>, ()>,
}

impl RegisteredContainerReader {
    pub fn get(mime_type: &str) -> Result<&'static RegisteredContainerReader, ()> {
        for container_reader in CONTAINER_READERS.iter() {
            if container_reader
                .mime_types
                .iter()
                .any(|mime| mime.eq_ignore_ascii_case(mime_type))
            {
                return Ok(container_reader);
            }
        }
        Err(())
    }

    pub fn new(
        &self,
        reader: Box<dyn StreamReader>,
    ) -> Result<Box<dyn ContainerReader + 'static>, ()> {
        (self.read)(reader)
    }

    pub fn mime_types(&self) -> &'static [&'static str] {
        self.mime_types
    }
}

/// Infers a MIME type from a file path extension.
pub fn guess_mime_from_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("mp4") | Some("m4v") => "video/mp4",
        Some("m4a") => "audio/mp4",
        Some("mov") | Some("qt") => "video/quicktime",
        Some("mkv") => "video/x-matroska",
        Some("webm") => "video/webm",
        Some("avi") => "video/x-msvideo",
        Some("wmv") => "video/x-ms-wmv",
        Some("flv") => "video/x-flv",
        Some("ts") | Some("mts") | Some("m2ts") => "video/mp2t",
        Some("mpg") | Some("mpeg") => "video/mpeg",
        Some("gif") => "image/gif",
        Some("ogg") | Some("oga") => "audio/ogg",
        Some("opus") => "audio/opus",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("flac") => "audio/flac",
        Some("aac") => "audio/aac",
        Some("aiff") | Some("aif") => "audio/aiff",
        _ => "application/octet-stream",
    }
}

pub static CONTAINER_READERS: [RegisteredContainerReader; 5] = [
    gif::CONTAINER_READER,
    ogg::CONTAINER_READER,
    mkv::CONTAINER_READER,
    mp4::CONTAINER_READER,
    symphonia_container::CONTAINER_READER,
];
