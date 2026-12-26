<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Ein schneller, schlanker plattformübergreifender Mediaplayer in Rust.</b><br>
  Spiele Videos und Audio mit schwebenden Bedienelementen, bis zu 300 % Audio-Boost,
  automatischem Bild-in-Bild (PiP) und Echtzeit-Audiovisualizer ab.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Deutsch</b> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Download</a> · <a href="../ARCHITECTURE.md">Architektur</a> · <a href="#screenshots">Screenshots</a> · <a href="#unterstützte-formate">Formate</a> · <a href="#installation">Installation</a> · <a href="#cli-toolkit">CLI</a> · <a href="../../CHANGELOG.md">Changelog</a>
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
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player mit schwebender Steuerungsleiste">
  <br>
  <sub>Schwebende Glas-Steuerungsleiste über dem Video — blendet sich während der Wiedergabe automatisch aus, mit scharfen Vektor-Icons.</sub>
</p>

---

## Funktionen

- GPU-beschleunigte Desktop-Oberfläche auf Basis von `eframe` und `egui`
- Schwebende, automatisch ausblendende Wiedergabesteuerung über dem Video
- 10-Sekunden-Sprungtasten und Wiedergabegeschwindigkeiten von `0.5x` bis `2.0x`
- Lautstärke-Boost von `0 %` bis `300 %` mit Soft-Clipping zur Reduzierung von Verzerrungen
- Automatischer rahmenloser Always-on-Top-PiP-Modus beim Minimieren
- Echtzeit-32-Band-FFT-Visualizer für Audiodateien
- Nativer Windows-Installer und benutzerbezogene Linux-Desktop-Integration
- `rusty-media`-CLI für Inspektion, Einzelbild-Aufnahme, Konvertierung und Wiedergabe

---

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="Startbildschirm">
      <br><sub>Aufgeräumter Verlaufshintergrund mit Drag-and-Drop &amp; Standard-App-Button</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="Videowiedergabe">
      <br><sub>Schwebendes Dock mit 10s-Icons, 0–300 % Audio-Boost &amp; PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="Audio-Visualizer">
      <br><sub>Echtzeit-32-Band-FFT-Spektrum für Audiotracks</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="Windows-Setup">
      <br><sub>Eigenständige <code>RustyPlayer-Setup.exe</code> mit Standard-App-Abfrage nach dem Setup</sub>
    </td>
  </tr>
</table>

---

## Architekturübersicht

Rusty Player verbindet eine GPU-gerenderte Rust-Oberfläche, eine synchronisierte Wiedergabe- & DSP-Engine sowie native Betriebssystem-Integration:

| Ebene | Komponente | Aufgabe |
| --- | --- | --- |
| **Desktop-GUI** | `rusty-player.exe` / `rusty-player` | GPU-gerenderte `egui`-Oberfläche, schwebende Steuerung und automatisches PiP |
| **Windows-Setup** | `RustyPlayer-Setup.exe` | Eigenständiger Installer für Dateizuordnungen sowie Startmenü- und Desktop-Verknüpfungen |
| **CLI-Toolkit** | `rusty-media.exe` / `rusty-media` | Medien inspizieren, Frames speichern, konvertieren/schneiden, Offline-Boost anwenden und in der GUI öffnen |
| **Engine & DSP** | `engine.rs`, `dsp.rs` | Timing & Geschwindigkeit, begrenztes Video-Buffering, Gain-Steuerung, Soft-Clipping & FFT-Analyse |
| **Decoder & Ausgabe** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | Reines Rust Audio-/GIF-Decoding, FFmpeg-Videodecoding, GPU-Textur-Upload & Plattform-Audioausgabe |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="Rusty Player Architekturdiagramm">
  </a>
</p>

Alle technischen Details findest du in **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)**.

---

## Unterstützte Formate

| Kategorie | Formate | Backend |
| --- | --- | --- |
| **Video & Animation** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | Reines Rust GIF + universelle FFmpeg-RGBA-Pipe |
| **Audio** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | Reines Rust `symphonia` / `lewton` / `rodio` + FFmpeg-Fallback |

Der Windows-Installer registriert unterstützte Dateiendungen unter **Standard-Apps** und **Öffnen mit…**. Unter Linux ist FFmpeg optional und für Videoformate erforderlich, die nicht von den integrierten Decodern unterstützt werden.

---

## Installation

### Option 1 — Ein-Klick-Windows-Setup (Empfohlen)
1. Lade **`RustyPlayer-Setup.exe`** unter **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** herunter.
2. Starte die Datei und klicke auf **Install Rusty Player** (installiert nach `%LOCALAPPDATA%\Programs\RustyPlayer` ohne Administratorrechte).
3. Wähle auf der nächsten Seite (**"Make Rusty Player your default app?"**) entweder **Yes, Make Default App** oder **Skip / Not Now**.

### Option 2 — Selbstinstallierende `rusty-player.exe`
- Starte `rusty-player.exe` und klicke auf **Install to Windows**, oder nutze die CLI-Flags:
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### Option 3 — Installation unter Linux (`x86_64`)
Lade ein Paket unter **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** herunter:

- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **Andere Linux-Distributionen (`.tar.gz` — Arch, Fedora, openSUSE usw.):**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### Option 4 — Aus dem Quellcode kompilieren

Installiere Rust stable und die im [Release-Workflow](../../.github/workflows/release-linux.yml) gelisteten Audio-/GUI-Entwicklungsbibliotheken:

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

Unter Windows kannst du nach `rusty-player.exe` den eigenständigen Installer bauen:

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## Tastenkürzel

| Taste | Aktion |
| --- | --- |
| `Space` / Klick aufs Video | Wiedergabe / Pause |
| `←` / `→` | `-10s` / `+10s` springen |
| `↑` / `↓` | Lautstärke / Boost `+10 %` / `-10 %` (bis `300 %`) |
| `M` | Stummschalten |
| `P` oder **Fenster minimieren** | **Bild-in-Bild (PiP)** umschalten |
| `F` / `F11` / Doppelklick | Vollbild umschalten |
| `Esc` | Vollbild oder PiP beenden |

---

## CLI-Toolkit

`rusty-media` wird zusammen mit der Desktop-App für Skripte und Power-User ausgeliefert:

```powershell
# Container, Auflösung, Codecs, Bitrate & Streams prüfen
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# Einzelbild-Screenshot bei Sekunde 12,5 speichern
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# Schneiden, konvertieren, Audio extrahieren oder 200 % Boost offline einrechnen
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# Datei(en) in der Rusty-Player-GUI öffnen
rusty-media play movie.mkv
```

---

## Dokumentation

| Dokument | Inhalt |
| --- | --- |
| [Architekturübersicht](../ARCHITECTURE.md) | Rust-Interna, DSP-Soft-Clipping, Auto-PiP-Lebenszyklus & HKCU-Registrierung |
| [Changelog](../../CHANGELOG.md) | Versionsverlauf (`v1.0.0`) |
| [Mitwirken](../../CONTRIBUTING.md) | Entwicklungsumgebung, Prüfungen & Richtlinien für Beiträge |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | Fehlerberichte und Funktionswünsche |

---

## Lizenz

Dual-lizenziert unter **[MIT License](../../LICENSE-MIT)** und **[Apache License, Version 2.0](../../LICENSE-APACHE)**.

## Star-Verlauf

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
