// Rusty Player Real-Time Multimedia Playback Engine:
// - Audio playback via Rodio + custom DSP Source (Audio Booster up to 400%, 3-band EQ, FFT tap)
// - Video playback via streamed RGBA frames from FFmpeg (or pure-Rust GIF fallback)
// - Synchronized Play/Pause, Seek, Speed control (0.25x - 3.0x), and Frame Capture

use crate::dsp::{AudioBoosterConfig, AudioDspProcessor, VisualizerAnalyzer, VisualizerSnapshot};
use crate::tools::{configure_background_cmd, find_tool, inspect_media, MediaMetadata};
use anyhow::{anyhow, Result};
use crossbeam_channel::{bounded, Receiver};
use parking_lot::Mutex;
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct VideoFrameRgba {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub timestamp_secs: f64,
}

/// Wraps any Rodio `Source<Item = f32>` with our real-time Audio Booster, 3-band EQ, Soft Limiter, and FFT Visualizer tap.
struct BoostedSource<S>
where
    S: Source<Item = f32>,
{
    inner: S,
    channels: usize,
    dsp: AudioDspProcessor,
    config: Arc<Mutex<AudioBoosterConfig>>,
    chunk_buf: VecDeque<f32>,
    temp_block: Vec<f32>,
}

impl<S> BoostedSource<S>
where
    S: Source<Item = f32>,
{
    fn new(
        inner: S,
        config: Arc<Mutex<AudioBoosterConfig>>,
        analyzer: Arc<Mutex<VisualizerAnalyzer>>,
    ) -> Self {
        let channels = inner.channels().max(1);
        let sr = inner.sample_rate().max(8000);
        Self {
            inner,
            channels: channels as usize,
            dsp: AudioDspProcessor::new(sr, channels, analyzer),
            config,
            chunk_buf: VecDeque::with_capacity(512),
            temp_block: Vec::with_capacity(512),
        }
    }

    fn refill_block(&mut self) {
        self.temp_block.clear();
        let target_samples = self.channels * 128;
        for _ in 0..target_samples {
            if let Some(s) = self.inner.next() {
                self.temp_block.push(s);
            } else {
                break;
            }
        }
        if !self.temp_block.is_empty() {
            let cfg = *self.config.lock();
            self.dsp.process_interleaved(&mut self.temp_block, &cfg);
            self.chunk_buf.extend(self.temp_block.iter().copied());
        }
    }
}

impl<S> Iterator for BoostedSource<S>
where
    S: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.chunk_buf.is_empty() {
            self.refill_block();
        }
        self.chunk_buf.pop_front()
    }
}

impl<S> Source for BoostedSource<S>
where
    S: Source<Item = f32>,
{
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels as u16
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

/// Raw PCM s16le stream from FFmpeg for universal audio decoding across any container/video format.
struct RawPcmI16Source<R: Read + Send + 'static> {
    reader: R,
    channels: u16,
    sample_rate: u32,
    buf: [u8; 4096],
    pos: usize,
    filled: usize,
}

impl<R: Read + Send + 'static> RawPcmI16Source<R> {
    fn new(reader: R, sample_rate: u32, channels: u16) -> Self {
        Self {
            reader,
            channels: channels.max(1),
            sample_rate: sample_rate.max(8000),
            buf: [0u8; 4096],
            pos: 0,
            filled: 0,
        }
    }
}

impl<R: Read + Send + 'static> Iterator for RawPcmI16Source<R> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        while self.pos + 2 > self.filled {
            // Carry leftover byte if odd read occurred
            let leftover = self.filled.saturating_sub(self.pos);
            if leftover == 1 {
                self.buf[0] = self.buf[self.pos];
            }
            self.pos = 0;
            self.filled = leftover;
            match self.reader.read(&mut self.buf[leftover..]) {
                Ok(0) | Err(_) => return None,
                Ok(n) => self.filled += n,
            }
        }
        let lo = self.buf[self.pos];
        let hi = self.buf[self.pos + 1];
        self.pos += 2;
        let sample = i16::from_le_bytes([lo, hi]);
        Some(sample as f32 / 32768.0)
    }
}

impl<R: Read + Send + 'static> Source for RawPcmI16Source<R> {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

struct VideoWorkerHandle {
    stop_flag: Arc<AtomicBool>,
    rx: Receiver<VideoFrameRgba>,
    child: Arc<Mutex<Option<Child>>>,
    _join: JoinHandle<()>,
}

