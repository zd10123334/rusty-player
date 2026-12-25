use anyhow::Result;
use clap::{Parser, Subcommand};
use rust_media::tools::{
    capture_screenshot, convert_or_trim_media, format_duration, inspect_media,
};
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser)]
#[command(
    name = "rusty-media",
    version = "1.0.0",
    about = "Rusty Player CLI — Media Inspector, Frame Screenshot, Clipper, Audio Extractor & Booster"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect media container, duration, resolution, codecs, and streams
    Inspect {
        /// Path to the media file
        file: PathBuf,
        /// Output raw JSON metadata
        #[arg(long)]
        json: bool,
    },
    /// Extract a high-quality PNG/JPEG screenshot at a timestamp
    Screenshot {
        /// Path to the input video/GIF file
        input: PathBuf,
        /// Output image path (e.g. frame.png)
        #[arg(short, long, default_value = "screenshot.png")]
        output: PathBuf,
        /// Timestamp in seconds
        #[arg(short, long, default_value_t = 1.0)]
        time: f64,
    },
    /// Convert, trim, extract audio, or bake Audio Booster gain into a media file
    Convert {
        /// Input media file
        input: PathBuf,
        /// Output media file (format inferred from extension: mp4, mkv, webm, gif, mp3, wav, flac, ogg)
        output: PathBuf,
        /// Optional start time in seconds
        #[arg(long)]
        start: Option<f64>,
        /// Optional clip duration in seconds
        #[arg(long)]
        duration: Option<f64>,
        /// Strip video and export audio only
        #[arg(long)]
        audio_only: bool,
        /// Bake Audio Booster volume percentage (e.g. 200 for 200% volume with soft limiter)
        #[arg(long)]
        boost: Option<f32>,
    },
    /// Launch the Rusty Player desktop GUI with optional media file(s)
    Play {
        /// Media files or folders to open in Rusty Player
        files: Vec<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect { file, json } => {
            let meta = inspect_media(&file)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&meta)?);
            } else {
                println!("╭──────────────────────────────────────────────────────────╮");
                println!("│  RUSTY PLAYER — MEDIA INSPECTOR                          │");
                println!("╰──────────────────────────────────────────────────────────╯");
                println!("  File      : {}", meta.file_name);
                println!("  Path      : {}", meta.path);
                println!("  Format    : {}", meta.format_name);
                println!(
                    "  Duration  : {} ({:.2}s)",
                    format_duration(meta.duration_secs),
                    meta.duration_secs
                );
                println!(
                    "  File Size : {:.2} MB ({} bytes)",
                    meta.file_size_bytes as f64 / (1024.0 * 1024.0),
                    meta.file_size_bytes
                );
                if let Some(br) = meta.bit_rate {
                    println!("  Bitrate   : {} kbps", br / 1000);
                }
                if meta.has_video {
                    println!(
                        "  Video     : {}x{} @ {:.2} fps",
                        meta.width, meta.height, meta.fps
                    );
                }
                if meta.has_audio {
                    println!(
                        "  Audio     : {} Hz, {} channels",
                        meta.sample_rate, meta.channels
                    );
                }
                if !meta.streams.is_empty() {
                    println!("\n  Elementary Streams:");
                    for s in &meta.streams {
                        print!(
                            "    • Stream #{} [{}] codec={}",
                            s.index,
                            s.codec_type.to_uppercase(),
                            s.codec_name
                        );
                        if let (Some(w), Some(h)) = (s.width, s.height) {
                            print!(" {}x{}", w, h);
                        }
                        if let Some(sr) = s.sample_rate {
                            print!(" {}Hz {}ch", sr, s.channels.unwrap_or(2));
                        }
                        println!();
                    }
                }
            }
        }
        Commands::Screenshot {
            input,
            output,
            time,
        } => {
            capture_screenshot(&input, time, &output)?;
            println!(
                "✔ Saved frame screenshot at {:.2}s -> {}",
                time,
                output.display()
            );
        }
        Commands::Convert {
            input,
            output,
            start,
            duration,
            audio_only,
            boost,
        } => {
            convert_or_trim_media(&input, &output, start, duration, audio_only, boost)?;
            println!(
                "✔ Converted {} -> {}",
                input.display(),
                output.display()
            );
        }
        Commands::Play { files } => {
            let exe_dir = std::env::current_exe()?
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_default();
            let gui_name = if cfg!(windows) {
                "rusty-player.exe"
            } else {
                "rusty-player"
            };
            let candidate = exe_dir.join(gui_name);
            let bin = if candidate.exists() {
                candidate
            } else {
                PathBuf::from(gui_name)
            };
            Command::new(bin).args(&files).spawn()?;
        }
    }

    Ok(())
}
