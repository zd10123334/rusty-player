<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>使用纯 Rust 打造的轻量高速 Windows 媒体播放器 —<br>
  渐变磨砂背景、视频悬浮控制栏、最高 300% 音量增强滑块，以及最小化自动画中画 (PiP)。</b><br>
  零 Electron、零 .NET、零 WebView2，无需管理员权限即可一键安装。
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">下载</a> · <a href="../ARCHITECTURE.md">架构概览</a> · <a href="#界面截图">截图</a> · <a href="#安装方式">安装</a> · <a href="../../CHANGELOG.md">更新日志</a>
</p>

<p align="center">
  <img src="../screenshots/video-playback.png" width="760" alt="Rusty Player 播放界面">
</p>

## 核心特性

- **原生 Rust + GPU 硬件渲染：** 基于 `eframe` / `egui` 构建，启动迅捷、内存占用极低，呈现暗夜靛蓝至暖橙渐变背景。
- **视频悬浮毛玻璃控制栏：** 播放时自动隐藏，鼠标移动即时浮现；配备自绘矢量图标与 **10 秒快退 / 快进** 环形图标按钮。
- **0% – 300% 音量增强滑块：** 直接向右拖动音量条突破 100%（最高 **300%**），内置无感 `tanh` 软限幅防破音算法，放大音量不爆音。
- **最小化自动开启画中画 (PiP)：** 播放过程中点击窗口最小化，自动弹出右下角置顶无边框迷你窗；点击 **Back**、双击画面或按 `P` / `Esc` 即可无缝恢复主窗口。
- **一体化 Windows 安装器 (`RustyPlayer-Setup.exe`)：** 免管理员权限安装至当前用户目录，自动注册 **Windows 默认应用 (Default Apps)**、右键“打开方式”与开始菜单快捷方式，并在安装后提供“设为默认应用？”引导页。
- **实时音频频谱舞台：** 播放 `MP3`、`FLAC`、`WAV`、`Ogg`、`Opus` 时展示 32 段实时 FFT 频谱。

## 界面截图

<table>
  <tr>
    <td align="center" width="50%"><img src="../screenshots/home.png" alt="主界面"><br><sub>简洁渐变主界面与拖放支持</sub></td>
    <td align="center" width="50%"><img src="../screenshots/audio-player.png" alt="音频频谱"><br><sub>32 段实时 FFT 音频频谱</sub></td>
  </tr>
</table>

## 架构概览

<p align="center">
  <a href="../ARCHITECTURE.md"><img src="../architecture.svg" width="820" alt="Rusty Player 架构图"></a>
</p>

完整技术架构请查阅 [docs/ARCHITECTURE.md](../ARCHITECTURE.md)。

## 安装方式

1. 前往 [GitHub Releases](https://github.com/zd10123334/rusty-player/releases/latest) 下载 **`RustyPlayer-Setup.exe`**。
2. 双击运行并点击 **Install Rusty Player**。
3. 在安装完成后的 **“Make Rusty Player your default app?”** 页面选择设为默认播放器或跳过即可。

## 快捷键

| 按键 | 功能 |
| --- | --- |
| `Space` / 单击画面 | 播放 / 暂停 |
| `←` / `→` | 后退 / 快进 **10 秒** |
| `↑` / `↓` | 音量 / 音频增强 ±10%（最高 300%） |
| `M` | 静音 / 取消静音 |
| `P` 或 **最小化窗口** | 切换画中画 (PiP) |
| `F` / `F11` / 双击画面 | 切换全屏 |

## 开源协议

基于 **[MIT](../../LICENSE-MIT)** 和 **[Apache-2.0](../../LICENSE-APACHE)** 双协议开源。
