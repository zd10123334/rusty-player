<p align="center">
  <img src="assets/icon.png" alt="Rusty Player Icon" width="128" />
</p>

# Rusty Player (`rusty-player`)

A **fast, lightweight, Windows-Player-style media player built in Rust** — featuring a smooth gradient canvas, floating auto-hiding controls over video, a volume slider that boosts past 100% (up to **300%** with built-in anti-distortion soft limiting), and **automatic Picture-in-Picture (PiP)** whenever you minimize the window.

---

## Features

- **Clean & Lightweight UI (Windows Media Player Feel)**
  - No bloated sidebars or cluttered tabs — just your video/audio over a sleek dark **gradient background**.
  - **Floating Glass Controls:** Semi-transparent playback controls float directly over the playing video and auto-hide cleanly after ~2 seconds of mouse inactivity.
- **Simple Volume + Audio Booster Slider (0% – 300%)**
  - Just drag the volume slider past **100%** (up to **300%**) whenever a video or track is too quiet — a built-in soft-clipping limiter runs automatically in the background so boosted audio stays clean without crackling.
- **Auto Picture-in-Picture (PiP) on Minimize**
  - Minimize the window while playing media and it automatically pops into a compact, borderless, **Always-on-Top PiP mini-player** in the bottom-right corner (or press `P` / click `⧉` anytime). Drag anywhere on the PiP window to move it, or double-click / click `⤢` to restore full size.
- **Broad Format Support**
  - **Video & Animation:** `MP4`, `MKV`, `WebM`, `AVI`, `MOV`, `WMV`, `FLV`, `MPEG-TS`, `M4V`, `MPEG`, `GIF`
  - **Audio:** `MP3`, `FLAC`, `WAV`, `Ogg Vorbis`, `Opus`, `AAC`, `M4A`, `AIFF` (with clean ambient spectrum bars on the gradient stage)
- **Companion CLI Tool (`rusty-media`)**
  - `rusty-media inspect <file> [--json]` — Inspect media streams & codecs
  - `rusty-media screenshot <input> -t 5.0 -o frame.png` — Extract a video frame
  - `rusty-media convert <input> <output> [--start S --duration D --audio-only --boost 200]` — Trim, convert, or extract audio
  - `rusty-media play <files...>` — Launch Rusty Player from the terminal

---

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` / Click Video | Play / Pause |
| `←` / `→` | Seek `-10s` / `+10s` |
| `↑` / `↓` | Volume / Audio Boost `+10%` / `-10%` |
| `M` | Mute / Unmute |
| `P` or **Minimize Window** | Picture-in-Picture (Always on Top) |
| `F` / `F11` / Double-Click | Fullscreen |
| `Esc` | Exit Fullscreen or PiP |

---

## Install on Windows

### Option 1 — One-Click Windows Installer (Recommended)
Download **`RustyPlayer-Setup.exe`** from [GitHub Releases](https://github.com/zd10123334/rusty-player/releases/latest) and double-click it!
- Installs directly into `%LOCALAPPDATA%\Programs\RustyPlayer` (no admin required)
- Registers **Rusty Player** in **Windows Settings → Apps → Default Apps**, **Open with…**, **Installed Apps** (with built-in uninstaller), Start Menu, and Desktop

### Option 2 — Direct Self-Installing `rusty-player.exe`
Even standalone `rusty-player.exe` can install itself to Windows:
- Click **"Install to Windows"** right on the home screen (or **"Set Default App"** once installed)
- Or run `rusty-player.exe --install` / `rusty-player.exe --uninstall`

### Build from Source

```bash
# 1. Build rusty-player.exe and rusty-media.exe
cargo build --release --bin rusty-player --bin rusty-media

# 2. Build standalone RustyPlayer-Setup.exe with rusty-player.exe embedded inside
$env:RUSTY_EMBED_PLAYER_EXE = "$PWD\target\release\rusty-player.exe"
cargo build --release --bin RustyPlayer-Setup
```

## License

Dual-licensed under the [Apache License, Version 2.0](LICENSE-APACHE) and the [MIT License](LICENSE-MIT).
