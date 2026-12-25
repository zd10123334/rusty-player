// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use crate::audiodecoder::{AudioDecoder, RegisteredAudioDecoder};
use crate::container::{
    guess_mime_from_path, ContainerReader, Frame, RegisteredContainerReader, TrackType,
};
use crate::streaming::StreamReader;
use crate::timing::Timestamp;
use crate::videodecoder::{DecodedVideoFrame, RegisteredVideoDecoder, VideoDecoder};

use libc::{c_int, c_long};
use std::fs::File;
use std::marker::PhantomData;
use std::path::Path;

/// A video/audio stream player using registered pure-Rust containers & codecs.
pub struct Player<'a> {
    pub reader: Box<dyn ContainerReader + 'static>,
    video: Option<VideoPlayerInfo>,
    audio: Option<AudioPlayerInfo>,
    cluster_index: i32,
    frame_delay: Option<i64>,
    last_frame_presentation_time: Option<Timestamp>,
    next_frame_presentation_time: Option<Timestamp>,
    marker: PhantomData<&'a ()>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerCreationError {
    NoRegisteredContainer,
    ContainerCreation,
    FileOpenError,
}

impl<'a> Player<'a> {
    pub fn open_path(path: &Path) -> Result<Player<'a>, PlayerCreationError> {
        let file = File::open(path).map_err(|_| PlayerCreationError::FileOpenError)?;
        let mime = guess_mime_from_path(path);
        Player::new(Box::new(file), mime)
    }

    pub fn new<'b>(
        reader: Box<dyn StreamReader>,
        mime_type: &str,
    ) -> Result<Player<'b>, PlayerCreationError> {
        let container_reader = RegisteredContainerReader::get(mime_type)
            .or_else(|_| RegisteredContainerReader::get("application/octet-stream"))
            .map_err(|_| PlayerCreationError::NoRegisteredContainer)?;

        let mut reader = container_reader
            .new(reader)
            .map_err(|_| PlayerCreationError::ContainerCreation)?;

        let (video_player_info, audio_player_info) = {
            let (video_codec, audio_codec) =
                read_track_metadata_and_initialize_codecs(&mut *reader);

            let (mut video_track, mut audio_track) = (None, None);
            for track_index in 0..reader.track_count() {
                let track = reader.track_by_index(track_index);
                if track.track_type() == TrackType::Video && video_track.is_none() {
                    video_track = Some(track);
                } else if track.track_type() == TrackType::Audio && audio_track.is_none() {
                    audio_track = Some(track);
                }
            }

            let v_info = match (video_track, video_codec) {
                (Some(vt), Some(vc)) => Some(VideoPlayerInfo {
                    codec: vc,
                    track_number: vt.number() as i64,
                    frames: Vec::new(),
                    frame_index: 0,
                }),
                _ => None,
            };

            let a_info = match (audio_track, audio_codec) {
                (Some(at), Some(ac)) => Some(AudioPlayerInfo {
                    codec: ac,
                    track_number: at.number() as i64,
                    samples: None,
                    frame_index: 0,
                }),
                _ => None,
            };

            (v_info, a_info)
        };

        Ok(Player {
            reader,
            video: video_player_info,
            audio: audio_player_info,
            cluster_index: 0,
            frame_delay: None,
            last_frame_presentation_time: None,
            next_frame_presentation_time: None,
            marker: PhantomData,
        })
    }

    pub fn decode_frame(&mut self) -> Result<(), ()> {
        let reader = &mut *self.reader;
        let video_track = self
            .video
            .as_ref()
            .map(|video| reader.track_by_number(video.track_number as c_long));
        let video_track = video_track
            .as_ref()
            .and_then(|track| track.as_video_track().ok());
        let audio_track = self
            .audio
            .as_ref()
            .map(|audio| reader.track_by_number(audio.track_number as c_long));
        let audio_track = audio_track
            .as_ref()
            .and_then(|track| track.as_audio_track().ok());

        'clusterloop: loop {
            let cluster = match (&video_track, &audio_track) {
                (Some(vt), _) => vt.cluster(self.cluster_index)?,
                (None, Some(at)) => at.cluster(self.cluster_index)?,
                (None, None) => return Err(()),
            };

            if let Some(ref mut video) = self.video {
                loop {
                    match self.frame_delay {
                        None => {
                            if !video.frames.is_empty() {
                                break;
                            }
                        }
                        Some(frame_delay) => {
                            let last_frame_time = self.last_frame_presentation_time.unwrap();
                            if video.frames.iter().any(|frame| {
                                let delta = frame.presentation_time().ticks
                                    - (last_frame_time.ticks + frame_delay);
                                delta.abs() < 5 || delta > 1000 || delta >= 0
                            }) {
                                break;
                            }
                        }
                    }

                    match cluster.read_frame(video.frame_index, video.track_number as c_long) {
                        Ok(frame) => {
                            decode_video_frame(&mut *video.codec, &*frame, &mut video.frames);
                        }
                        Err(_) => {
                            self.cluster_index += 1;
                            video.frame_index = 0;
                            if let Some(ref mut audio) = self.audio {
                                audio.frame_index = 0;
                            }
                            continue 'clusterloop;
                        }
                    }

                    video.frame_index += 1;

                    if let Some(last_frame_time) = self.last_frame_presentation_time {
                        video
                            .frames
                            .retain(|f| last_frame_time.ticks <= f.presentation_time().ticks);
                    }
                }

                self.next_frame_presentation_time = match video
                    .frames
                    .iter()
                    .min_by_key(|frame| frame.presentation_time().ticks)
                {
                    None => continue,
                    Some(frame) => Some(frame.presentation_time()),
                };
            }

            if let Some(ref mut audio) = self.audio {
                let channels = audio_track
                    .as_ref()
                    .map(|at| at.channels() as usize)
                    .unwrap_or(2);
                audio.samples = Some(vec![Vec::new(); channels]);

                let mut read_any = false;
                loop {
                    let frame =
                        match cluster.read_frame(audio.frame_index, audio.track_number as c_long) {
                            Err(_) => break,
                            Ok(frame) => frame,
                        };
                    read_any = true;
                    decode_audio_frame(
                        &mut *audio.codec,
                        &*frame,
                        audio.samples.as_mut().unwrap(),
                    );
                    audio.frame_index += 1;

                    if self.video.is_some() {
                        if frame.time().duration()
                            >= self.next_frame_presentation_time.unwrap().duration()
                        {
                            break;
                        }
                    } else {
                        self.next_frame_presentation_time = Some(frame.time());
                        break;
                    }
                }

                if self.video.is_none() && !read_any {
                    self.cluster_index += 1;
                    audio.frame_index = 0;
                    continue 'clusterloop;
                }
            }

            return Ok(());
        }
    }

    pub fn video_track_number(&self) -> Option<i64> {
        self.video.as_ref().map(|video| video.track_number)
    }

    pub fn audio_track_number(&self) -> Option<i64> {
        self.audio.as_ref().map(|audio| audio.track_number)
    }

    pub fn last_frame_presentation_time(&self) -> Option<Timestamp> {
        self.last_frame_presentation_time
    }

    pub fn next_frame_presentation_time(&self) -> Option<Timestamp> {
        self.next_frame_presentation_time
    }

    pub fn advance(&mut self) -> Result<DecodedFrame, ()> {
        if let (Some(last_frame_time), Some(next_time)) = (
            self.last_frame_presentation_time,
            self.next_frame_presentation_time,
        ) {
            self.frame_delay = Some(next_time.ticks - last_frame_time.ticks);
        }

        self.last_frame_presentation_time = self.next_frame_presentation_time;

        let index = match self.video {
            Some(ref mut video) => match video
                .frames
                .iter()
                .enumerate()
                .min_by_key(|&(_, frame)| frame.presentation_time().ticks)
            {
                None => return Err(()),
                Some((index, _)) => Some(index),
            },
            None => None,
        };

        Ok(DecodedFrame {
            video_frame: self
                .video
                .as_mut()
                .map(|video| video.frames.remove(index.unwrap())),
            audio_samples: self
                .audio
                .as_mut()
                .and_then(|audio| audio.samples.take()),
        })
    }
}

