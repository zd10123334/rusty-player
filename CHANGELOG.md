# Changelog

All notable changes to **Rusty Player** are documented in this file.

## [v1.1.1] — 2026-12-26

### Fixed
- **Windows Borderless Fullscreen Sizing & WebView2 Bounds**: Fixed fullscreen mode hiding the taskbar without expanding the player surface across the entire monitor. Fullscreen now synchronously sizes the frameless Win32 window to exact monitor bounds, disables DWM corner rounding while fullscreen, and locks WebView2 bounds to the full viewport on every resize and fullscreen transition.
- **Smart Picture-in-Picture (PiP) Behavior**:
  - PiP now resets cleanly to a compact small rectangle (`430×242`) every time you exit and re-enter it.
  - Auto-PiP on minimize now triggers **only when a video is actively playing** (paused video, audio-only, or Home screen minimize normally).
  - Minimizing from the **Windows taskbar** now triggers Auto-PiP immediately via both `WindowEvent::Resized(0, 0)` detection and the `ShowWindowAsync` Win32 `IsIconic` watchdog.
- **Rust Edition 2024 & Setup Wizard Polish**: Upgraded the crate to Rust Edition 2024 (`rustc 1.101.0`) and refreshed the Windows Setup wizard to match the borderless slate-and-crimson Liquid Glass theme.

## [v1.1.0] — 2026-12-26

### Added — True Borderless Liquid Glass UI & Rusted Metal App Icon
- **Real GPU-Blurred Liquid Glass Interface (`tao` + `wry` WebView2 / WebKitGTK + HTML5/CSS3)**: Replaced flat translucent shapes with genuine real-time `backdrop-filter: blur(34px) saturate(195%)` frosted Liquid Glass that physically blurs live video and atmospheric light behind every floating pill, orb, popover, and waveform capsule.
- **Borderless Frameless Window That Merges with the Background**: Removed harsh boxed borders and the native OS titlebar border (`DWMWA_WINDOW_CORNER_PREFERENCE` rounded corners + seamless merged window controls) so the Home screen, Audio stage, and floating glass controls melt organically into the backdrop.
- **New Rusted-Metal Industrial Play Icon**: Updated the app icon across the Home screen, Windows `.exe`/`.ico`, `RustyPlayer-Setup.exe`, taskbar, and Start Menu with the new rusted riveted Play emblem.
- **Signature Liquid Glass Scrubber, Orbs & Audio Capsule**: Pure-white elapsed timeline track with a white-rimmed crimson playhead knob (`#EC4856`), circular frosted glass transport orbs (plus a large centered frosted Play orb on paused video), single `0%–300%` Web Audio booster slider with `tanh` soft-clipping limiter, and a live 60fps frosted waveform capsule with crimson needle.
- **Pure Black Video Canvas Preserved**: Video letterbox/pillarbox margins remain pure cinema black (`#000000`) across all 7 Fit / Crop / Stretch / Aspect modes.

### Performance — Zero-Lag Hardware Video Playback & Instant Seeking
- **Native Hardware GPU Decoding + Local HTTP 206 Byte-Range Streaming (`media_server.rs`)**: Streamed media directly from a zero-overhead Rust `127.0.0.1` HTTP `206 Partial Content` server into GPU-accelerated `<video>`, eliminating raw frame-pipe CPU lag and delivering instant 0ms seeking even on large 4K/60fps files — with automatic FFmpeg fragmented-MP4 remux/transcode fallback for `.mkv`, `.avi`, `.wmv`, `.flv`, and `.ts`.
- **Engine & DSP Optimizations**: Cached FFmpeg/FFprobe discovery with `OnceLock`, pre-planned `rustfft` + Hann windows, and eliminated per-frame audio-thread allocations in `rust_media`.

## [v1.0.4] — 2026-12-26

### Fixed
- **Pure Black Video Letterbox / Pillarbox**: When playing a video that doesn't fill the entire screen (e.g. vertical video, `4:3`, `21:9`, or `1:1` scaling), the surrounding background is now pure cinema black (`#000000`) while keeping the dark gradient backdrop on the home screen and audio visualizer stage.

## [v1.0.3] — 2026-12-25

