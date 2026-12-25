// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

//! Pure-Rust Ogg Vorbis container support using `ogg` + `lewton`.

use crate::audiodecoder;
use crate::codecs::vorbis::VorbisHeaders;
use crate::container;
use crate::streaming::StreamReader;
use crate::timing::Timestamp;
use libc::{c_double, c_int, c_long};
use ogg::PacketReader;

struct OggPacketData {
    bytes: Vec<u8>,
    pts: Timestamp,
}

pub struct ContainerReaderImpl {
    sample_rate: f64,
    channels: u16,
    headers: VorbisHeaders,
    packets: Vec<OggPacketData>,
}

impl ContainerReaderImpl {
    pub fn new(
        reader: Box<dyn StreamReader>,
    ) -> Result<Box<dyn container::ContainerReader + 'static>, ()> {
        let mut pck_reader = PacketReader::new(reader);
        let id_pck = pck_reader.read_packet().map_err(|_| ())?.ok_or(())?;
        let comment_pck = pck_reader.read_packet().map_err(|_| ())?.ok_or(())?;
        let setup_pck = pck_reader.read_packet().map_err(|_| ())?.ok_or(())?;

        let ident = lewton::header::read_header_ident(&id_pck.data).map_err(|_| ())?;
        let sample_rate = ident.audio_sample_rate as f64;
        let channels = ident.audio_channels as u16;

        let mut hdr_data = Vec::with_capacity(
            id_pck.data.len() + comment_pck.data.len() + setup_pck.data.len(),
        );
        hdr_data.extend_from_slice(&id_pck.data);
        hdr_data.extend_from_slice(&comment_pck.data);
        hdr_data.extend_from_slice(&setup_pck.data);

        let headers = VorbisHeaders {
            data: hdr_data,
            id_size: id_pck.data.len(),
            comment_size: comment_pck.data.len(),
        };

        let mut packets = Vec::new();
        while let Some(pck) = pck_reader.read_packet().map_err(|_| ())? {
            let gp = pck.absgp_page() as i64;
            packets.push(OggPacketData {
                bytes: pck.data,
                pts: Timestamp {
                    ticks: gp.max(0),
                    ticks_per_second: sample_rate.max(1.0),
                },
            });
        }

        Ok(Box::new(Self {
            sample_rate,
            channels,
            headers,
            packets,
        }))
    }
}

impl container::ContainerReader for ContainerReaderImpl {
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
    reader: &'a ContainerReaderImpl,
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
        Some(b"vorb".to_vec())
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
        Box::new(self.reader.headers.clone())
    }
}

struct ClusterImpl<'a> {
    reader: &'a ContainerReaderImpl,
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
        let packet = self.reader.packets.get(frame_index as usize).ok_or(())?;
        Ok(Box::new(FrameImpl { packet }))
    }
}

struct FrameImpl<'a> {
    packet: &'a OggPacketData,
}

impl<'a> container::Frame for FrameImpl<'a> {
    fn len(&self) -> c_long {
        self.packet.bytes.len() as c_long
    }

    fn read(&self, buffer: &mut [u8]) -> Result<(), ()> {
        if buffer.len() < self.packet.bytes.len() {
            return Err(());
        }
        buffer[..self.packet.bytes.len()].copy_from_slice(&self.packet.bytes);
        Ok(())
    }

    fn track_number(&self) -> c_long {
        0
    }

    fn time(&self) -> Timestamp {
        self.packet.pts
    }

    fn rendering_offset(&self) -> i64 {
        0
    }
}

pub const CONTAINER_READER: container::RegisteredContainerReader =
    container::RegisteredContainerReader {
        mime_types: &["audio/ogg", "application/ogg"],
        read: ContainerReaderImpl::new,
    };