struct VideoPlayerInfo {
    codec: Box<dyn VideoDecoder + 'static>,
    track_number: i64,
    frames: Vec<Box<dyn DecodedVideoFrame + 'static>>,
    frame_index: i32,
}

struct AudioPlayerInfo {
    codec: Box<dyn AudioDecoder + 'static>,
    track_number: i64,
    samples: Option<Vec<Vec<f32>>>,
    frame_index: i32,
}

pub struct DecodedFrame {
    pub video_frame: Option<Box<dyn DecodedVideoFrame + 'static>>,
    pub audio_samples: Option<Vec<Vec<f32>>>,
}

fn read_track_metadata_and_initialize_codecs(
    reader: &mut dyn ContainerReader,
) -> (
    Option<Box<dyn VideoDecoder + 'static>>,
    Option<Box<dyn AudioDecoder + 'static>>,
) {
    let (mut video_codec, mut audio_codec) = (None, None);
    for track_index in 0..reader.track_count() {
        let track = reader.track_by_index(track_index);
        match track.track_type() {
            TrackType::Video => {
                if let Ok(video_track) = track.as_video_track() {
                    if let Some(codec) = video_track.codec() {
                        let headers = video_track.headers();
                        if let Ok(reg) = RegisteredVideoDecoder::get(&codec) {
                            video_codec = reg
                                .new(
                                    &*headers,
                                    video_track.width() as i32,
                                    video_track.height() as i32,
                                )
                                .ok();
                        }
                    }
                }
            }
            TrackType::Audio => {
                if let Ok(audio_track) = track.as_audio_track() {
                    if let Some(codec) = audio_track.codec() {
                        let headers = audio_track.headers();
                        if let Ok(reg) = RegisteredAudioDecoder::get(&codec) {
                            let info = reg.new(
                                &*headers,
                                audio_track.sampling_rate(),
                                audio_track.channels(),
                            );
                            audio_codec = Some(info.create_decoder());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    (video_codec, audio_codec)
}

fn decode_video_frame(
    codec: &mut dyn VideoDecoder,
    frame: &dyn Frame,
    frames: &mut Vec<Box<dyn DecodedVideoFrame + 'static>>,
) {
    let mut data = vec![0u8; frame.len().max(0) as usize];
    if frame.read(&mut data).is_ok() {
        let frame_presentation_time = frame.time() + frame.rendering_offset();
        if let Ok(image) = codec.decode_frame(&data, &frame_presentation_time) {
            frames.push(image);
        }
    }
}

fn decode_audio_frame(
    codec: &mut dyn AudioDecoder,
    frame: &dyn Frame,
    samples: &mut [Vec<f32>],
) {
    let mut data = vec![0u8; frame.len().max(0) as usize];
    if frame.read(&mut data).is_err() || codec.decode(&data).is_err() {
        return;
    }

    let sample_count = match codec.decoded_samples() {
        Ok(pcm_output) => {
            let mut count = 0;
            for (channel, out_ch) in samples.iter_mut().enumerate() {
                if let Some(ch_samples) = pcm_output.samples(channel as i32) {
                    count = ch_samples.len();
                    out_ch.extend_from_slice(ch_samples);
                }
            }
            count
        }
        Err(_) => return,
    };

    codec.acknowledge(sample_count as c_int);
}
