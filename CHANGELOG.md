# Changelog

All notable changes to **Rusty Player** are documented in this file.

## [v1.3.0] — 2026-12-25

### Added
- **Standalone Windows Setup Wizard (`RustyPlayer-Setup.exe`)**: Single self-contained `.exe` embedding `rusty-player.exe` and `rusty-player.ico` with zero external script dependencies and no Administrator/UAC required.
- **Post-Install Default App Prompt**: Dedicated *"Make Rusty Player your default app?"* page right after setup completes (*Yes, Make Default App* / *Skip*).
- **Self-Installing `rusty-player.exe`**: Built-in **"Install to Windows"** / **"Set Default App"** home screen button plus `--install` and `--uninstall` flags.
- **Circular 10-Second Skip Controls**: Updated both skip buttons and `←` / `→` keys to jump `10s` backward/forward with crisp circular `10` vector arrow icons and `-10s` / `+10s` toast feedback.
- **Documentation & Localization**: Multi-language READMEs (English, العربية, 简体中文, 日本語, Español, Français, Deutsch, Русский), SVG Architecture overview, real app screenshots, and community templates.

## [v1.2.1] — 2026-12-25

### Added
- **Custom Windows 11 Fluent App Icon**: 4× supersampled midnight-indigo-to-ember squircle icon with subtle Rust gear-ring halo and glowing molten-orange play triangle (`assets/icon.png` + multi-resolution `assets/rusty-player.ico`).
- Embedded `.ico` directly into `rusty-player.exe`, live window/taskbar icon, Start Menu, Desktop shortcuts, and Windows Default Apps.

## [v1.2.0] — 2026-12-25

### Added
- **Custom Vector UI Icons**: Replaced Unicode glyphs with crisp `egui::Painter` vector icons for PiP enter/exit, Play/Pause, Volume/Boost, Repeat, Queue, and Fullscreen.
- **Windows App & File Association Registration**: Registered 20 video/audio extensions in Windows **Default Apps**, **Open with…**, and **Installed Apps**.

### Fixed
- Fixed PiP window button clickability and reliable multi-frame restoration of normal window decorations/geometry when returning from PiP mode.

## [v1.1.0] — 2026-12-25

### Changed
- **Clean Windows-Player Redesign**: Replaced heavy studio panels with a lightweight gradient canvas, auto-hiding floating glass controls over video, a single `0%` – `300%` boostable volume slider with silent soft-clipping limiter, and automatic Always-on-Top PiP when minimizing the window.

## [v1.0.0] — 2026-12-25

### Added
- Modernized legacy 2015 Servo `rust-media` codebase to Rust 2021 with pure-Rust `symphonia` / `rodio` / `lewton` / `gif` decoders, FFmpeg universal video bridge, real-time FFT visualizer, and `rusty-media` CLI toolkit.
