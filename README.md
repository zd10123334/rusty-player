<p align="center">
  <img src="assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>A fast, lightweight cross-platform media player built in Rust.</b><br>
  Play video and audio with floating controls, up to 300% audio boost,
  automatic Picture-in-Picture, and a real-time audio visualizer.
</p>

<p align="center">
  <b>English</b> · <a href="docs/readme/README.ar.md">العربية</a> · <a href="docs/readme/README.zh-CN.md">简体中文</a> · <a href="docs/readme/README.ja.md">日本語</a> · <a href="docs/readme/README.es.md">Español</a> · <a href="docs/readme/README.fr.md">Français</a> · <a href="docs/readme/README.de.md">Deutsch</a> · <a href="docs/readme/README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Download</a> · <a href="docs/ARCHITECTURE.md">Architecture</a> · <a href="#screenshots">Screenshots</a> · <a href="#supported-formats">Formats</a> · <a href="#install-on-windows">Install</a> · <a href="#cli-toolkit">CLI</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img alt="Platform: Windows & Linux" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux-0078d4?style=flat&labelColor=18181b&logo=linux&logoColor=white">
  <img alt="Language: Rust" src="https://img.shields.io/badge/built%20with-Rust%202024-ee6430?style=flat&labelColor=18181b&logo=rust&logoColor=white">
  <img alt="Audio Booster: up to 300%" src="https://img.shields.io/badge/audio%20boost-up%20to%20300%25-f97316?style=flat&labelColor=18181b">
  <img alt="Auto PiP on Minimize" src="https://img.shields.io/badge/PiP-Auto%20on%20Minimize-6366f1?style=flat&labelColor=18181b">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/zd10123334/rusty-player?style=flat&labelColor=18181b&color=10b981"></a>
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-0d9488?style=flat&labelColor=18181b">
</p>

<p align="center">
  <img src="docs/screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player playing HD video with floating glass controls, 10s skip icons, 0-300% boostable volume slider, and PiP button">
  <br>
  <sub>Floating glass transport dock over live video playback — auto-hides cleanly while watching, with crisp custom vector icons.</sub>
</p>

---

## Features

- GPU-accelerated desktop UI built with `eframe` and `egui`
- Floating, auto-hiding playback controls over video
- 10-second seek buttons, playback rates (`0.5x` to `2.0x`), and video scaling modes (**Fit**, **Crop/Fill**, **Stretch**, `16:9`, `4:3`, `21:9`, `1:1`)
- Volume boost from `0%` to `300%`, with soft clipping to reduce distortion
- Automatic borderless, always-on-top PiP mode when minimizing
- Real-time 32-band FFT visualizer for audio
- Built-in automatic update checker and one-click updater via GitHub Releases
- Native Windows installer and user-level Linux desktop integration
- `rusty-media` CLI for inspection, frame capture, conversion, and playback

---

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/home-v1.1.png" alt="Rusty Player Home Screen">
      <br><sub>Clean gradient home screen with drag-and-drop &amp; Default App button</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/video-playback-v1.1.png" alt="Video Playback with Floating Controls">
      <br><sub>Floating glass dock with 10s skip icons, 0–300% volume booster &amp; PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/audio-player-v1.1.png" alt="Live Audio FFT Visualizer Stage">
      <br><sub>Real-time 32-band FFT spectrum visualizer for audio tracks</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/setup-wizard-v1.1.png" width="380" alt="Rusty Player Windows Setup Wizard">
      <br><sub>Standalone <code>RustyPlayer-Setup.exe</code> with post-install Default App prompt</sub>
    </td>
  </tr>
</table>

---

## Architecture Overview

Rusty Player combines a GPU-rendered Rust interface, a synchronized playback and DSP engine, and native platform integration:

