<p align="center">
  <img src="assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>A fast, lightweight Windows Media Player alternative built in pure Rust —<br>
  featuring a sleek gradient canvas, floating glass controls over video, a 300% Audio Booster slider, and automatic Picture-in-Picture on minimize.</b><br>
  No Electron, no .NET runtime, no WebView2, and no Administrator prompt required to install.
</p>

<p align="center">
  <b>English</b> · <a href="docs/readme/README.ar.md">العربية</a> · <a href="docs/readme/README.zh-CN.md">简体中文</a> · <a href="docs/readme/README.ja.md">日本語</a> · <a href="docs/readme/README.es.md">Español</a> · <a href="docs/readme/README.fr.md">Français</a> · <a href="docs/readme/README.de.md">Deutsch</a> · <a href="docs/readme/README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Download</a> · <a href="docs/ARCHITECTURE.md">Architecture</a> · <a href="#screenshots">Screenshots</a> · <a href="#supported-formats">Formats</a> · <a href="#install-on-windows">Install</a> · <a href="#cli-toolkit">CLI</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img alt="Platform: Windows & Linux" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux-0078d4?style=flat&labelColor=18181b&logo=linux&logoColor=white">
  <img alt="Language: Rust" src="https://img.shields.io/badge/built%20with-Rust%202021-ee6430?style=flat&labelColor=18181b&logo=rust&logoColor=white">
  <img alt="Audio Booster: up to 300%" src="https://img.shields.io/badge/audio%20boost-up%20to%20300%25-f97316?style=flat&labelColor=18181b">
  <img alt="Auto PiP on Minimize" src="https://img.shields.io/badge/PiP-Auto%20on%20Minimize-6366f1?style=flat&labelColor=18181b">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/zd10123334/rusty-player?style=flat&labelColor=18181b&color=10b981"></a>
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-0d9488?style=flat&labelColor=18181b">
</p>

<p align="center">
  <img src="docs/screenshots/video-playback.png" width="780" alt="Rusty Player playing HD video with floating glass controls, 10s skip icons, 0-300% boostable volume slider, and PiP button">
  <br>
  <sub>Floating glass transport dock over live video playback — auto-hides cleanly while watching, with crisp custom vector icons.</sub>
</p>

---

## Highlights

- **Feels Built for Windows 11, Engineered in Rust:** Pure GPU-accelerated rendering via `eframe` / `egui` over a rich midnight-indigo-to-ember gradient background — instant launch, minimal RAM usage, zero Electron or WebView2 bloat.
- **Floating Glass Controls Over Video:** Semi-transparent rounded dock floats directly over your video and fades out after 2 seconds of mouse inactivity. Includes Play/Pause, **circular `10s` back/forward skip buttons**, playback speed (`0.5x` – `2.0x`), repeat, queue, PiP, and fullscreen.
- **Simple 0% – 300% Audio Booster Slider:** Just drag the regular volume slider past **100%** (up to **300%**) whenever a movie, lecture, or song is too quiet. A transparent `tanh` soft-clipping limiter runs silently in the DSP pipeline so boosted audio never crackles or distorts.
- **Automatic Picture-in-Picture (PiP) on Minimize:** Minimize the window while playing any video or audio and Rusty Player automatically pops into a compact, borderless, **Always-on-Top** PiP mini-player in the bottom-right corner. Drag anywhere to move it, or click **Back** / double-click / press `P` or `Esc` to return to the regular window.
- **One-Click Native Windows Installer (No Admin Needed):** Download `RustyPlayer-Setup.exe` (or click **Install to Windows** inside `rusty-player.exe`) to register Rusty Player in **Windows Settings → Apps → Default Apps**, **Open with…**, **Installed Apps** (with built-in uninstaller), Start Menu, and Desktop.
- **Live Audio Visualizer Stage:** Playing music (`MP3`, `FLAC`, `WAV`, `Ogg`, `Opus`, `M4A`) displays a smooth 32-band real-time FFT spectrum over the gradient backdrop.

---

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/home.png" alt="Rusty Player Home Screen">
      <br><sub>Clean gradient home screen with drag-and-drop &amp; Default App button</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/video-playback.png" alt="Video Playback with Floating Controls">
      <br><sub>Floating glass dock with 10s skip icons, 0–300% volume booster &amp; PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/audio-player.png" alt="Live Audio FFT Visualizer Stage">
      <br><sub>Real-time 32-band FFT spectrum visualizer for audio tracks</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/setup-wizard.png" width="380" alt="Rusty Player Windows Setup Wizard">
      <br><sub>Standalone <code>RustyPlayer-Setup.exe</code> with post-install Default App prompt</sub>
    </td>
  </tr>
</table>

---

## Architecture Overview

Rusty Player unifies a **GPU-rendered Rust frontend**, a **synchronized A/V playback & DSP engine**, **pure-Rust + FFmpeg decoders**, and **native Windows OS registration** into one fast codebase:

| Layer | Component | Role |
| --- | --- | --- |
| **Desktop GUI** | `rusty-player.exe` | GPU-rendered `egui` canvas, gradient backdrop, auto-hiding floating dock, custom vector icons, and Auto-PiP on minimize |
| **Windows Setup** | `RustyPlayer-Setup.exe` | Standalone `.exe` embedding `rusty-player.exe` + `.ico`, HKCU Default Apps & Open With registration, post-install default-app wizard |
| **CLI Toolkit** | `rusty-media.exe` | Terminal media `inspect` (JSON/table), frame `screenshot`, `convert` / trim / offline audio boost, and `play` |
| **Engine & DSP** | `engine.rs` · `dsp.rs` | Synchronized wallclock & speed control, bounded 24-frame RGBA video queue, 0–300% boost + soft-clip limiter, 1024-pt Hann FFT |
| **Decoders & Output** | `symphonia` · `rodio` · `lewton` · `gif` · FFmpeg | Pure-Rust audio & animated GIF decoding, universal FFmpeg video pipe, OpenGL texture upload & WASAPI audio output |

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

All 20 extensions are automatically registered with Windows **Default Apps** and **Open with…** during installation.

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
  sudo apt install ./rusty-player_1.3.0_amd64.deb
  ```
- **Any Linux Distro (`.tar.gz` — Arch, Fedora, openSUSE, etc.):**
  ```bash
  tar -xzf rusty-player-1.3.0-linux-x86_64.tar.gz
  cd rusty-player-1.3.0-linux-x86_64
  ./install.sh
  ```

### Option 4 — Build from Source
Requires Rust (`stable`) and a C/GNU or MSVC linker:
```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

# Run unit & integration tests
cargo test

# Build release player + CLI
cargo build --release --bin rusty-player --bin rusty-media

# Build standalone RustyPlayer-Setup.exe with rusty-player.exe embedded inside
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
| [Changelog](CHANGELOG.md) | Complete version history (`v1.0.0` → `v1.3.0`) |
| [Contributing & Issues](https://github.com/zd10123334/rusty-player/issues) | Bug reports, feature requests, and pull requests |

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
