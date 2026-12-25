# Architecture Overview

**Rusty Player** is structured as a single Cargo crate (`rust_media`) paired with three focused native binaries, delivering a fast, low-memory media experience with zero Electron, WebView2, or .NET runtime overhead.

<p align="center">
  <img src="architecture.svg" width="880" alt="Rusty Player Architecture Diagram">
</p>

---

## Binaries & Workspace Map

| Target / Module | File | Responsibility |
| --- | --- | --- |
| **`rusty-player.exe`** | [`src/bin/rusty_player.rs`](../src/bin/rusty_player.rs) | Hardware-accelerated desktop player built with `eframe` / `egui`. Renders the gradient canvas, floating glass controls, custom vector icons, 0–300% boostable volume slider, and Auto-PiP on minimize. |
| **`RustyPlayer-Setup.exe`** | [`src/bin/rusty_setup.rs`](../src/bin/rusty_setup.rs) | Self-contained Windows GUI installer that embeds `rusty-player.exe` + `rusty-player.ico`, registers HKCU file associations (no Admin/UAC needed), and walks the user through a post-install *"Make Rusty Player your default app?"* prompt. |
| **`rusty-media.exe`** | [`src/bin/rusty_media_cli.rs`](../src/bin/rusty_media_cli.rs) | Command-line toolkit for `inspect`, `screenshot`, `convert` (trim/extract/offline boost), and launching `play`. |
| **Playback Engine** | [`engine.rs`](../engine.rs) | Master playback clock, playback speed (`0.5x` – `2.0x`), bounded 24-frame `crossbeam-channel` RGBA video pipeline, and synchronized audio sink management. |
| **Audio DSP & Visualizer** | [`dsp.rs`](../dsp.rs) | Real-time interleaved audio processor applying gain up to `300%+`, transparent `tanh` soft-clipping above `0.80` amplitude to eliminate harsh distortion, and a 1024-point Hann-windowed `rustfft` analyzer feeding 32 logarithmic spectrum bars. |
| **Windows OS Integration** | [`installer.rs`](../installer.rs) | Pure-Rust Windows Registry registration (`ProgID`, `OpenWithProgids`, `Capabilities\FileAssociations`, `RegisteredApplications`, `App Paths`, and `Uninstall`), Start Menu & Desktop shortcut creation, and clean `--uninstall`. |
| **Core Media Framework** | [`lib.rs`](../lib.rs), [`playback.rs`](../playback.rs), [`container.rs`](../container.rs), [`pixelformat.rs`](../pixelformat.rs), [`audioformat.rs`](../audioformat.rs) | Modernized Rust 2021 evolution of Servo's `rust-media` traits with pure-Rust containers/codecs (`symphonia`, `lewton`, `ogg`, `gif`) and full BT.601 YUV→RGB/RGBA conversion. |

---

## Key Design Decisions

### 1. Floating Overlays & Zero-Glyph-Dependency Icons
Every icon in the player (Play/Pause, circular `10s` skip back/forward, PiP enter/exit, Volume/Boost/Mute, Repeat, Fullscreen, Folder, Close) is rendered directly via `egui::Painter` vector primitives. This guarantees pixel-sharp rendering at any Windows DPI scaling (100%–250%) with zero broken Unicode boxes (`□`).

### 2. Automatic Picture-in-Picture (PiP) on Minimize
When media is loaded and the user clicks the standard Windows Minimize button, `check_auto_pip_on_minimize()` detects `viewport().minimized == true`, saves the current window size/position, restores the window cleanly in borderless `AlwaysOnTop` mode (`430×242`) docked in the bottom-right corner, and isolates the drag region to the video center so floating controls remain 100% responsive.

### 3. Anti-Distortion Audio Booster (`0%` – `300%`)
The volume slider extends seamlessly past `100%` up to `300%`. Samples are processed in-place inside `BoostedSource<S>`:
- Below `0.80` magnitude: bit-exact linear gain.
- Above `0.80` magnitude: smooth hyperbolic saturation `sign(x) * (0.80 + 0.20 * tanh((|x| - 0.80) / 0.20))` so boosted speech and quiet movies stay loud and clear without digital clipping.

### 4. User-Scope Windows Registration (No UAC Prompt)
Both `RustyPlayer-Setup.exe` and `rusty-player.exe --install` write strictly to `%LOCALAPPDATA%\Programs\RustyPlayer` and `HKCU\Software\...`, allowing immediate selection in **Windows Settings → Apps → Default Apps** and **Open with…** without requiring administrator privileges.
