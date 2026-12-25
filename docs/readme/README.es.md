<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Un reproductor multimedia rápido y ligero para Windows escrito en Rust puro —<br>
  con fondo degradado elegante, controles flotantes translúcidos sobre el video, amplificador de volumen hasta 300% y Picture-in-Picture automático al minimizar.</b><br>
  Sin Electron, sin .NET, sin WebView2 y sin permisos de administrador.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Descargar</a> · <a href="../ARCHITECTURE.md">Arquitectura</a> · <a href="#capturas">Capturas</a> · <a href="#instalación">Instalación</a> · <a href="../../CHANGELOG.md">Cambios</a>
</p>

<p align="center">
  <img src="../screenshots/video-playback.png" width="760" alt="Rusty Player">
</p>

## Características principales

- **Rápido y ligero en Rust:** Interfaz acelerada por GPU sobre un fondo degradado oscuro, con arranque instantáneo y consumo mínimo de memoria.
- **Controles flotantes sobre el video:** Barra translúcida que se oculta automáticamente al reproducir, con botones circulares de salto de **10 segundos** e iconos vectoriales nítidos.
- **Amplificador de audio hasta 300%:** Desliza el control de volumen más allá del 100% (hasta **300%**) con limitador suave (`tanh`) integrado para evitar distorsiones.
- **Picture-in-Picture (PiP) automático al minimizar:** Al minimizar la ventana durante la reproducción, aparece un mini reproductor flotante siempre visible. Pulsa **Back**, haz doble clic o presiona `P` / `Esc` para volver a la ventana normal.
- **Instalador nativo de Windows (`RustyPlayer-Setup.exe`):** Registra Rusty Player en **Aplicaciones predeterminadas** de Windows, el menú **Abrir con** y el Menú Inicio, con una pantalla dedicada tras la instalación para configurarlo como predeterminado.

## Capturas

<table>
  <tr>
    <td align="center" width="50%"><img src="../screenshots/home.png" alt="Pantalla principal"><br><sub>Pantalla principal con degradado y arrastrar/soltar</sub></td>
    <td align="center" width="50%"><img src="../screenshots/audio-player.png" alt="Visualizador de audio"><br><sub>Visualizador FFT de 32 bandas en tiempo real</sub></td>
  </tr>
</table>

## Arquitectura

<p align="center">
  <a href="../ARCHITECTURE.md"><img src="../architecture.svg" width="820" alt="Arquitectura de Rusty Player"></a>
</p>

Consulta los detalles técnicos en [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## Instalación

Descarga **`RustyPlayer-Setup.exe`** desde [Releases](https://github.com/zd10123334/rusty-player/releases/latest) y ejecútalo.

## Licencia

Doble licencia **[MIT](../../LICENSE-MIT)** y **[Apache-2.0](../../LICENSE-APACHE)**.
