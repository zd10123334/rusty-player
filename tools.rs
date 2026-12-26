// Rusty Media Inspector, Converter, Clipper, Frame Extractor & FFmpeg Bridge.

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use std::sync::OnceLock;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn configure_background_cmd(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

fn locate_tool_uncached(tool_name: &str) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        format!("{}.exe", tool_name)
    } else {
        tool_name.to_string()
    };

    if let Ok(status) = {
        let mut cmd = Command::new(&exe_name);
        configure_background_cmd(&mut cmd);
        cmd.arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    } {
        if status.success() {
            return Some(PathBuf::from(&exe_name));
        }
    }

    let fallbacks = [
        PathBuf::from(r"C:\ffmpeg\bin").join(&exe_name),
        PathBuf::from(r"C:\Program Files\ffmpeg\bin").join(&exe_name),
    ];
    for candidate in fallbacks {
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

/// Locates `ffmpeg` or `ffprobe` on PATH or common Windows install paths (`C:\ffmpeg\bin`).
/// Results for `ffmpeg` and `ffprobe` are cached in-process so seeks and file loads never
/// spawn extra `-version` probe processes on the UI thread.
pub fn find_tool(tool_name: &str) -> Option<PathBuf> {
    static FFMPEG_CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
    static FFPROBE_CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();

    match tool_name {
        "ffmpeg" => FFMPEG_CACHE
            .get_or_init(|| locate_tool_uncached("ffmpeg"))
            .clone(),
        "ffprobe" => FFPROBE_CACHE
            .get_or_init(|| locate_tool_uncached("ffprobe"))
            .clone(),
        other => locate_tool_uncached(other),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StreamInfo {
    pub index: usize,
    pub codec_type: String,
    pub codec_name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub bit_rate: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MediaMetadata {
    pub path: String,
    pub file_name: String,
    pub format_name: String,
    pub file_size_bytes: u64,
    pub duration_secs: f64,
    pub bit_rate: Option<u64>,
    pub has_video: bool,
    pub has_audio: bool,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub sample_rate: u32,
    pub channels: u16,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub streams: Vec<StreamInfo>,
}

#[derive(Deserialize)]
struct FfprobeOutput {
    #[serde(default)]
    streams: Vec<FfprobeStream>,
    format: Option<FfprobeFormat>,
}

#[derive(Deserialize)]
struct FfprobeStream {
    index: Option<usize>,
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u16>,
    bit_rate: Option<String>,
}

#[derive(Deserialize)]
struct FfprobeFormat {
    format_name: Option<String>,
    duration: Option<String>,
    size: Option<String>,
    bit_rate: Option<String>,
    tags: Option<std::collections::HashMap<String, String>>,
}

fn parse_fraction(s: &str) -> Option<f64> {
    if let Some((num, den)) = s.split_once('/') {
        let n: f64 = num.parse().ok()?;
        let d: f64 = den.parse().ok()?;
        if d > 0.0 {
            Some(n / d)
        } else {
            None
        }
    } else {
        s.parse::<f64>().ok()
    }
}

/// Inspects any media file using `ffprobe` when available, with a pure-Rust fallback (Symphonia + GIF).
pub fn inspect_media(path: &Path) -> Result<MediaMetadata> {
    if !path.exists() {
        return Err(anyhow!("Media file does not exist: {}", path.display()));
    }
    let file_size_bytes = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    if let Some(ffprobe) = find_tool("ffprobe") {
        let mut cmd = Command::new(ffprobe);
        configure_background_cmd(&mut cmd);
        let output = cmd
            .args([
                "-v",
                "quiet",
                "-print_format",
                "json",
                "-show_format",
                "-show_streams",
            ])
            .arg(path)
            .output();

        if let Ok(out) = output {
            if out.status.success() {
                if let Ok(parsed) = serde_json::from_slice::<FfprobeOutput>(&out.stdout) {
                    let mut meta = MediaMetadata {
                        path: path.display().to_string(),
                        file_name: file_name.clone(),
                        file_size_bytes,
                        format_name: path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("unknown")
                            .to_uppercase(),
                        sample_rate: 44100,
                        channels: 2,
                        fps: 30.0,
                        ..Default::default()
                    };

                    if let Some(fmt) = parsed.format {
                        if let Some(fnm) = fmt.format_name {
                            meta.format_name = fnm;
                        }
                        if let Some(dur) = fmt.duration.and_then(|d| d.parse::<f64>().ok()) {
                            meta.duration_secs = dur;
                        }
                        if let Some(sz) = fmt.size.and_then(|s| s.parse::<u64>().ok()) {
                            meta.file_size_bytes = sz;
                        }
                        meta.bit_rate = fmt.bit_rate.and_then(|b| b.parse::<u64>().ok());
                        if let Some(tags) = fmt.tags {
                            meta.title = tags
                                .get("title")
                                .or_else(|| tags.get("TITLE"))
                                .cloned();
                            meta.artist = tags
                                .get("artist")
                                .or_else(|| tags.get("ARTIST"))
                                .cloned();
                        }
                    }

                    for s in parsed.streams {
                        let ctype = s.codec_type.unwrap_or_else(|| "unknown".into());
                        let cname = s.codec_name.unwrap_or_else(|| "unknown".into());
                        let fps = s
                            .avg_frame_rate
                            .as_deref()
                            .and_then(parse_fraction)
                            .filter(|&f| f > 0.1 && f < 240.0)
                            .or_else(|| {
                                s.r_frame_rate
                                    .as_deref()
                                    .and_then(parse_fraction)
                                    .filter(|&f| f > 0.1 && f < 240.0)
                            });
                        let sr = s.sample_rate.as_deref().and_then(|r| r.parse::<u32>().ok());
                        let br = s.bit_rate.as_deref().and_then(|r| r.parse::<u64>().ok());

                        if ctype == "video" && !meta.has_video && cname != "mjpeg" && cname != "png"
                        {
                            meta.has_video = true;
                            meta.width = s.width.unwrap_or(0);
                            meta.height = s.height.unwrap_or(0);
                            meta.fps = fps.unwrap_or(30.0);
                        } else if ctype == "video" && !meta.has_video {
                            // Could be cover art or animated image/gif
                            let ext = path
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                                .to_ascii_lowercase();
                            if matches!(ext.as_str(), "gif" | "webp" | "mp4" | "mkv" | "webm" | "avi" | "mov") {
                                meta.has_video = true;
                                meta.width = s.width.unwrap_or(0);
                                meta.height = s.height.unwrap_or(0);
                                meta.fps = fps.unwrap_or(15.0);
                            }
                        } else if ctype == "audio" && !meta.has_audio {
                            meta.has_audio = true;
                            meta.sample_rate = sr.unwrap_or(44100);
                            meta.channels = s.channels.unwrap_or(2);
                        }

                        meta.streams.push(StreamInfo {
                            index: s.index.unwrap_or(0),
                            codec_type: ctype,
                            codec_name: cname,
                            width: s.width,
                            height: s.height,
                            fps,
                            sample_rate: sr,
                            channels: s.channels,
                            bit_rate: br,
                        });
                    }

                    return Ok(meta);
                }
            }
        }
    }

    // Pure-Rust fallback using GIF / Symphonia
    inspect_media_pure_rust(path, file_name, file_size_bytes)
}

fn inspect_media_pure_rust(
    path: &Path,
    file_name: String,
    file_size_bytes: u64,
) -> Result<MediaMetadata> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "gif" {
        let file = fs::File::open(path)?;
        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        let mut dec = opts.read_info(file)?;
        let w = dec.width() as u32;
        let h = dec.height() as u32;
        let mut total_cs = 0u64;
        let mut count = 0u64;
        while let Some(f) = dec.read_next_frame()? {
            total_cs += if f.delay == 0 { 10 } else { f.delay as u64 };
            count += 1;
        }
        let dur = total_cs as f64 / 100.0;
        let fps = if dur > 0.0 { count as f64 / dur } else { 10.0 };
        return Ok(MediaMetadata {
            path: path.display().to_string(),
            file_name,
            format_name: "gif".into(),
            file_size_bytes,
            duration_secs: dur,
            bit_rate: None,
            has_video: true,
            has_audio: false,
            width: w,
            height: h,
            fps,
            sample_rate: 0,
            channels: 0,
            title: None,
            artist: None,
            streams: vec![StreamInfo {
                index: 0,
                codec_type: "video".into(),
                codec_name: "gif".into(),
                width: Some(w),
                height: Some(h),
                fps: Some(fps),
                sample_rate: None,
                channels: None,
                bit_rate: None,
            }],
        });
    }

    let file = fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if !ext.is_empty() {
        hint.with_extension(&ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .context("Unsupported media container format")?;

    let mut meta = MediaMetadata {
        path: path.display().to_string(),
        file_name,
        format_name: ext.to_uppercase(),
        file_size_bytes,
        sample_rate: 44100,
        channels: 2,
        fps: 0.0,
        ..Default::default()
    };

    for (idx, track) in probed.format.tracks().iter().enumerate() {
        let sr = track.codec_params.sample_rate;
        let ch = track.codec_params.channels.map(|c| c.count() as u16);
        if let (Some(n_frames), Some(rate)) = (track.codec_params.n_frames, sr) {
            if rate > 0 {
                meta.duration_secs = meta.duration_secs.max(n_frames as f64 / rate as f64);
            }
        }
        if sr.is_some() {
            meta.has_audio = true;
            meta.sample_rate = sr.unwrap_or(44100);
            meta.channels = ch.unwrap_or(2);
        }
        meta.streams.push(StreamInfo {
            index: idx,
            codec_type: if sr.is_some() { "audio" } else { "unknown" }.into(),
            codec_name: format!("{:?}", track.codec_params.codec),
            width: None,
            height: None,
            fps: None,
            sample_rate: sr,
            channels: ch,
            bit_rate: None,
        });
    }

    Ok(meta)
}

/// Extracts a high-quality PNG/JPEG video frame screenshot at `timestamp_secs`.
pub fn capture_screenshot(input: &Path, timestamp_secs: f64, output: &Path) -> Result<()> {
    if let Some(ffmpeg) = find_tool("ffmpeg") {
        let mut cmd = Command::new(ffmpeg);
        configure_background_cmd(&mut cmd);
        let status = cmd
            .args(["-y", "-ss", &format!("{:.3}", timestamp_secs.max(0.0)), "-i"])
            .arg(input)
            .args(["-frames:v", "1", "-q:v", "2"])
            .arg(output)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .status()
            .context("Failed to execute ffmpeg for screenshot")?;
        if status.success() {
            return Ok(());
        }
    }

    // Fallback for GIF using pure-Rust decoder
    if input
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.eq_ignore_ascii_case("gif"))
        .unwrap_or(false)
    {
        let mut player = crate::playback::Player::open_path(input)
            .map_err(|e| anyhow!("Failed to open GIF: {:?}", e))?;
        let mut last_rgba: Option<(u32, u32, Vec<u8>)> = None;
        while player.decode_frame().is_ok() {
            let pts = player
                .next_frame_presentation_time()
                .map(|t| t.seconds())
                .unwrap_or(0.0);
            if let Ok(df) = player.advance() {
                if let Some(vf) = df.video_frame {
                    let w = vf.width();
                    let h = vf.height();
                    let pixels = vf.lock().pixels(0).to_vec();
                    last_rgba = Some((w, h, pixels));
                }
            }
            if pts >= timestamp_secs {
                break;
            }
        }
        if let Some((w, h, rgba)) = last_rgba {
            image::save_buffer(output, &rgba, w, h, image::ColorType::Rgba8)
                .context("Failed to save PNG screenshot")?;
            return Ok(());
        }
    }

    Err(anyhow!(
        "Could not extract frame screenshot (ensure FFmpeg is available for video codecs)"
    ))
}

/// Converts, trims, extracts audio, or applies offline Audio Booster gain to a media file.
pub fn convert_or_trim_media(
    input: &Path,
    output: &Path,
    start_secs: Option<f64>,
    duration_secs: Option<f64>,
    audio_only: bool,
    boost_percent: Option<f32>,
) -> Result<()> {
    let ffmpeg = find_tool("ffmpeg")
        .ok_or_else(|| anyhow!("FFmpeg binary not found on PATH or C:\\ffmpeg\\bin"))?;

    let mut cmd = Command::new(ffmpeg);
    configure_background_cmd(&mut cmd);
    cmd.arg("-y");

    if let Some(ss) = start_secs {
        if ss > 0.0 {
            cmd.args(["-ss", &format!("{:.3}", ss)]);
        }
    }

    cmd.arg("-i").arg(input);

    if let Some(dur) = duration_secs {
        if dur > 0.0 {
            cmd.args(["-t", &format!("{:.3}", dur)]);
        }
    }

    if audio_only {
        cmd.arg("-vn");
    }

    if let Some(boost) = boost_percent {
        let factor = (boost / 100.0).clamp(0.1, 5.0);
        if (factor - 1.0).abs() > 0.01 {
            // Apply volume boost + soft limiter so exported audio never clips!
            cmd.args([
                "-af",
                &format!("volume={:.2},alimiter=limit=0.97:level=false", factor),
            ]);
        }
    }

    cmd.arg(output);

    let out = cmd.output().context("Failed to run FFmpeg conversion")?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow!("FFmpeg conversion failed: {}", stderr.trim()));
    }
    Ok(())
}

/// Formats seconds into `MM:SS` or `HH:MM:SS`.
pub fn format_duration(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "00:00".to_string();
    }
    let total = seconds.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}
