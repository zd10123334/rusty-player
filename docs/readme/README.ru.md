<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Быстрый и лёгкий кроссплатформенный медиаплеер, написанный на Rust.</b><br>
  Воспроизведение видео и аудио с плавающей панелью управления, усилением громкости до 300%,
  автоматическим режимом «Картинка в картинке» и визуализатором звука в реальном времени.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <b>Русский</b>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Скачать</a> · <a href="../ARCHITECTURE.md">Архитектура</a> · <a href="#скриншоты">Скриншоты</a> · <a href="#поддерживаемые-форматы">Форматы</a> · <a href="#установка">Установка</a> · <a href="#cli-инструмент">CLI</a> · <a href="../../CHANGELOG.md">История версий</a>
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
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player с плавающей панелью управления">
  <br>
  <sub>Полупрозрачная плавающая панель поверх видео — автоматически скрывается при просмотре, с чёткими векторными иконками.</sub>
</p>

---

## Возможности

- Графический интерфейс с GPU-ускорением на базе `eframe` и `egui`
- Плавающие элементы управления поверх видео с автоскрытием
- Кнопки перемотки на 10 секунд и скорость воспроизведения от `0.5x` до `2.0x`
- Усиление громкости от `0%` до `300%` с мягким ограничением (*soft clipping*) для снижения искажений
- Автоматический безрамочный режим PiP поверх всех окон при сворачивании
- 32-полосный FFT-визуализатор аудио в реальном времени
- Нативный установщик Windows и пользовательская интеграция рабочего стола Linux
- Консольная утилита `rusty-media` для инспекции, захвата кадров, конвертации и воспроизведения

---

## Скриншоты

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="Главный экран">
      <br><sub>Градиентный главный экран с перетаскиванием и кнопкой «Приложение по умолчанию»</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="Воспроизведение видео">
      <br><sub>Плавающая панель с кнопками 10с, усилением звука 0–300% и PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="Аудиовизуализатор">
      <br><sub>32-полосный FFT-анализатор спектра в реальном времени</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="Установщик Windows">
      <br><sub>Автономный <code>RustyPlayer-Setup.exe</code> с экраном выбора приложения по умолчанию</sub>
    </td>
  </tr>
</table>

---

## Обзор архитектуры

Rusty Player объединяет GPU-интерфейс на Rust, синхронизированный движок воспроизведения и DSP, а также нативную интеграцию с ОС:

| Слой | Компонент | Назначение |
| --- | --- | --- |
| **Desktop GUI** | `rusty-player.exe` / `rusty-player` | Интерфейс `egui` на GPU, плавающие элементы управления и авто-PiP |
| **Установщик Windows** | `RustyPlayer-Setup.exe` | Автономный установщик, регистрирующий ассоциации файлов и создающий ярлыки в меню «Пуск» и на рабочем столе |
| **CLI-инструмент** | `rusty-media.exe` / `rusty-media` | Анализ медиа, захват кадров, конвертация/обрезка, офлайн-усиление звука и запуск GUI |
| **Движок и DSP** | `engine.rs`, `dsp.rs` | Синхронизация и скорость, ограниченная буферизация видео, усиление, soft clipping и FFT-анализ |
| **Декодеры и вывод** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | Декодирование аудио и GIF на чистом Rust, декодирование видео через FFmpeg, загрузка текстур в GPU и вывод звука |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="Архитектура Rusty Player">
  </a>
</p>

Подробный разбор см. в **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)**.

---

## Поддерживаемые форматы

| Категория | Форматы | Бэкенд |
| --- | --- | --- |
| **Видео и анимация** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | GIF на чистом Rust + универсальный RGBA-конвейер FFmpeg |
| **Аудио** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | Чистый Rust `symphonia` / `lewton` / `rodio` + резерв FFmpeg |

Установщик Windows автоматически регистрирует поддерживаемые расширения в **Приложениях по умолчанию** и меню **Открыть с помощью…**. На Linux FFmpeg является необязательным и требуется для видеоформатов, не обрабатываемых встроенными декодерами.

---

## Установка

### Вариант 1 — Установщик Windows в один клик (Рекомендуется)
1. Скачайте **`RustyPlayer-Setup.exe`** со страницы **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**.
2. Запустите файл и нажмите **Install Rusty Player** (установка в `%LOCALAPPDATA%\Programs\RustyPlayer` без прав администратора).
3. На следующем экране (**"Make Rusty Player your default app?"**) выберите **Yes, Make Default App** или **Skip / Not Now**.

### Вариант 2 — Самоустанавливающийся `rusty-player.exe`
- Запустите `rusty-player.exe` и нажмите **Install to Windows** на главном экране или выполните:
  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

### Вариант 3 — Установка на Linux (`x86_64`)
Скачайте подходящий пакет из **[Releases](https://github.com/zd10123334/rusty-player/releases/latest)**:

- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```
- **Любой другой дистрибутив Linux (`.tar.gz` — Arch, Fedora, openSUSE и др.):**
  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

### Вариант 4 — Сборка из исходного кода

Установите стабильный Rust и системные библиотеки аудио/GUI из [файла релизного workflow](../../.github/workflows/release-linux.yml), затем соберите проект:

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

В Windows после сборки `rusty-player.exe` можно собрать автономный установщик:

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

---

## Горячие клавиши

| Клавиша | Действие |
| --- | --- |
| `Space` / Клик по видео | Воспроизведение / Пауза |
| `←` / `→` | Перемотка `-10с` / `+10с` |
| `↑` / `↓` | Громкость / Усиление `+10%` / `-10%` (до `300%`) |
| `M` | Выключить / Включить звук |
| `P` или **Свернуть окно** | Переключить **Picture-in-Picture** (поверх всех окон) |
| `F` / `F11` / Двойной клик | Полноэкранный режим |
| `Esc` | Выйти из полноэкранного режима или PiP |

---

## CLI-инструмент

Вместе с десктопным плеером поставляется `rusty-media` для терминала и скриптов:

```powershell
# Проверка контейнера, разрешения, кодеков, битрейта и дорожек
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# Сохранение кадра на 12.5 секунде
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# Обрезка, конвертация, извлечение аудио или офлайн-усиление на 200%
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# Открыть файл(ы) в Rusty Player GUI
rusty-media play movie.mkv
```

---

## Документация

| Документ | Содержание |
| --- | --- |
| [Обзор архитектуры](../ARCHITECTURE.md) | Внутреннее устройство на Rust, DSP soft clipping, жизненный цикл авто-PiP и регистрация HKCU |
| [История изменений](../../CHANGELOG.md) | История версий (`v1.0.0`) |
| [Участие в разработке](../../CONTRIBUTING.md) | Настройка среды разработки, проверки и правила участия |
| [Issues](https://github.com/zd10123334/rusty-player/issues) | Сообщения об ошибках и предложения функций |

---

## Лицензия

Двойная лицензия **[MIT License](../../LICENSE-MIT)** и **[Apache License, Version 2.0](../../LICENSE-APACHE)**.

## История звёзд

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>
