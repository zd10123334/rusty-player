# Rusty Player (`rusty-player`)

A modern, hardware-accelerated **Rust desktop media player**, **400% Turbo Audio Booster**, **Picture-in-Picture (PiP)** player, **real-time FFT Audio Visualizer**, and **CLI media toolkit** — built on an enhanced, pure-Rust `rust_media` core framework.

---

## Key Features

- **Modern Desktop GUI (`rusty-player`)**
  - Sleek dark studio UI with drag-and-drop media loading, playlist queue, timeline scrubbing, and playback speed control (`0.5x` – `3.0x`).
  - **400% Turbo Audio Booster & Anti-Distortion Soft Limiter**: Boost quiet videos, lectures, and music up to **400% (+12 dB)** cleanly without harsh digital clipping, plus an optional **+35% Loudness Punch** enhancer.
  - **3-Band Studio Equalizer**: Real-time Biquad Bass (`110 Hz`), Vocal/Mid (`1.1 kHz`), and Treble (`7.5 kHz`) filters with instant presets (*Bass Boost*, *Vocal Clarity*, *Cinema V-Shape*, *Night Mode*) and a live peak output meter.
  - **Picture-in-Picture (PiP) Mode**: One-click (`P`) compact border-friendly **Always-on-Top** floating window so you can watch videos while coding or browsing.
  - **Real-Time FFT Spectrum & Oscilloscope Visualizer**: 32-band logarithmic Hann-windowed FFT spectrum analyzer + waveform oscilloscope (*Bars*, *Wave*, and *Dual Neon* modes, plus optional video overlay).
  - **Built-in Studio Tools**: Inspect elementary streams, capture 1-click PNG/JPEG video frame screenshots, trim clips, extract audio, or permanently bake Audio Boost gain into exported files.

- **Broad Format Support**
  - **Video & Animation**: `MP4`, `MKV`, `WebM`, `AVI`, `MOV`, `WMV`, `FLV`, `MPEG-TS`, `M4V`, `MPEG`, and animated `GIF` (via pure-Rust decoders + seamless FFmpeg acceleration).
  - **Audio**: `MP3`, `FLAC`, `WAV`, `Ogg Vorbis`, `Opus`, `AAC`, `M4A`, and `AIFF` (via pure-Rust Symphonia, Lewton & Rodio).

- **CLI Media Toolkit (`rusty-media`)**
  - `rusty-media inspect <file> [--json]` — Detailed container, codec, bitrate, FPS, and stream metadata inspector.
  - `rusty-media screenshot <input> -t 5.0 -o frame.png` — Extract high-quality video/GIF frame screenshots.
  - `rusty-media convert <input> <output> [--start 10 --duration 20 --audio-only --boost 200]` — Convert formats, trim clips, extract audio, or bake volume boost offline.
  - `rusty-media play <files...>` — Launch the `rusty-player` desktop app directly from the terminal.

---

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` / Click Canvas | Play / Pause |
| `←` / `→` | Seek `-5s` / `+5s` |
| `↑` / `↓` | Volume / Audio Boost `+10%` / `-10%` (up to `400%`) |
| `M` | Mute / Unmute |
| `P` | Toggle **Picture-in-Picture (Always on Top)** |
| `F` / `F11` / Double-Click | Toggle Fullscreen |

---

## Building & Installing

```bash
# Run unit & integration tests
cargo test

# Build optimized release binaries
cargo build --release

# Install rusty-player (GUI) and rusty-media (CLI) onto your system PATH
cargo install --path .
```

> **Tip:** Having `ffmpeg` / `ffprobe` on your `PATH` unlocks universal hardware-friendly video decoding, stream inspection, and format conversion across all containers (`MP4`, `MKV`, `WebM`, `AVI`, `MOV`, etc.), while pure-Rust decoders (`symphonia`, `lewton`, `gif`, `rodio`) work out-of-the-box with zero external dependencies.

---

## License

Dual-licensed under the [Apache License, Version 2.0](LICENSE-APACHE) and the [MIT License](LICENSE-MIT).
