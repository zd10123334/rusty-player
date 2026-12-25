<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Rust で構築された高速・軽量な Windows メディアプレーヤー —<br>
  グラデーション背景、動画上に浮かぶフローティング操作バー、最大 300% の音量ブースター、最小化時の自動ピクチャー・イン・ピクチャー (PiP) を搭載。</b><br>
  Electron・.NET・WebView2 不使用。管理者権限なしでインストール可能。
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">ダウンロード</a> · <a href="../ARCHITECTURE.md">アーキテクチャ</a> · <a href="#スクリーンショット">スクリーンショット</a> · <a href="#インストール">インストール</a> · <a href="../../CHANGELOG.md">変更履歴</a>
</p>

<p align="center">
  <img src="../screenshots/video-playback.png" width="760" alt="Rusty Player">
</p>

## 主な特徴

- **超軽量・GPU 高速描画：** `eframe` / `egui` によるネイティブ描画と美しいグラデーション背景で、起動が速くメモリ消費も最小限。
- **動画上のフローティングコントロール：** 視聴中は自動でフェードアウトし、マウス移動で表示。**10 秒巻き戻し / 早送り** の円形アイコンや独自ベクターアイコンを採用。
- **最大 300% 音量ブースタースライダー：** 音量スライダーを 100% 以上（最大 **300%**）へ上げるだけで小さな音声を増幅。内蔵ソフトクリッピングリミッターにより音割れを防止します。
- **最小化で自動 PiP 起動：** 再生中にウィンドウを最小化すると、右下に枠なしの最前面ミニプレーヤーが自動で出現。**Back** ボタン・ダブルクリック・`P` / `Esc` で通常ウィンドウに戻ります。
- **Windows 専用インストーラー (`RustyPlayer-Setup.exe`)：** ユーザー領域へ安全にインストールし、Windows の **既定のアプリ** や「プログラムから開く」へ自動登録します。

## スクリーンショット

<table>
  <tr>
    <td align="center" width="50%"><img src="../screenshots/home.png" alt="ホーム画面"><br><sub>グラデーションホーム画面</sub></td>
    <td align="center" width="50%"><img src="../screenshots/audio-player.png" alt="オーディオ再生"><br><sub>リアルタイム 32 バンド FFT スペクトラム</sub></td>
  </tr>
</table>

## アーキテクチャ概要

<p align="center">
  <a href="../ARCHITECTURE.md"><img src="../architecture.svg" width="820" alt="アーキテクチャ図"></a>
</p>

詳細は [docs/ARCHITECTURE.md](../ARCHITECTURE.md) をご覧ください。

## インストール

1. [Releases](https://github.com/zd10123334/rusty-player/releases/latest) から **`RustyPlayer-Setup.exe`** をダウンロード。
2. 実行して **Install Rusty Player** をクリック。
3. 完了後の画面で既定のアプリに設定するかスキップを選択します。

## ライセンス

**[MIT](../../LICENSE-MIT)** および **[Apache-2.0](../../LICENSE-APACHE)** デュアルライセンス。
