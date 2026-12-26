<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Un reproductor multimedia multiplataforma rápido y ligero construido en Rust.</b><br>
  Reproduce video y audio con controles flotantes, amplificación de volumen hasta el 300%,
  Picture-in-Picture automático y visualizador de audio en tiempo real.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Descargar</a> · <a href="../ARCHITECTURE.md">Arquitectura</a> · <a href="#capturas">Capturas</a> · <a href="#formatos-compatibles">Formatos</a> · <a href="#instalación">Instalación</a> · <a href="#herramienta-cli">CLI</a> · <a href="../../CHANGELOG.md">Cambios</a>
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
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player reproduciendo video con controles flotantes">
  <br>
  <sub>Barra flotante translúcida sobre el video — se oculta automáticamente al reproducir, con iconos vectoriales nítidos.</sub>
</p>

---

## Características

- Interfaz de escritorio acelerada por GPU construida con `eframe` y `egui`
- Controles flotantes que se ocultan automáticamente sobre el video
- Botones de salto de 10 segundos y velocidades de reproducción de `0.5x` a `2.0x`
- Amplificación de volumen de `0%` a `300%` con recorte suave (*soft clipping*) para reducir la distorsión
- Modo Picture-in-Picture (PiP) automático sin bordes y siempre visible al minimizar
- Visualizador FFT de 32 bandas en tiempo real para audio
- Instalador nativo para Windows e integración de escritorio a nivel de usuario en Linux
- CLI `rusty-media` para inspección, captura de fotogramas, conversión y reproducción

---

## Capturas

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="Pantalla principal">
      <br><sub>Pantalla principal con degradado, arrastrar/soltar y botón de App predeterminada</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="Reproducción de video">
      <br><sub>Barra flotante con iconos de 10s, amplificador 0–300% y PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="Visualizador de audio">
      <br><sub>Visualizador FFT de 32 bandas en tiempo real para pistas de audio</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="Asistente de instalación en Windows">
      <br><sub><code>RustyPlayer-Setup.exe</code> independiente con pantalla de App predeterminada</sub>
    </td>
  </tr>
</table>

---

## Resumen de arquitectura

Rusty Player combina una interfaz Rust renderizada en GPU, un motor sincronizado de reproducción/DSP e integración nativa con el sistema operativo:

| Capa | Componente | Función |
| --- | --- | --- |
| **Interfaz GUI** | `rusty-player.exe` / `rusty-player` | Interfaz `egui` acelerada por GPU, controles flotantes y PiP automático |
| **Instalador Windows** | `RustyPlayer-Setup.exe` | Instalador autónomo que registra asociaciones de archivos y crea accesos directos en Inicio y Escritorio |
| **Herramienta CLI** | `rusty-media.exe` / `rusty-media` | Inspeccionar medios, capturar fotogramas, convertir o recortar archivos, aplicar boost offline y abrir archivos en la GUI |
| **Motor y DSP** | `engine.rs`, `dsp.rs` | Sincronización y velocidad, búfer de video acotado, control de ganancia, soft clipping y análisis FFT |
| **Decodificadores y salida** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | Decodificación de audio y GIF en Rust puro, video vía FFmpeg, carga de texturas GPU y salida de audio del sistema |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="Arquitectura de Rusty Player">
  </a>
</p>

Consulta el análisis detallado en **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)**.

---

## Formatos compatibles

| Categoría | Formatos | Motor |
| --- | --- | --- |
| **Video y animación** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | GIF en Rust puro + tubería RGBA universal de FFmpeg |
| **Audio** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | `symphonia` / `lewton` / `rodio` en Rust puro + respaldo FFmpeg |

El instalador de Windows registra las extensiones compatibles en **Aplicaciones predeterminadas** y **Abrir con…**. FFmpeg es opcional en Linux y necesario para formatos de video no cubiertos por los decodificadores integrados.

---

## Instalación

### Opción 1 — Instalador de Windows en un clic (Recomendado)
1. Descarga **`RustyPlayer-Setup.exe`** desde **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**.
2. Ejecútalo y haz clic en **Install Rusty Player** (se instala en `%LOCALAPPDATA%\Programs\RustyPlayer` sin pedir permisos de administrador).
3. En la pantalla siguiente (**"Make Rusty Player your default app?"**), elige **Yes, Make Default App** o **Skip / Not Now** para comenzar de inmediato.

### Opción 2 — `rusty-player.exe` autoinstalable
- Ejecuta `rusty-player.exe` y pulsa **Install to Windows** en la pantalla inicial, o usa:
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### Opción 3 — Instalar en Linux (`x86_64`)
Descarga cualquiera de los paquetes en **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**:

- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **Cualquier distribución Linux (`.tar.gz` — Arch, Fedora, openSUSE, etc.):**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### Opción 4 — Compilar desde el código fuente

Instala Rust estable y las librerías de audio/GUI enumeradas en el [flujo de lanzamiento](../../.github/workflows/release-linux.yml), luego compila:

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

En Windows, compila el instalador independiente después de generar `rusty-player.exe`:

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## Atajos de teclado

| Tecla | Acción |
| --- | --- |
| `Space` / Clic en video | Reproducir / Pausar |
| `←` / `→` | Saltar `-10s` / `+10s` |
| `↑` / `↓` | Volumen / Boost `+10%` / `-10%` (hasta `300%`) |
| `M` | Silenciar / Activar sonido |
| `P` o **Minimizar ventana** | Alternar **Picture-in-Picture** (siempre encima) |
| `F` / `F11` / Doble clic | Pantalla completa |
| `Esc` | Salir de pantalla completa o PiP |

---

## Herramienta CLI

`rusty-media` acompaña a la app de escritorio para automatización y usuarios avanzados:

```powershell
# Inspeccionar contenedor, resolución, códecs, tasa de bits y pistas
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# Capturar un fotograma en el segundo 12.5
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# Recortar, convertir, extraer audio o aplicar boost de 200% offline
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# Abrir archivo(s) en Rusty Player
rusty-media play movie.mkv
```

---

## Documentación

| Documento | Contenido |
| --- | --- |
| [Resumen de arquitectura](../ARCHITECTURE.md) | Detalles internos en Rust, soft clipping DSP, ciclo PiP automático y registro HKCU |
| [Historial de cambios](../../CHANGELOG.md) | Historial de versiones (`v1.0.0`) |
| [Contribuir](../../CONTRIBUTING.md) | Entorno de desarrollo, comprobaciones y guía de contribución |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | Reporte de errores y solicitudes de funciones |

---

## Licencia

Doble licencia bajo **[MIT License](../../LICENSE-MIT)** y **[Apache License, Version 2.0](../../LICENSE-APACHE)**.

## Historial de estrellas

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
