<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Un lecteur multimédia multiplateforme rapide et léger conçu en Rust.</b><br>
  Lisez vos vidéos et musiques avec des contrôles flottants, un boost audio jusqu'à 300 %,
  un mode Picture-in-Picture automatique et un visualiseur audio en temps réel.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Télécharger</a> · <a href="../ARCHITECTURE.md">Architecture</a> · <a href="#captures-décran">Captures</a> · <a href="#formats-pris-en-charge">Formats</a> · <a href="#installation">Installation</a> · <a href="#outil-cli">CLI</a> · <a href="../../CHANGELOG.md">Historique</a>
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
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player avec barre de contrôle flottante">
  <br>
  <sub>Barre flottante translucide sur la vidéo — se masque automatiquement durant la lecture, avec icônes vectorielles nettes.</sub>
</p>

---

## Fonctionnalités

- Interface bureau accélérée par GPU conçue avec `eframe` et `egui`
- Contrôles de lecture flottants à masquage automatique sur la vidéo
- Boutons de saut de 10 secondes et vitesse de lecture de `0.5x` à `2.0x`
- Amplification du volume de `0 %` à `300 %`, avec écrêtage doux (*soft clipping*) pour réduire la distorsion
- Mode Picture-in-Picture (PiP) automatique sans bordure et toujours au premier plan lors de la réduction
- Visualiseur FFT temps réel à 32 bandes pour l'audio
- Installateur Windows natif et intégration bureau utilisateur sous Linux
- Outil CLI `rusty-media` pour l'inspection, la capture d'images, la conversion et la lecture

---

## Captures d'écran

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="Écran d'accueil">
      <br><sub>Écran d'accueil dégradé avec glisser-déposer et bouton Application par défaut</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="Lecture vidéo">
      <br><sub>Barre flottante avec saut 10s, boost volume 0–300 % et PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="Visualiseur audio">
      <br><sub>Spectre FFT temps réel 32 bandes pour les pistes audio</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="Installateur Windows">
      <br><sub><code>RustyPlayer-Setup.exe</code> autonome avec proposition d'application par défaut</sub>
    </td>
  </tr>
</table>

---

## Aperçu de l'architecture

Rusty Player réunit une interface Rust rendue sur GPU, un moteur synchronisé de lecture et DSP, ainsi qu'une intégration système native :

| Couche | Composant | Rôle |
| --- | --- | --- |
| **Interface GUI** | `rusty-player.exe` / `rusty-player` | Interface `egui` accélérée par GPU, contrôles flottants et PiP automatique |
| **Installateur Windows** | `RustyPlayer-Setup.exe` | Installateur autonome qui enregistre les extensions et crée les raccourcis Menu Démarrer et Bureau |
| **Outil CLI** | `rusty-media.exe` / `rusty-media` | Inspection média, capture d'images, conversion/découpe, boost audio hors ligne et ouverture GUI |
| **Moteur & DSP** | `engine.rs`, `dsp.rs` | Synchronisation et vitesse, mise en mémoire tampon vidéo bornée, gain, soft clipping et analyse FFT |
| **Décodeurs & sortie** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | Décodage audio/GIF pur Rust, décodage vidéo FFmpeg, textures GPU et sortie audio système |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="Architecture Rusty Player">
  </a>
</p>

Consultez la documentation technique complète dans **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)**.

---

## Formats pris en charge

| Catégorie | Formats | Moteur |
| --- | --- | --- |
| **Vidéo & animation** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | GIF pur Rust + pipeline RGBA FFmpeg universel |
| **Audio** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | `symphonia` / `lewton` / `rodio` pur Rust + repli FFmpeg |

L'installateur Windows enregistre les extensions compatibles dans **Applications par défaut** et **Ouvrir avec…**. Sous Linux, FFmpeg est optionnel et requis pour les formats vidéo non gérés par les décodeurs intégrés.

---

## Installation

### Option 1 — Installateur Windows en un clic (Recommandé)
1. Téléchargez **`RustyPlayer-Setup.exe`** depuis **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**.
2. Lancez-le et cliquez sur **Install Rusty Player** (installation dans `%LOCALAPPDATA%\Programs\RustyPlayer`, sans droits administrateur).
3. Sur l'écran suivant (**"Make Rusty Player your default app?"**), cliquez sur **Yes, Make Default App** ou **Skip / Not Now**.

### Option 2 — `rusty-player.exe` autonome auto-installable
- Lancez `rusty-player.exe` et cliquez sur **Install to Windows**, ou utilisez les options CLI :
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### Option 3 — Installer sous Linux (`x86_64`)
Téléchargez le paquet adapté dans **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** :

- **Debian / Ubuntu (`.deb`) :**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **Toute autre distribution Linux (`.tar.gz` — Arch, Fedora, openSUSE, etc.) :**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### Option 4 — Compiler depuis les sources

Installez Rust stable ainsi que les bibliothèques audio/GUI listées dans le [workflow de release](../../.github/workflows/release-linux.yml), puis compilez :

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

Sous Windows, compilez l'installateur autonome après `rusty-player.exe` :

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## Raccourcis clavier

| Touche | Action |
| --- | --- |
| `Space` / Clic vidéo | Lecture / Pause |
| `←` / `→` | Saut `-10s` / `+10s` |
| `↑` / `↓` | Volume / Boost `+10 %` / `-10 %` (jusqu'à `300 %`) |
| `M` | Muet / Son actif |
| `P` ou **Réduire la fenêtre** | Basculer en **Picture-in-Picture** (toujours au premier plan) |
| `F` / `F11` / Double-clic | Plein écran |
| `Esc` | Quitter le plein écran ou le mode PiP |

---

## Outil CLI

`rusty-media` accompagne l'application bureau pour les scripts et utilisateurs avancés :

```powershell
# Inspecter conteneur, résolution, codecs, débit et flux
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# Capturer une image à 12,5 secondes
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# Découper, convertir, extraire l'audio ou appliquer un boost 200 % hors ligne
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# Ouvrir dans Rusty Player GUI
rusty-media play movie.mkv
```

---

## Documentation

| Document | Contenu |
| --- | --- |
| [Aperçu de l'architecture](../ARCHITECTURE.md) | Détails internes Rust, soft clipping DSP, cycle PiP automatique et registre HKCU |
| [Historique des versions](../../CHANGELOG.md) | Historique (`v1.0.0`) |
| [Contribuer](../../CONTRIBUTING.md) | Configuration de développement, vérifications et guide de contribution |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | Rapports de bugs et suggestions |

---

## Licence

Double licence **[MIT License](../../LICENSE-MIT)** et **[Apache License, Version 2.0](../../LICENSE-APACHE)**.

## Évolution des étoiles

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