### Enhanced (UI/UX Pro Max Polish)
- **Custom Cinema Timeline Scrubber**: Track smoothly thickens on hover, glows softly while dragging, and displays a floating timestamp preview tooltip directly above the cursor.
- **Custom 0%–300% Volume Booster Slider**: Added a clean `100%` unity notch with magnetic snap and a luminous amber-gold visual boost segment for volume levels above `100%`.
- **Smooth Controls Fade & Micro-Interactions**: Floating top/bottom glass overlays fade smoothly (`150ms` in / `280ms` out), with a crisp center icon pulse on Play/Pause or `10s` skips.
- **Refined Glassmorphic Home Card & Mirrored Audio Stage**: Added a centered Fluent glass drop-zone card with live drag-hover border highlight, embedded brand icon, shortcut hints, and a luminous mirrored 32-band FFT spectrum visualizer.

## [v1.0.2] — 2026-12-25

### Added
- **Video Fit, Crop, Stretch & Aspect Ratio Modes**: Added a floating **Fit / Aspect** selector button (and `A` shortcut) supporting **Fit Screen**, **Fill / Crop Screen**, **Stretch to Fill**, **16:9 Widescreen**, **4:3 Classic**, **21:9 Cinema**, and **Original Size (1:1)**.

## [v1.0.1] — 2026-12-25

### Added
- **Built-in Automatic Updater (`updater.rs`)**: Automatically checks GitHub Releases on launch; whenever a newer version is released, shows a clean in-app **"New version vX.Y.Z available · Update Now"** banner that downloads, silently updates, and relaunches Rusty Player automatically (Windows & Linux).

### Fixed
- **Auto Picture-in-Picture (PiP) on Minimize**: Added a native Win32 `IsIconic` minimize watchdog so minimizing the window while playing media immediately triggers borderless Always-on-Top PiP even when Windows pauses GUI repaints on minimized windows.
- **Blocked PiP Aero Snap Maximize**: Locked PiP window size (`MinInnerSize == MaxInnerSize`), disabled `Resizable`/`WS_MAXIMIZEBOX`/`WS_THICKFRAME`, and added an active maximize guard so dragging the PiP window to the top edge of the screen can never expand or fill the screen.

## [v1.0.0] — 2026-12-25 (Initial Release)

First official cross-platform release of **Rusty Player** for **Windows** and **Linux (`x86_64`)**.

### Highlights
- **Fast, Lightweight Rust Desktop Player (`rusty-player`)**: Hardware-accelerated GPU UI (`eframe` / `egui`) over a sleek midnight-indigo-to-ember gradient background with zero Electron, .NET, or WebView2 overhead.
- **Floating Glass Controls Over Video**: Semi-transparent rounded dock that auto-hides while watching, featuring crisp custom vector icons, circular **10s** back/forward skip buttons, playback speed (`0.5x` – `2.0x`), repeat, queue, and fullscreen.
- **0% – 300% Audio Booster Slider**: Drag the volume slider seamlessly past `100%` up to `300%` with a transparent `tanh` soft-clipping limiter running silently to prevent clipping and distortion.
- **Automatic Picture-in-Picture (PiP) on Minimize**: Minimizing the window while playing automatically pops into a borderless, Always-on-Top mini-player in the bottom-right corner with dedicated **Back** / close controls.
- **Real-Time Audio Visualizer**: 32-band Hann-windowed FFT spectrum visualizer when playing audio files (`MP3`, `FLAC`, `WAV`, `Ogg`, `Opus`, `AAC`, `M4A`, `AIFF`).
- **One-Click Windows Setup (`RustyPlayer-Setup.exe`)**: Self-contained installer (no admin required) with custom Fluent icon, HKCU Default Apps & Open With registration, and a dedicated post-install *"Make Rusty Player your default app?"* prompt.
- **Linux Packages (`.deb` & `.tar.gz`)**: Native Debian/Ubuntu `.deb` installer and portable `.tar.gz` bundle with `.desktop` launcher and `install.sh`.
- **CLI Media Toolkit (`rusty-media`)**: Terminal commands for `inspect`, `screenshot`, `convert` (trim / extract audio / offline audio boost), and `play`.