| Layer | Component | Role |
| --- | --- | --- |
| **Desktop GUI** | `rusty-player.exe` / `rusty-player` | GPU-rendered `egui` interface, floating controls, and automatic PiP |
| **Windows Setup** | `RustyPlayer-Setup.exe` | Standalone installer that registers file associations and creates Start Menu and Desktop shortcuts |
| **CLI Toolkit** | `rusty-media.exe` / `rusty-media` | Inspect media, capture frames, convert or trim files, apply offline audio boost, and open files in the GUI |
| **Engine and DSP** | `engine.rs`, `dsp.rs` | Playback timing and speed, bounded video buffering, gain control, soft clipping, and FFT analysis |
| **Decoders and output** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | Pure-Rust audio and GIF decoding, FFmpeg video decoding, GPU texture upload, and platform audio output |

<p align="center">
  <a href="docs/ARCHITECTURE.md">
    <img src="docs/architecture.svg" width="820" alt="Rusty Player End-to-End Rust Architecture">
  </a>
</p>

See the full deep-dive in **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)**.

---

## Supported Formats

| Category | Formats | Backend |
| --- | --- | --- |
| **Video & Animation** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | Pure-Rust GIF + Universal FFmpeg RGBA Pipe |
| **Audio** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | Pure-Rust `symphonia` / `lewton` / `rodio` + FFmpeg fallback |

The Windows installer registers supported media extensions with **Default Apps** and **Open with…**. FFmpeg is optional for Linux and needed for video formats not handled by the built-in decoders.

---

## Install on Windows

### Option 1 — One-Click Windows Setup (Recommended)
1. Download **`RustyPlayer-Setup.exe`** from **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**.
2. Run it and click **Install Rusty Player** (installs cleanly to `%LOCALAPPDATA%\Programs\RustyPlayer` — no Administrator prompt needed).
3. On the next screen (**"Make Rusty Player your default app?"**), choose **Yes, Make Default App** to open Windows Default Apps or **Skip / Not Now** to start watching right away.

### Option 2 — Self-Installing Standalone `rusty-player.exe`
- Run `rusty-player.exe` directly and click **Install to Windows** on the home screen, or use CLI flags:
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### Option 3 — Install on Linux (`x86_64`)
Download either package from **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**:

- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **Any Linux Distro (`.tar.gz` — Arch, Fedora, openSUSE, etc.):**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### Option 4 — Build from Source

Install Rust stable and the platform audio/GUI development libraries listed in the
[release workflow](.github/workflows/release-linux.yml). Then build the project:

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

On Windows, build the standalone setup executable after producing `rusty-player.exe`:

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` / Click Video | Play / Pause |
| `←` / `→` | Skip `-10s` / `+10s` |
| `↑` / `↓` | Volume / Audio Boost `+10%` / `-10%` (up to `300%`) |
| `M` | Mute / Unmute |
| `P` or **Minimize Window** | Toggle **Picture-in-Picture** (Always on Top) |
| `A` | Cycle video scaling (**Fit / Crop / Stretch / 16:9 / 4:3 / 21:9 / 1:1**) |
| `F` / `F11` / Double-Click | Toggle Fullscreen |
| `Esc` | Exit Fullscreen or PiP |

---

## CLI Toolkit

`rusty-media.exe` ships alongside the desktop app for power users and scripts:

```powershell
# Inspect container, resolution, codecs, bitrate & streams
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# Capture a frame screenshot at 12.5 seconds
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# Trim, convert, extract audio, or bake 200% audio boost offline
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# Open file(s) in Rusty Player GUI
rusty-media play movie.mkv
```

---

## Documentation

| Document | Contents |
| --- | --- |
| [Architecture Overview](docs/ARCHITECTURE.md) | Layer-by-layer Rust internals, DSP soft-clipping math, Auto-PiP lifecycle & HKCU registration |
| [Changelog](CHANGELOG.md) | Release history (`v1.0.0`) |
| [Contributing](CONTRIBUTING.md) | Development setup, checks, and contribution guidance |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | Bug reports and feature requests |

---

## License

Dual-licensed under the **[MIT License](LICENSE-MIT)** and **[Apache License, Version 2.0](LICENSE-APACHE)**.

## Star History

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
