// Rusty Player Real-Time Multimedia Playback Engine:
// - Audio playback via Rodio + custom DSP Source (Audio Booster up to 400%, 3-band EQ, FFT tap)
// - Video playback via streamed RGBA frames from FFmpeg (or pure-Rust GIF fallback)
// - Synchronized Play/Pause, Seek, Speed control (0.25x - 3.0x), and Frame Capture

use crate::dsp::{AudioBoosterConfig, AudioDspProcessor, VisualizerAnalyzer, VisualizerSnapshot};
use crate::tools::{configure_background_cmd, find_tool, inspect_media, MediaMetadata};
use anyhow::{anyhow, Result};
use crossbeam_channel::{bounded, Receiver, Sender};
use egui::{Color32, ColorImage};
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

/// Decoded video frame already converted into GPU-ready `egui::ColorImage` on the background
/// decoder thread, so the GUI thread performs ZERO pixel loops or heap copies during upload!
pub struct VideoFrameRgba {
    pub width: u32,
    pub height: u32,
    pub image: ColorImage,
    pub timestamp_secs: f64,
}

/// Kills and reaps an FFmpeg child process on a background thread so seeks and stops never
/// block the UI thread waiting for OS process teardown.
fn kill_child_async(mut child: Child) {
    let _ = child.kill();
    let _ = thread::Builder::new()
        .name("ffmpeg-reaper".into())
        .spawn(move || {
            let _ = child.wait();
        });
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
    recycle_tx: Sender<Vec<Color32>>,
    child: Arc<Mutex<Option<Child>>>,
    _join: JoinHandle<()>,
}

impl VideoWorkerHandle {
    fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(child) = self.child.lock().take() {
            kill_child_async(child);
        }
    }

    fn recycle(&self, pixels: Vec<Color32>) {
        let _ = self.recycle_tx.try_send(pixels);
    }
}

pub struct MediaEngine {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    audio_child: Option<Child>,
    video_worker: Option<VideoWorkerHandle>,
    video_queue: VecDeque<VideoFrameRgba>,
    /// Next un-uploaded video frame ready for the GUI thread to take and upload to GPU.
    pub pending_upload_frame: Option<VideoFrameRgba>,
    pub current_frame_ts: f64,
    pub metadata: Option<MediaMetadata>,
    pub current_path: Option<PathBuf>,

    pub booster_config: Arc<Mutex<AudioBoosterConfig>>,
    analyzer: Arc<Mutex<VisualizerAnalyzer>>,

