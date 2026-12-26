<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>使用 Rust 构建的高速、轻量级跨平台媒体播放器。</b><br>
  支持视频悬浮控制栏、最高 300% 音量增强、最小化自动画中画（PiP）以及实时音频频谱可视化。
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">下载</a> · <a href="../ARCHITECTURE.md">架构概览</a> · <a href="#界面截图">截图</a> · <a href="#支持的格式">格式</a> · <a href="#安装方式">安装</a> · <a href="#命令行工具">CLI</a> · <a href="../../CHANGELOG.md">更新日志</a>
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
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player 播放界面与悬浮控制栏">
  <br>
  <sub>悬浮毛玻璃控制栏覆盖于视频之上 — 观看时自动隐藏，配备自绘清晰矢量图标。</sub>
</p>

---

## 功能特性

- 基于 `eframe` 与 `egui` 构建的 GPU 加速桌面界面
- 悬浮于视频之上的自动隐藏播放控制栏
- 10 秒快退/快进按钮与 `0.5x` 至 `2.0x` 倍速播放
- `0%` 至 `300%` 音量增强，内置软限幅（soft clipping）以降低失真
- 最小化窗口时自动切换为无边框置顶画中画（PiP）模式
- 面向音频播放的 32 段实时 FFT 频谱可视化
- 原生 Windows 安装程序与用户级 Linux 桌面集成
- `rusty-media` 命令行工具，支持媒体检查、截图、转换和启动播放

---

## 界面截图

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="Rusty Player 主界面">
      <br><sub>简洁渐变主界面，支持文件拖放与默认应用快捷按钮</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="视频播放界面">
      <br><sub>悬浮毛玻璃控制栏、10 秒跳转图标、0–300% 音量增强与 PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="音频实时频谱">
      <br><sub>32 段实时 FFT 音频频谱可视化</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="Windows 安装向导">
      <br><sub>独立 <code>RustyPlayer-Setup.exe</code> 安装器与安装后默认应用提示页</sub>
    </td>
  </tr>
</table>

---

## 架构概览

Rusty Player 将 GPU 渲染的 Rust 前端、同步播放与 DSP 引擎以及原生平台集成结合在一起：

| 层级 | 组件 | 职责 |
| --- | --- | --- |
| **桌面 GUI** | `rusty-player.exe` / `rusty-player` | GPU 渲染的 `egui` 界面、悬浮控制栏与自动 PiP |
| **Windows 安装器** | `RustyPlayer-Setup.exe` | 独立安装程序，注册文件关联并创建开始菜单与桌面快捷方式 |
| **命令行工具** | `rusty-media.exe` / `rusty-media` | 检查媒体信息、截取视频帧、转换或剪辑文件、离线音量增强以及在 GUI 中打开文件 |
| **引擎与 DSP** | `engine.rs`, `dsp.rs` | 播放时钟与倍速控制、有界视频缓冲、增益控制、软限幅与 FFT 频谱分析 |
| **解码与输出** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | 纯 Rust 音频与 GIF 解码、FFmpeg 视频解码、GPU 纹理上传及平台音频输出 |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="Rusty Player 端到端 Rust 架构图">
  </a>
</p>

完整技术详解请参阅 **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)**。

---

## 支持的格式

| 类别 | 格式 | 后端 |
| --- | --- | --- |
| **视频与动图** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | 纯 Rust GIF + 通用 FFmpeg RGBA 管道 |
| **音频** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | 纯 Rust `symphonia` / `lewton` / `rodio` + FFmpeg 回退 |

Windows 安装程序会自动将支持的媒体扩展名注册到 **默认应用 (Default Apps)** 和 **打开方式 (Open with…)**。在 Linux 上 FFmpeg 为可选项，用于解码内置解码器以外的视频格式。

---

## 安装方式

### 方式 1 — Windows 一键安装器（推荐）
1. 前往 **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** 下载 **`RustyPlayer-Setup.exe`**。
2. 运行并点击 **Install Rusty Player**（安装至 `%LOCALAPPDATA%\Programs\RustyPlayer`，无需管理员权限）。
3. 在随后的页面（**"Make Rusty Player your default app?"**）中选择 **Yes, Make Default App** 打开 Windows 默认应用设置，或点击 **Skip / Not Now** 立即开始播放。

### 方式 2 — 自安装独立版 `rusty-player.exe`
- 直接运行 `rusty-player.exe` 并点击主界面的 **Install to Windows**，或使用命令行参数：
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### 方式 3 — Linux (`x86_64`) 安装
从 **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)** 下载对应安装包：

- **Debian / Ubuntu (`.deb`)：**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **其他 Linux 发行版（`.tar.gz` — Arch、Fedora、openSUSE 等）：**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### 方式 4 — 从源码构建

安装 Rust 稳定版以及 [发布工作流](../../.github/workflows/release-linux.yml) 中列出的平台音频/GUI 开发库，然后执行构建：

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

在 Windows 上，生成 `rusty-player.exe` 后可继续构建独立安装程序：

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## 快捷键

| 按键 | 功能 |
| --- | --- |
| `Space` / 单击视频 | 播放 / 暂停 |
| `←` / `→` | 后退 / 快进 `10s` |
| `↑` / `↓` | 音量 / 音频增强 `+10%` / `-10%`（最高 `300%`） |
| `M` | 静音 / 取消静音 |
| `P` 或 **最小化窗口** | 切换 **画中画 (PiP)**（始终置顶） |
| `F` / `F11` / 双击画面 | 切换全屏 |
| `Esc` | 退出全屏或 PiP |

---

## 命令行工具

随桌面端一同提供 `rusty-media` 命令行工具，便于高阶用户与脚本自动化：

```powershell
# 检查容器格式、分辨率、编解码器、码率与音视频流
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# 截取第 12.5 秒的视频帧
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# 剪辑、转码、提取音频或离线写入 200% 音量增强
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# 在 Rusty Player 桌面端打开文件
rusty-media play movie.mkv
```

---

## 文档导航

| 文档 | 内容 |
| --- | --- |
| [架构概览](../ARCHITECTURE.md) | 分层 Rust 内部实现、DSP 软限幅数学原理、自动 PiP 生命周期与 HKCU 注册 |
| [更新日志](../../CHANGELOG.md) | 发布历史 (`v1.0.0`) |
| [贡献指南](../../CONTRIBUTING.md) | 开发环境配置、检查项与提交说明 |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | 问题反馈与功能建议 |

---

## 开源协议

采用 **[MIT License](../../LICENSE-MIT)** 与 **[Apache License, Version 2.0](../../LICENSE-APACHE)** 双协议开源。

## Star 趋势

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
