<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Un lecteur multimédia Windows rapide et léger écrit en Rust pur —<br>
  avec fond dégradé élégant, contrôles flottants translucides sur la vidéo, booster audio jusqu'à 300 % et mode Picture-in-Picture automatique lors de la réduction.</b><br>
  Sans Electron, sans .NET, sans WebView2 et sans droits administrateur.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Télécharger</a> · <a href="../ARCHITECTURE.md">Architecture</a> · <a href="#captures-décran">Captures</a> · <a href="#installation">Installation</a> · <a href="../../CHANGELOG.md">Historique</a>
</p>

<p align="center">
  <img src="../screenshots/video-playback.png" width="760" alt="Rusty Player">
</p>

## Points forts

- **Rapide et natif en Rust :** Interface accélérée par GPU sur fond dégradé sombre, démarrage instantané et faible empreinte mémoire.
- **Contrôles flottants sur la vidéo :** Barre en verre dépoli à masquage automatique avec boutons circulaires de saut **10 secondes** et icônes vectorielles nettes.
- **Booster audio 0 % – 300 % :** Poussez simplement le curseur de volume au-delà de 100 % (jusqu'à **300 %**) avec limiteur doux intégré sans saturation.
- **Picture-in-Picture (PiP) automatique :** Réduire la fenêtre pendant la lecture ouvre automatiquement un mini-lecteur flottant toujours au premier plan. Cliquez sur **Back**, double-cliquez ou appuyez sur `P` / `Esc` pour restaurer.
- **Installateur Windows natif (`RustyPlayer-Setup.exe`) :** Enregistre Rusty Player dans **Applications par défaut** et **Ouvrir avec**, suivi d'un écran dédié pour le définir par défaut.

## Captures d'écran

<table>
  <tr>
    <td align="center" width="50%"><img src="../screenshots/home.png" alt="Écran d'accueil"><br><sub>Écran d'accueil avec fond dégradé</sub></td>
    <td align="center" width="50%"><img src="../screenshots/audio-player.png" alt="Lecteur audio"><br><sub>Spectre FFT temps réel à 32 bandes</sub></td>
  </tr>
</table>

## Architecture

<p align="center">
  <a href="../ARCHITECTURE.md"><img src="../architecture.svg" width="820" alt="Architecture"></a>
</p>

Plus de détails dans [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## Installation

Téléchargez **`RustyPlayer-Setup.exe`** depuis [Releases](https://github.com/zd10123334/rusty-player/releases/latest) et lancez-le.

## Licence

Double licence **[MIT](../../LICENSE-MIT)** et **[Apache-2.0](../../LICENSE-APACHE)**.