    is_playing: bool,
    playback_speed: f32,
    base_position_secs: f64,
    clock_started_at: Option<Instant>,
    /// When starting/seeking a video, hold the presentation clock until Frame 0 arrives from
    /// FFmpeg (capped at 450ms) so initial FFmpeg spin-up never triggers a burst of frame drops.
    awaiting_first_video_frame: bool,
    start_requested_at: Option<Instant>,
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
            pending_upload_frame: None,
            current_frame_ts: -1.0,
            metadata: None,
            current_path: None,
            booster_config: Arc::new(Mutex::new(AudioBoosterConfig::default())),
            analyzer: Arc::new(Mutex::new(VisualizerAnalyzer::new())),
            is_playing: false,
            playback_speed: 1.0,
            base_position_secs: 0.0,
            clock_started_at: None,
            awaiting_first_video_frame: false,
            start_requested_at: None,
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
        if let Some(child) = self.audio_child.take() {
            kill_child_async(child);
        }
        self.video_queue.clear();
        self.pending_upload_frame = None;
        self.current_frame_ts = -1.0;
        self.analyzer.lock().clear();
        self.is_playing = false;
        self.clock_started_at = None;
        self.awaiting_first_video_frame = false;
        self.start_requested_at = None;
        self.base_position_secs = 0.0;
    }

    pub fn load(&mut self, path: &Path) -> Result<()> {
        self.stop();
        let meta = inspect_media(path)?;
        self.current_path = Some(path.to_path_buf());
        self.pending_upload_frame = None;
        self.current_frame_ts = -1.0;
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

        // Stop previous workers non-blockingly without clearing metadata
        if let Some(vw) = self.video_worker.take() {
            vw.stop();
        }
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        if let Some(child) = self.audio_child.take() {
            kill_child_async(child);
        }
        self.video_queue.clear();
        self.pending_upload_frame = None;
        self.analyzer.lock().clear();

        let clamped_start = if meta.duration_secs > 0.0 {
            start_secs.clamp(0.0, (meta.duration_secs - 0.05).max(0.0))
        } else {
            start_secs.max(0.0)
        };

        let will_have_video = meta.has_video && meta.width > 0 && meta.height > 0;

        // 1. Start Audio Pipeline
        if meta.has_audio {
            if let Some(ref handle) = self.stream_handle {
                if let Ok(sink) = Sink::try_new(handle) {
                    sink.set_speed(self.playback_speed);
                    // Hold audio paused until first video frame arrives when playing video,
                    // keeping A/V tightly locked from frame 0.
                    if !auto_play || will_have_video {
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
                            cmd.args(["-threads", "0"])
                                .arg("-i")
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
                                    // Large 64 KB pipe buffer prevents audio underruns during bursty decode
                                    let pcm_src = RawPcmI16Source::new(
                                        BufReader::with_capacity(65536, stdout),
                                        sr,
                                        ch,
                                    );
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
        if will_have_video {
            // Cap longest edge to 1280px (720p) with even dimensions so raw pipe IPC & GPU texture
            // uploads run at ~3x lower memory bandwidth (~2.7MB/frame vs 8.3MB/frame), eliminating
            // lag on 1080p60/4K videos while staying crisp with hardware bilinear filtering.
            let max_dim = 1280u32;
            let (out_w, out_h, needs_scale) = if meta.width > max_dim || meta.height > max_dim {
                let scale = max_dim as f64 / (meta.width.max(meta.height) as f64);
                let w = ((meta.width as f64 * scale).round() as u32).max(2) & !1;
                let h = ((meta.height as f64 * scale).round() as u32).max(2) & !1;
                (w, h, true)
            } else {
                (meta.width, meta.height, false)
            };
            let fps = if meta.fps > 0.5 && meta.fps <= 120.0 {
                meta.fps
            } else {
                30.0
            };

            self.video_worker =
                Self::spawn_video_worker(&path, clamped_start, out_w, out_h, needs_scale, fps);
        }

        self.base_position_secs = clamped_start;
        self.is_playing = auto_play;
        if auto_play && will_have_video && self.video_worker.is_some() {
            self.awaiting_first_video_frame = true;
            self.start_requested_at = Some(Instant::now());
            self.clock_started_at = None;
        } else {
            self.awaiting_first_video_frame = false;
            self.start_requested_at = None;
            self.clock_started_at = if auto_play {
                Some(Instant::now())
            } else {
                None
            };
        }

        Ok(())
    }

    fn spawn_video_worker(
        path: &Path,
        start_secs: f64,
        width: u32,
        height: u32,
        needs_scale: bool,
        fps: f64,
    ) -> Option<VideoWorkerHandle> {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let child_holder: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        // Compact 8-frame bounded channel keeps RAM low (~25MB) and latency tight
        let (tx, rx) = bounded::<VideoFrameRgba>(8);
        let (recycle_tx, recycle_rx) = bounded::<Vec<Color32>>(8);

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
                    // Hardware decode + multi-threading + fast seek before input
                    cmd.args(["-hwaccel", "auto", "-threads", "0"]);
                    if start_secs > 0.0 {
                        cmd.args(["-ss", &format!("{:.3}", start_secs)]);
                    }
                    cmd.arg("-i").arg(&path_buf).arg("-an");
                    if needs_scale {
                        cmd.args([
                            "-vf",
                            &format!("scale={}:{}:flags=fast_bilinear", width, height),
                        ]);
                    }
                    // Stream rgb24 (3 bytes/px instead of 4 = 25% less pipe traffic!)
                    cmd.args([
                        "-pix_fmt",
                        "rgb24",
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

                    let pixel_count = (width as usize) * (height as usize);
                    let rgb_bytes = pixel_count * 3;
                    let mut reader = BufReader::with_capacity(rgb_bytes.min(4 * 1024 * 1024), stdout);
                    // Single reusable raw RGB24 read buffer — ZERO per-frame allocation for pipe reads!
                    let mut rgb_buf = vec![0u8; rgb_bytes];
                    let mut frame_idx = 0u64;

                    while !stop_clone.load(Ordering::Relaxed) {
                        if reader.read_exact(&mut rgb_buf).is_err() {
                            break;
                        }
                        // Reuse a recycled Vec<Color32> whenever available; otherwise allocate exact capacity
                        let mut pixels = match recycle_rx.try_recv() {
                            Ok(mut v) if v.capacity() >= pixel_count => {
                                v.clear();
                                v
                            }
                            _ => Vec::with_capacity(pixel_count),
                        };

                        // Fast tight RGB24 -> opaque Color32 conversion on the background thread
                        // (no alpha premultiplication math since video frames are 100% opaque!)
                        for chunk in rgb_buf.chunks_exact(3) {
                            pixels.push(Color32::from_rgb(chunk[0], chunk[1], chunk[2]));
                        }

                        let ts = start_secs + (frame_idx as f64 / fps.max(1.0));
                        frame_idx += 1;
                        let image = ColorImage {
                            size: [width as usize, height as usize],
                            pixels,
                        };
                        if tx
                            .send(VideoFrameRgba {
                                width,
                                height,
                                image,
                                timestamp_secs: ts,
                            })
                            .is_err()
                        {
                            break;
                        }
                    }

                    if let Some(c) = child_clone.lock().take() {
                        kill_child_async(c);
                    }
                });

                return Some(VideoWorkerHandle {
                    stop_flag,
                    rx,
                    recycle_tx,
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
                            let image =
                                ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                            if tx
                                .send(VideoFrameRgba {
                                    width: w,
                                    height: h,
                                    image,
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
            recycle_tx,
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
        if let Some(ref vw) = self.video_worker {
            while self.video_queue.len() < 6 {
                match vw.rx.try_recv() {
                    Ok(frame) => self.video_queue.push_back(frame),
                    Err(_) => break,
                }
            }
        }

        // Release audio + presentation clock right when Frame 0 arrives from FFmpeg so
        // startup latency never causes a catch-up stutter burst!
        if self.awaiting_first_video_frame {
            let timed_out = self
                .start_requested_at
                .map(|t| t.elapsed() >= Duration::from_millis(450))
                .unwrap_or(true);
            if !self.video_queue.is_empty() || timed_out {
                self.awaiting_first_video_frame = false;
                self.start_requested_at = None;
                if self.is_playing {
                    self.clock_started_at = Some(Instant::now());
                    if let Some(ref sink) = self.sink {
                        sink.play();
                    }
                }
            }
        }

        let pos = self.position_secs();

        // Present first frame immediately if none displayed yet (e.g. paused after seek)
        if self.current_frame_ts < 0.0 {
            if let Some(front) = self.video_queue.pop_front() {
                self.current_frame_ts = front.timestamp_secs;
                if let Some(prev) = self.pending_upload_frame.replace(front) {
                    if let Some(ref vw) = self.video_worker {
                        vw.recycle(prev.image.pixels);
                    }
                }
            }
        }

        while let Some(front) = self.video_queue.front() {
            if front.timestamp_secs <= pos + 0.015 {
                if let Some(next_frame) = self.video_queue.pop_front() {
                    self.current_frame_ts = next_frame.timestamp_secs;
                    if let Some(dropped) = self.pending_upload_frame.replace(next_frame) {
                        // Recycle dropped frame buffer back to the decoder thread!
                        if let Some(ref vw) = self.video_worker {
                            vw.recycle(dropped.image.pixels);
                        }
                    }
                }
            } else {
                break;
            }
        }

        let dur = self.duration_secs();
        if self.is_playing && !self.awaiting_first_video_frame && dur > 0.2 && pos >= dur - 0.03 {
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

    /// Takes ownership of the latest ready-to-upload `VideoFrameRgba` (if newer than the GPU texture).
    pub fn take_pending_video_frame(&mut self) -> Option<VideoFrameRgba> {
        self.pending_upload_frame.take()
    }

    /// Returns milliseconds until the next queued video frame is due (for smart sleep pacing).
    pub fn next_video_frame_delay_ms(&self) -> Option<u64> {
        let front = self.video_queue.front()?;
        let pos = self.position_secs();
        let diff_secs = ((front.timestamp_secs - pos) / (self.playback_speed.max(0.25) as f64))
            .clamp(0.0, 0.05);
        Some((diff_secs * 1000.0).round() as u64)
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
