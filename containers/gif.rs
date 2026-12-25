// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

//! Pure-Rust (Animated) GIF container & video codec support.

use crate::container;
use crate::pixelformat::PixelFormat;
use crate::streaming::StreamReader;
use crate::timing::Timestamp;
use crate::videodecoder::{self, DecodedVideoFrame, RgbaVideoFrame, VideoHeaders};

use libc::{c_double, c_int, c_long};

#[derive(Clone)]
struct DecodedGifFrameData {
    rgba: Vec<u8>,
    pts: Timestamp,
}

pub struct ContainerReaderImpl {
    width: u16,
    height: u16,
    fps: f64,
    frames: Vec<DecodedGifFrameData>,
}

impl ContainerReaderImpl {
    pub fn new(
        mut reader: Box<dyn StreamReader>,
    ) -> Result<Box<dyn container::ContainerReader + 'static>, ()> {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(&mut reader).map_err(|_| ())?;
        let width = decoder.width();
        let height = decoder.height();
        if width == 0 || height == 0 {
            return Err(());
        }

        let mut canvas = vec![0u8; (width as usize) * (height as usize) * 4];
        let mut frames = Vec::new();
        let mut cumulative_cs: i64 = 0;

        while let Some(frame) = decoder.read_next_frame().map_err(|_| ())? {
            let fw = frame.width as usize;
            let fh = frame.height as usize;
            let fx = frame.left as usize;
            let fy = frame.top as usize;

            for y in 0..fh {
                let dst_y = fy + y;
                if dst_y >= height as usize {
                    break;
                }
                for x in 0..fw {
                    let dst_x = fx + x;
                    if dst_x >= width as usize {
                        break;
                    }
                    let src_idx = (y * fw + x) * 4;
                    let dst_idx = (dst_y * (width as usize) + dst_x) * 4;
                    if src_idx + 3 < frame.buffer.len() && frame.buffer[src_idx + 3] > 0 {
                        canvas[dst_idx..dst_idx + 4]
                            .copy_from_slice(&frame.buffer[src_idx..src_idx + 4]);
                    }
                }
            }

            let delay_cs = if frame.delay == 0 { 10 } else { frame.delay as i64 };
            frames.push(DecodedGifFrameData {
                rgba: canvas.clone(),
                pts: Timestamp {
                    ticks: cumulative_cs,
                    ticks_per_second: 100.0,
                },
            });
            cumulative_cs += delay_cs;
        }

        if frames.is_empty() {
            return Err(());
        }

        let total_secs = (cumulative_cs as f64 / 100.0).max(0.01);
        let fps = frames.len() as f64 / total_secs;

        Ok(Box::new(Self {
            width,
            height,
            fps,
            frames,
        }))
    }
}

impl container::ContainerReader for ContainerReaderImpl {
    fn track_count(&self) -> u16 {
        1
    }

    fn track_by_index<'a>(&'a self, _: u16) -> Box<dyn container::Track + 'a> {
        Box::new(VideoTrackImpl { reader: self })
    }

    fn track_by_number<'a>(&'a self, _: c_long) -> Box<dyn container::Track + 'a> {
        Box::new(VideoTrackImpl { reader: self })
    }
}

#[derive(Clone, Copy)]
struct VideoTrackImpl<'a> {
    reader: &'a ContainerReaderImpl,
}

impl<'a> container::Track for VideoTrackImpl<'a> {
    fn track_type(&self) -> container::TrackType {
        container::TrackType::Video
    }

    fn cluster_count(&self) -> Option<c_int> {
        Some(1)
    }

    fn number(&self) -> c_long {
        0
    }

    fn codec(&self) -> Option<Vec<u8>> {
        Some(b"GIFf".to_vec())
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
        Ok(Box::new(*self))
    }

    fn as_audio_track<'b>(&'b self) -> Result<Box<dyn container::AudioTrack + 'b>, ()> {
        Err(())
    }
}

impl<'a> container::VideoTrack for VideoTrackImpl<'a> {
    fn width(&self) -> u16 {
        self.reader.width
    }

    fn height(&self) -> u16 {
        self.reader.height
    }

    fn frame_rate(&self) -> c_double {
        self.reader.fps
    }

    fn pixel_format(&self) -> PixelFormat<'static> {
        PixelFormat::Rgba32
    }

    fn headers(&self) -> Box<dyn VideoHeaders> {
        Box::new(videodecoder::EmptyVideoHeadersImpl)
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
        let frame = self
            .reader
            .frames
            .get(frame_index as usize)
            .ok_or(())?;
        Ok(Box::new(FrameImpl { frame }))
    }
}

struct FrameImpl<'a> {
    frame: &'a DecodedGifFrameData,
}

impl<'a> container::Frame for FrameImpl<'a> {
    fn len(&self) -> c_long {
        self.frame.rgba.len() as c_long
    }

    fn read(&self, buffer: &mut [u8]) -> Result<(), ()> {
        if buffer.len() < self.frame.rgba.len() {
            return Err(());
        }
        buffer[..self.frame.rgba.len()].copy_from_slice(&self.frame.rgba);
        Ok(())
    }

    fn track_number(&self) -> c_long {
        0
    }

    fn time(&self) -> Timestamp {
        self.frame.pts
    }

    fn rendering_offset(&self) -> i64 {
        0
    }
}

pub const CONTAINER_READER: container::RegisteredContainerReader =
    container::RegisteredContainerReader {
        mime_types: &["image/gif"],
        read: ContainerReaderImpl::new,
    };

struct VideoDecoderImpl {
    width: u32,
    height: u32,
}

impl VideoDecoderImpl {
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

impl videodecoder::VideoDecoder for VideoDecoderImpl {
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
        id: *b"GIFf",
        constructor: VideoDecoderImpl::new,
    };
