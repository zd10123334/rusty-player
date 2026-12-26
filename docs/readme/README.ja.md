<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Rust で構築された高速・軽量なクロスプラットフォーム・メディアプレーヤー。</b><br>
  フローティングコントロール、最大 300% の音量ブースト、自動ピクチャー・イン・ピクチャー（PiP）、
  リアルタイム・オーディオビジュアライザーを搭載。
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">ダウンロード</a> · <a href="../ARCHITECTURE.md">アーキテクチャ</a> · <a href="#スクリーンショット">スクリーンショット</a> · <a href="#対応フォーマット">フォーマット</a> · <a href="#インストール">インストール</a> · <a href="#cli-ツールキット">CLI</a> · <a href="../../CHANGELOG.md">変更履歴</a>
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
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="動画再生中のフローティングコントロールバー">
  <br>
  <sub>動画上に浮かぶガラス調コントロールバー — 視聴中は自動で非表示になり、鮮明なベクターアイコンを表示。</sub>
</p>

---

## 主な機能

- `eframe` と `egui` による GPU アクセラレーション対応デスクトップ UI
- 動画上に重なって自動非表示になるフローティング再生コントロール
- 10 秒スキップボタンと `0.5x` 〜 `2.0x` の再生速度切替
- `0%` 〜 `300%` の音量ブースト（歪みを抑えるソフトクリッピング内蔵）
- 最小化時に自動で切り替わる枠なし・最前面表示の PiP モード
- オーディオ再生用のリアルタイム 32 バンド FFT ビジュアライザー
- ネイティブ Windows インストーラーとユーザー単位の Linux デスクトップ統合
- 解析・フレームキャプチャ・変換・再生を行う `rusty-media` CLI

---

## スクリーンショット

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="ホーム画面">
      <br><sub>ドラッグ＆ドロップと既定のアプリ設定ボタンを備えたグラデーション画面</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="動画再生画面">
      <br><sub>10秒スキップ・0〜300%音量ブースト・PiPボタン付きフローティングドック</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="オーディオビジュアライザー">
      <br><sub>リアルタイム 32 バンド FFT スペクトラム表示</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="Windows セットアップウィザード">
      <br><sub>既定アプリ確認画面付き <code>RustyPlayer-Setup.exe</code></sub>
    </td>
  </tr>
</table>

---

## アーキテクチャ概要

Rusty Player は GPU 描画の Rust フロントエンド、同期再生・DSP エンジン、各 OS 向けネイティブ統合を組み合わせています：

| レイヤー | コンポーネント | 役割 |
| --- | --- | --- |
| **デスクトップ GUI** | `rusty-player.exe` / `rusty-player` | GPU 描画 `egui` UI、フローティングコントロール、自動 PiP |
| **Windows セットアップ** | `RustyPlayer-Setup.exe` | ファイル関連付け登録、スタートメニュー・デスクトップショートカット作成 |
| **CLI ツールキット** | `rusty-media.exe` / `rusty-media` | メディア解析、フレーム保存、変換・トリミング、オフライン音量増幅、GUI 起動 |
| **エンジン & DSP** | `engine.rs`, `dsp.rs` | 再生同期・速度制御、有界フレームバッファ、ゲイン制御、ソフトクリッピング、FFT 解析 |
| **デコーダー & 出力** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | 純 Rust 音声/GIF デコード、FFmpeg 動画デコード、GPU テクスチャ転送、OS 音声出力 |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="Rusty Player アーキテクチャ図">
  </a>
</p>

詳細な解説は **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)** をご覧ください。

---

## 対応フォーマット

| カテゴリ | フォーマット | バックエンド |
| --- | --- | --- |
| **動画・アニメーション** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | 純 Rust GIF + 汎用 FFmpeg RGBA パイプ |
| **音声** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | 純 Rust `symphonia` / `lewton` / `rodio` + FFmpeg フォールバック |

Windows インストーラーは対応拡張子を **既定のアプリ** と **プログラムから開く…** に自動登録します。Linux では FFmpeg は任意ですが、内蔵デコーダー非対応の動画形式の再生に必要です。

---

## インストール

### 方法 1 — ワンクリック Windows セットアップ（推奨）
1. **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** から **`RustyPlayer-Setup.exe`** をダウンロードします。
2. 実行して **Install Rusty Player** をクリックします（管理者権限不要で `%LOCALAPPDATA%\Programs\RustyPlayer` へインストール）。
3. 次の画面（**"Make Rusty Player your default app?"**）で **Yes, Make Default App** または **Skip / Not Now** を選択します。

### 方法 2 — 自己インストール対応 `rusty-player.exe`
- `rusty-player.exe` を直接起動してホーム画面の **Install to Windows** をクリックするか、CLI フラグを実行します：
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### 方法 3 — Linux (`x86_64`) へのインストール
**[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** からパッケージをダウンロードします：

- **Debian / Ubuntu (`.deb`)：**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **その他すべての Linux ディストリビューション (`.tar.gz`)：**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### 方法 4 — ソースからビルド

Rust stable と [リリースワークフロー](../../.github/workflows/release-linux.yml) に記載のプラットフォーム依存ライブラリを導入後、ビルドします：

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

Windows では `rusty-player.exe` のビルド後にセットアップ実行ファイルを生成できます：

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## キーボードショートカット

| キー | 操作 |
| --- | --- |
| `Space` / 動画をクリック | 再生 / 一時停止 |
| `←` / `→` | `-10秒` / `+10秒` スキップ |
| `↑` / `↓` | 音量 / オーディオ増幅 `+10%` / `-10%`（最大 `300%`） |
| `M` | ミュート切替 |
| `P` または **ウィンドウ最小化** | **ピクチャー・イン・ピクチャー (PiP)** 切替 |
| `F` / `F11` / ダブルクリック | フルスクリーン切替 |
| `Esc` | フルスクリーン / PiP を終了 |

---

## CLI ツールキット

デスクトップアプリとともに同梱される `rusty-media` で、ターミナル操作やスクリプト連携が可能です：

```powershell
# コンテナ・解像度・コーデック・ビットレート・ストリームを解析
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# 12.5 秒地点のフレームをスクリーンショット保存
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# トリミング・変換・音声抽出・200% オフライン音量増幅
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# Rusty Player GUI でファイルを開く
rusty-media play movie.mkv
```

---

## ドキュメント

| ドキュメント | 内容 |
| --- | --- |
| [アーキテクチャ概要](../ARCHITECTURE.md) | Rust 内部設計、DSP ソフトクリッピング数式、自動 PiP 制御、HKCU 登録 |
| [変更履歴](../../CHANGELOG.md) | リリース履歴 (`v1.0.0`) |
| [コントリビュート](../../CONTRIBUTING.md) | 開発環境セットアップ、テスト確認手順、コントリビューションガイド |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | バグ報告・機能リクエスト |

---

## ライセンス

**[MIT License](../../LICENSE-MIT)** および **[Apache License, Version 2.0](../../LICENSE-APACHE)** デュアルライセンス。

## Star 推移

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
