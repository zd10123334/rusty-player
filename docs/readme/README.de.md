<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Ein schneller, schlanker Windows-Mediaplayer in reinem Rust —<br>
  mit modernem Verlaufshintergrund, schwebenden Bedienelementen über dem Video, 300-%-Audio-Booster und automatischem Bild-in-Bild (PiP) beim Minimieren.</b><br>
  Kein Electron, kein .NET, kein WebView2 und keine Administratorrechte erforderlich.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Deutsch</b> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Download</a> · <a href="../ARCHITECTURE.md">Architektur</a> · <a href="#screenshots">Screenshots</a> · <a href="#installation">Installation</a> · <a href="../../CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img src="../screenshots/video-playback.png" width="760" alt="Rusty Player">
</p>

## Highlights

- **Schnell & nativ in Rust:** GPU-beschleunigte Oberfläche mit dunklem Verlaufshintergrund, sofortigem Start und minimalem Speicherverbrauch.
- **Schwebende Glas-Steuerung:** Automatisch ausblendende Leiste direkt über dem Video mit **10-Sekunden-Sprung-Icons** und scharfen Vektorsymbolen.
- **0 % – 300 % Lautstärke-Booster:** Ziehe den Lautstärkeregler einfach über 100 % hinaus (bis **300 %**) — ein integrierter Soft-Limiter verhindert Übersteuerung.
- **Auto-PiP beim Minimieren:** Beim Minimieren wechselt Rusty Player automatisch in einen rahmenlosen Always-on-Top-Miniplayer. Über **Back**, Doppelklick oder `P` / `Esc` kehrst du sofort zurück.
- **Nativer Windows-Installer (`RustyPlayer-Setup.exe`):** Registriert Rusty Player in **Standard-Apps** und **Öffnen mit** inkl. eigener Abfrage nach der Installation.

## Screenshots

<table>
  <tr>
    <td align="center" width="50%"><img src="../screenshots/home.png" alt="Startbildschirm"><br><sub>Startbildschirm mit Farbverlauf</sub></td>
    <td align="center" width="50%"><img src="../screenshots/audio-player.png" alt="Audio-Visualizer"><br><sub>Echtzeit-32-Band-FFT-Spektrum</sub></td>
  </tr>
</table>

## Architektur

<p align="center">
  <a href="../ARCHITECTURE.md"><img src="../architecture.svg" width="820" alt="Architektur"></a>
</p>

Details in [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## Installation

Lade **`RustyPlayer-Setup.exe`** unter [Releases](https://github.com/zd10123334/rusty-player/releases/latest) herunter und führe die Datei aus.

## Lizenz

Dual-lizenziert unter **[MIT](../../LICENSE-MIT)** und **[Apache-2.0](../../LICENSE-APACHE)**.