impl VideoWorkerHandle {
    fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(mut child) = self.child.lock().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub struct MediaEngine {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    audio_child: Option<Child>,
    video_worker: Option<VideoWorkerHandle>,
    video_queue: VecDeque<VideoFrameRgba>,
    pub current_frame: Option<VideoFrameRgba>,
    pub metadata: Option<MediaMetadata>,
    pub current_path: Option<PathBuf>,

    pub booster_config: Arc<Mutex<AudioBoosterConfig>>,
    analyzer: Arc<Mutex<VisualizerAnalyzer>>,

    is_playing: bool,
    playback_speed: f32,
    base_position_secs: f64,
    clock_started_at: Option<Instant>,
    pub loop_playback: bool,
}

impl MediaEngine {
    pub fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };

        Self {
            _stream: stream,
            stream_handle: handle,
            sink: None,
            audio_child: None,
            video_worker: None,
            video_queue: VecDeque::new(),
            current_frame: None,
            metadata: None,
            current_path: None,
            booster_config: Arc::new(Mutex::new(AudioBoosterConfig::default())),
            analyzer: Arc::new(Mutex::new(VisualizerAnalyzer::new())),
            is_playing: false,
            playback_speed: 1.0,
            base_position_secs: 0.0,
            clock_started_at: None,
            loop_playback: false,
        }
    }

    pub fn stop(&mut self) {
        if let Some(vw) = self.video_worker.take() {
            vw.stop();
        }
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        if let Some(mut child) = self.audio_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.video_queue.clear();
        self.analyzer.lock().clear();
        self.is_playing = false;
        self.clock_started_at = None;
        self.base_position_secs = 0.0;
    }

    pub fn load(&mut self, path: &Path) -> Result<()> {
        self.stop();
        let meta = inspect_media(path)?;
        self.current_path = Some(path.to_path_buf());
        self.current_frame = None;
        self.metadata = Some(meta);
        self.start_from_position(0.0, true)?;
        Ok(())
    }

    fn start_from_position(&mut self, start_secs: f64, auto_play: bool) -> Result<()> {
        let path = self
            .current_path
            .clone()
            .ok_or_else(|| anyhow!("No media loaded"))?;
        let meta = self
            .metadata
            .clone()
            .ok_or_else(|| anyhow!("No media metadata"))?;

        // Stop previous workers without clearing metadata or current_frame
        if let Some(vw) = self.video_worker.take() {
            vw.stop();
        }
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        if let Some(mut child) = self.audio_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.video_queue.clear();
        self.analyzer.lock().clear();

        let clamped_start = if meta.duration_secs > 0.0 {
            start_secs.clamp(0.0, (meta.duration_secs - 0.05).max(0.0))
        } else {
            start_secs.max(0.0)
        };

        // 1. Start Audio Pipeline
        if meta.has_audio {
            if let Some(ref handle) = self.stream_handle {
                if let Ok(sink) = Sink::try_new(handle) {
                    sink.set_speed(self.playback_speed);
                    if !auto_play {
                        sink.pause();
                    }

                    let mut appended = false;
                    // Try pure-Rust Rodio/Symphonia decoder first if audio-only or standard container
                    if !meta.has_video {
                        if let Ok(file) = File::open(&path) {
                            if let Ok(decoder) = rodio::Decoder::new(BufReader::new(file)) {
                                let source = decoder
                                    .convert_samples::<f32>()
                                    .skip_duration(Duration::from_secs_f64(clamped_start));
                                let boosted = BoostedSource::new(
                                    source,
                                    Arc::clone(&self.booster_config),
                                    Arc::clone(&self.analyzer),
                                );
                                sink.append(boosted);
                                appended = true;
                            }
                        }
                    }

                    // Universal FFmpeg PCM audio pipe fallback (handles MKV, WebM, MP4, AVI, Opus, AC3, DTS, etc.)
                    if !appended {
                        if let Some(ffmpeg) = find_tool("ffmpeg") {
                            let sr = meta.sample_rate.clamp(8000, 96000);
                            let ch = meta.channels.clamp(1, 2);
                            let mut cmd = Command::new(ffmpeg);
                            configure_background_cmd(&mut cmd);
                            if clamped_start > 0.0 {
                                cmd.args(["-ss", &format!("{:.3}", clamped_start)]);
                            }
                            cmd.arg("-i")
                                .arg(&path)
                                .args([
                                    "-vn",
                                    "-f",
                                    "s16le",
                                    "-acodec",
                                    "pcm_s16le",
                                    "-ar",
                                    &sr.to_string(),
                                    "-ac",
                                    &ch.to_string(),
                                    "-loglevel",
                                    "quiet",
                                    "pipe:1",
                                ])
                                .stdout(Stdio::piped())
                                .stderr(Stdio::null());

                            if let Ok(mut child) = cmd.spawn() {
                                if let Some(stdout) = child.stdout.take() {
                                    let pcm_src =
                                        RawPcmI16Source::new(BufReader::new(stdout), sr, ch);
                                    let boosted = BoostedSource::new(
                                        pcm_src,
                                        Arc::clone(&self.booster_config),
                                        Arc::clone(&self.analyzer),
                                    );
                                    sink.append(boosted);
                                    self.audio_child = Some(child);
                                    appended = true;
                                }
                            }
                        }
                    }

                    if appended {
                        self.sink = Some(sink);
                    }
                }
            }
        }

        // 2. Start Video Pipeline
        if meta.has_video && meta.width > 0 && meta.height > 0 {
            // Scale ultra-high resolutions (e.g., 4K) to max 1920px wide for smooth 60fps UI texture upload
            let (out_w, out_h) = if meta.width > 1920 {
                let scale = 1920.0 / meta.width as f64;
                let h = ((meta.height as f64 * scale).round() as u32).max(2) & !1;
                (1920, h)
            } else {
                (meta.width, meta.height)
            };
            let fps = if meta.fps > 0.5 && meta.fps <= 120.0 {
                meta.fps
            } else {
                30.0
            };

            self.video_worker = Self::spawn_video_worker(&path, clamped_start, out_w, out_h, fps);
        }

        self.base_position_secs = clamped_start;
        self.is_playing = auto_play;
        self.clock_started_at = if auto_play {
            Some(Instant::now())
        } else {
            None
        };

        Ok(())
    }

    fn spawn_video_worker(
        path: &Path,
        start_secs: f64,
        width: u32,
        height: u32,
        fps: f64,
    ) -> Option<VideoWorkerHandle> {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let child_holder: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let (tx, rx) = bounded::<VideoFrameRgba>(24);

        let is_gif = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("gif"))
            .unwrap_or(false);

        if !is_gif {
            if let Some(ffmpeg) = find_tool("ffmpeg") {
                let stop_clone = Arc::clone(&stop_flag);
                let child_clone = Arc::clone(&child_holder);
                let path_buf = path.to_path_buf();

                let join = thread::spawn(move || {
                    let mut cmd = Command::new(ffmpeg);
                    configure_background_cmd(&mut cmd);
                    if start_secs > 0.0 {
                        cmd.args(["-ss", &format!("{:.3}", start_secs)]);
                    }
                    cmd.arg("-i")
                        .arg(&path_buf)
                        .args([
                            "-an",
                            "-vf",
                            &format!("scale={}:{}", width, height),
                            "-pix_fmt",
                            "rgba",
                            "-f",
                            "rawvideo",
                            "-loglevel",
                            "quiet",
                            "pipe:1",
                        ])
                        .stdout(Stdio::piped())
                        .stderr(Stdio::null());

                    let mut child = match cmd.spawn() {
                        Ok(c) => c,
                        Err(_) => return,
                    };
                    let stdout = match child.stdout.take() {
                        Some(s) => s,
                        None => return,
                    };
                    *child_clone.lock() = Some(child);

                    let mut reader = BufReader::with_capacity(width as usize * height as usize * 4, stdout);
                    let frame_bytes = (width as usize) * (height as usize) * 4;
                    let mut frame_idx = 0u64;

                    while !stop_clone.load(Ordering::Relaxed) {
                        let mut buf = vec![0u8; frame_bytes];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        let ts = start_secs + (frame_idx as f64 / fps.max(1.0));
                        frame_idx += 1;
                        if tx
                            .send(VideoFrameRgba {
                                width,
                                height,
                                rgba: buf,
                                timestamp_secs: ts,
                            })
                            .is_err()
                        {
                            break;
                        }
                    }

                    if let Some(mut c) = child_clone.lock().take() {
                        let _ = c.kill();
                        let _ = c.wait();
                    }
                });

                return Some(VideoWorkerHandle {
                    stop_flag,
                    rx,
                    child: child_holder,
                    _join: join,
                });
            }
        }

        // Pure-Rust GIF fallback decoder worker
        let stop_clone = Arc::clone(&stop_flag);
        let path_buf = path.to_path_buf();
        let join = thread::spawn(move || {
            if let Ok(mut player) = crate::playback::Player::open_path(&path_buf) {
                while !stop_clone.load(Ordering::Relaxed) && player.decode_frame().is_ok() {
                    let pts = player
                        .next_frame_presentation_time()
                        .map(|t| t.seconds())
                        .unwrap_or(0.0);
                    if let Ok(df) = player.advance() {
                        if let Some(vf) = df.video_frame {
                            if pts + 0.01 < start_secs {
                                continue;
                            }
                            let w = vf.width();
                            let h = vf.height();
                            let rgba = vf.lock().pixels(0).to_vec();
                            if tx
                                .send(VideoFrameRgba {
                                    width: w,
                                    height: h,
                                    rgba,
                                    timestamp_secs: pts,
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
            }
        });

        Some(VideoWorkerHandle {
            stop_flag,
            rx,
            child: child_holder,
            _join: join,
        })
    }

    pub fn position_secs(&self) -> f64 {
        let elapsed = match (self.is_playing, self.clock_started_at) {
            (true, Some(t0)) => t0.elapsed().as_secs_f64() * (self.playback_speed as f64),
            _ => 0.0,
        };
        let pos = self.base_position_secs + elapsed;
        if let Some(ref meta) = self.metadata {
            if meta.duration_secs > 0.0 {
                return pos.min(meta.duration_secs);
            }
        }
        pos
    }

    pub fn duration_secs(&self) -> f64 {
        self.metadata
            .as_ref()
            .map(|m| m.duration_secs)
            .unwrap_or(0.0)
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing
    }

    pub fn set_playing(&mut self, play: bool) {
        if self.metadata.is_none() || self.is_playing == play {
            return;
        }
        if play {
            // If at end of track, restart from 0
            let dur = self.duration_secs();
            if dur > 0.0 && self.position_secs() >= dur - 0.1 {
                let _ = self.start_from_position(0.0, true);
                return;
            }
            if let Some(ref sink) = self.sink {
                sink.play();
            }
            self.clock_started_at = Some(Instant::now());
            self.is_playing = true;
        } else {
            self.base_position_secs = self.position_secs();
            self.clock_started_at = None;
            if let Some(ref sink) = self.sink {
                sink.pause();
            }
            self.is_playing = false;
        }
    }

    pub fn toggle_play_pause(&mut self) {
        let next = !self.is_playing;
        self.set_playing(next);
    }

    pub fn seek(&mut self, target_secs: f64) {
        if self.current_path.is_some() {
            let was_playing = self.is_playing;
            let _ = self.start_from_position(target_secs, was_playing);
        }
    }

    pub fn playback_speed(&self) -> f32 {
        self.playback_speed
    }

    pub fn set_playback_speed(&mut self, speed: f32) {
        let clamped = speed.clamp(0.25, 3.0);
        self.base_position_secs = self.position_secs();
        if self.is_playing {
            self.clock_started_at = Some(Instant::now());
        }
        self.playback_speed = clamped;
        if let Some(ref sink) = self.sink {
            sink.set_speed(clamped);
        }
    }

    /// Pumps decoded video frames synchronized to the master audio/wallclock timeline.
    /// Returns `true` if the track reached natural end-of-stream.
    pub fn tick(&mut self) -> bool {
        let pos = self.position_secs();

        if let Some(ref vw) = self.video_worker {
            while self.video_queue.len() < 16 {
                match vw.rx.try_recv() {
                    Ok(frame) => self.video_queue.push_back(frame),
                    Err(_) => break,
                }
            }
        }

        // Present first frame immediately if none displayed yet (e.g. paused after seek)
        if self.current_frame.is_none() {
            if let Some(front) = self.video_queue.pop_front() {
                self.current_frame = Some(front);
            }
        }

        while let Some(front) = self.video_queue.front() {
            if front.timestamp_secs <= pos + 0.015 {
                self.current_frame = self.video_queue.pop_front();
            } else {
                break;
            }
        }

        let dur = self.duration_secs();
        if self.is_playing && dur > 0.2 && pos >= dur - 0.03 {
            if self.loop_playback {
                let _ = self.start_from_position(0.0, true);
                return false;
            } else {
                self.set_playing(false);
                return true;
            }
        }

        false
    }

    pub fn visualizer_snapshot(&self) -> VisualizerSnapshot {
        self.analyzer.lock().compute_snapshot()
    }
}

impl Default for MediaEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MediaEngine {
    fn drop(&mut self) {
        self.stop();
    }
}
