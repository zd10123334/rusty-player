<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>Быстрый и лёгкий медиаплеер для Windows на чистом Rust —<br>
  градиентный фон, полупрозрачная плавающая панель управления поверх видео, усиление громкости до 300% и автоматический режим «Картинка в картинке» (PiP) при сворачивании.</b><br>
  Без Electron, без .NET, без WebView2 и без прав администратора.
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <b>Русский</b>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">Скачать</a> · <a href="../ARCHITECTURE.md">Архитектура</a> · <a href="#скриншоты">Скриншоты</a> · <a href="#установка">Установка</a> · <a href="../../CHANGELOG.md">История версий</a>
</p>

<p align="center">
  <img src="../screenshots/video-playback.png" width="760" alt="Rusty Player">
</p>

## Основные возможности

- **Нативная скорость Rust + GPU:** Плавный интерфейс с градиентным фоном, мгновенным запуском и минимальным потреблением ОЗУ.
- **Плавающие элементы поверх видео:** Автоматически скрывающаяся панель с векторными иконками и круглыми кнопками перемотки на **10 секунд**.
- **Усилитель звука до 300%:** Просто сдвиньте ползунок громкости выше 100% (до **300%**) — встроенный мягкий лимитер (`tanh`) защищает от хрипа и искажений.
- **Авто-PiP при сворачивании:** Сверните окно во время воспроизведения, и плеер автоматически превратится в мини-окно поверх всех окон. Вернуться можно кнопкой **Back**, двойным кликом или клавишами `P` / `Esc`.
- **Установщик Windows (`RustyPlayer-Setup.exe`):** Регистрирует приложение в **Приложениях по умолчанию** Windows и меню «Открыть с помощью», с отдельным экраном выбора после установки.

## Скриншоты

<table>
  <tr>
    <td align="center" width="50%"><img src="../screenshots/home.png" alt="Главный экран"><br><sub>Главный экран с градиентным фоном</sub></td>
    <td align="center" width="50%"><img src="../screenshots/audio-player.png" alt="Аудиовизуализатор"><br><sub>32-полосный FFT-анализатор спектра</sub></td>
  </tr>
</table>

## Архитектура

<p align="center">
  <a href="../ARCHITECTURE.md"><img src="../architecture.svg" width="820" alt="Архитектура"></a>
</p>

Подробности см. в [docs/ARCHITECTURE.md](../ARCHITECTURE.md).

## Установка

Скачайте **`RustyPlayer-Setup.exe`** со страницы [Releases](https://github.com/zd10123334/rusty-player/releases/latest) и запустите установку.

## Лицензия

Двойная лицензия **[MIT](../../LICENSE-MIT)** и **[Apache-2.0](../../LICENSE-APACHE)**.
