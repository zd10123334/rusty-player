// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

//! Universal Symphonia-backed audio container reader (MP3, WAV, FLAC, AAC, M4A, MKV/WebM audio, AIFF).

use crate::audiodecoder;
use crate::container;
use crate::streaming::StreamReader;
use crate::timing::Timestamp;
use byteorder::{LittleEndian, WriteBytesExt};
use libc::{c_double, c_int, c_long};
use std::io::{Read, Seek, SeekFrom};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

struct StreamMediaSource(Box<dyn StreamReader>);

impl Read for StreamMediaSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Seek for StreamMediaSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(pos)
    }
}

impl MediaSource for StreamMediaSource {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.0.total_size())
    }
}

struct DecodedAudioChunk {
    bytes: Vec<u8>,
    pts: Timestamp,
}

pub struct SymphoniaContainerReader {
    sample_rate: f64,
    channels: u16,
    chunks: Vec<DecodedAudioChunk>,
}

impl SymphoniaContainerReader {
    pub fn open(
        reader: Box<dyn StreamReader>,
    ) -> Result<Box<dyn container::ContainerReader + 'static>, ()> {
        let mss = MediaSourceStream::new(Box::new(StreamMediaSource(reader)), Default::default());
        let probed = symphonia::default::get_probe()
            .format(
                &Hint::new(),
                mss,
                &FormatOptions::default(),
                &MetadataOptions::default(),
            )
            .map_err(|_| ())?;

        let mut format = probed.format;
        let track = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or(())?;

        let track_id = track.id;
        let sample_rate = track.codec_params.sample_rate.unwrap_or(44100) as f64;
        let mut channels = track
            .codec_params
            .channels
            .map(|c| c.count() as u16)
            .unwrap_or(0);

        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|_| ())?;

        let mut chunks = Vec::new();
        let mut decoded_frames: i64 = 0;

        while let Ok(packet) = format.next_packet() {
            if packet.track_id() != track_id {
                continue;
            }
            if let Ok(audio_buf) = decoder.decode(&packet) {
                let spec = *audio_buf.spec();
                if channels == 0 {
                    channels = spec.channels.count() as u16;
                }
                let duration = audio_buf.capacity() as u64;
                let mut sample_buf = SampleBuffer::<f32>::new(duration, spec);
                sample_buf.copy_interleaved_ref(audio_buf);
                let samples = sample_buf.samples();
                if samples.is_empty() {
                    continue;
                }
                let mut bytes = Vec::with_capacity(samples.len() * 4);
                for &s in samples {
                    let _ = bytes.write_f32::<LittleEndian>(s);
                }
                let pts = Timestamp {
                    ticks: decoded_frames,
                    ticks_per_second: sample_rate.max(1.0),
                };
                decoded_frames += (samples.len() / (channels.max(1) as usize)) as i64;
                chunks.push(DecodedAudioChunk { bytes, pts });
            }
        }

        if channels == 0 {
            channels = 2;
        }

        Ok(Box::new(Self {
            sample_rate,
            channels,
            chunks,
        }))
    }
}

impl container::ContainerReader for SymphoniaContainerReader {
    fn track_count(&self) -> u16 {
        1
    }

    fn track_by_index<'a>(&'a self, _: u16) -> Box<dyn container::Track + 'a> {
        Box::new(AudioTrackImpl { reader: self })
    }

    fn track_by_number<'a>(&'a self, _: c_long) -> Box<dyn container::Track + 'a> {
        Box::new(AudioTrackImpl { reader: self })
    }
}

#[derive(Clone, Copy)]
struct AudioTrackImpl<'a> {
    reader: &'a SymphoniaContainerReader,
}

impl<'a> container::Track for AudioTrackImpl<'a> {
    fn track_type(&self) -> container::TrackType {
        container::TrackType::Audio
    }

    fn cluster_count(&self) -> Option<c_int> {
        Some(1)
    }

    fn number(&self) -> c_long {
        0
    }

    fn codec(&self) -> Option<Vec<u8>> {
        Some(b"f32l".to_vec())
    }

    fn cluster<'b>(&'b self, cluster_index: i32) -> Result<Box<dyn container::Cluster + 'b>, ()> {
        if cluster_index != 0 {
            return Err(());
        }
        Ok(Box::new(ClusterImpl {
            reader: self.reader,
        }))
    }

    fn as_video_track<'b>(&'b self) -> Result<Box<dyn container::VideoTrack + 'b>, ()> {
        Err(())
    }

    fn as_audio_track<'b>(&'b self) -> Result<Box<dyn container::AudioTrack + 'b>, ()> {
        Ok(Box::new(*self))
    }
}

impl<'a> container::AudioTrack for AudioTrackImpl<'a> {
    fn sampling_rate(&self) -> c_double {
        self.reader.sample_rate
    }

    fn channels(&self) -> u16 {
        self.reader.channels
    }

    fn headers(&self) -> Box<dyn audiodecoder::AudioHeaders> {
        Box::new(audiodecoder::EmptyAudioHeadersImpl)
    }
}

struct ClusterImpl<'a> {
    reader: &'a SymphoniaContainerReader,
}

impl<'a> container::Cluster for ClusterImpl<'a> {
    fn read_frame<'b>(
        &'b self,
        frame_index: i32,
        _: c_long,
    ) -> Result<Box<dyn container::Frame + 'b>, ()> {
        if frame_index < 0 {
            return Err(());
        }
        let chunk = self.reader.chunks.get(frame_index as usize).ok_or(())?;
        Ok(Box::new(FrameImpl { chunk }))
    }
}

struct FrameImpl<'a> {
    chunk: &'a DecodedAudioChunk,
}

impl<'a> container::Frame for FrameImpl<'a> {
    fn len(&self) -> c_long {
        self.chunk.bytes.len() as c_long
    }

    fn read(&self, buffer: &mut [u8]) -> Result<(), ()> {
        if buffer.len() < self.chunk.bytes.len() {
            return Err(());
        }
        buffer[..self.chunk.bytes.len()].copy_from_slice(&self.chunk.bytes);
        Ok(())
    }

    fn track_number(&self) -> c_long {
        0
    }

    fn time(&self) -> Timestamp {
        self.chunk.pts
    }

    fn rendering_offset(&self) -> i64 {
        0
    }
}

pub const CONTAINER_READER: container::RegisteredContainerReader =
    container::RegisteredContainerReader {
        mime_types: &[
            "audio/mpeg",
            "audio/mp3",
            "audio/wav",
            "audio/x-wav",
            "audio/flac",
            "audio/aac",
            "audio/aiff",
            "audio/opus",
            "application/octet-stream",
        ],
        read: SymphoniaContainerReader::open,
    };
