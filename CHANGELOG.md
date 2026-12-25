# Changelog

All notable changes to **Rusty Player** are documented in this file.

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
