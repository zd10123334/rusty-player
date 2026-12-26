<div dir="rtl">

<p align="center">
  <img src="../../assets/icon.png" width="128" alt="Rusty Player">
</p>

<h1 align="center">Rusty Player</h1>

<p align="center">
  <b>مشغّل وسائط سريع وخفيف متعدد المنصّات مبني بلغة Rust.</b><br>
  شغّل الفيديو والصوت مع أزرار تحكم عائمة، وتضخيم صوت حتى 300%،
  ووضع صورة داخل صورة تلقائي، ومحلل طيف صوتي فوري.
</p>

<p align="center" dir="ltr">
  <a href="../../README.md">English</a> · <b>العربية</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest">التحميل</a> · <a href="../ARCHITECTURE.md">البنية المعمارية</a> · <a href="#لقطات-الشاشة">لقطات الشاشة</a> · <a href="#الصيغ-المدعومة">الصيغ</a> · <a href="#التثبيت">التثبيت</a> · <a href="#أدوات-سطر-الأوامر">CLI</a> · <a href="../../CHANGELOG.md">سجل التغييرات</a>
</p>

<p align="center" dir="ltr">
  <img alt="Platform: Windows & Linux" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux-0078d4?style=flat&labelColor=18181b&logo=linux&logoColor=white">
  <img alt="Language: Rust" src="https://img.shields.io/badge/built%20with-Rust%202021-ee6430?style=flat&labelColor=18181b&logo=rust&logoColor=white">
  <img alt="Audio Booster: up to 300%" src="https://img.shields.io/badge/audio%20boost-up%20to%20300%25-f97316?style=flat&labelColor=18181b">
  <img alt="Auto PiP on Minimize" src="https://img.shields.io/badge/PiP-Auto%20on%20Minimize-6366f1?style=flat&labelColor=18181b">
  <a href="https://github.com/zd10123334/rusty-player/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/zd10123334/rusty-player?style=flat&labelColor=18181b&color=10b981"></a>
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-0d9488?style=flat&labelColor=18181b">
</p>

<p align="center">
  <img src="../screenshots/video-playback-v1.1.png" width="780" alt="Rusty Player أثناء تشغيل الفيديو مع شريط التحكم العائم">
  <br>
  <sub>شريط تحكم زجاجي عائم فوق الفيديو المباشر — يختفي تلقائياً أثناء المشاهدة مع أيقونات متجهة حادة.</sub>
</p>

---

## المميزات

- واجهة سطح مكتب معجّلة بالرسوميات مبنية بـ `eframe` و `egui`
- أزرار تحكم عائمة فوق الفيديو تختفي تلقائياً
- أزرار تقديم وترجيع بمقدار 10 ثوانٍ وسرعة تشغيل من `0.5x` إلى `2.0x`
- تضخيم صوت من `0%` إلى `300%` مع قصّ ناعم (`soft clipping`) لتقليل التشويش
- وضع صورة داخل صورة (PiP) تلقائي بدون حدود ودائماً في المقدمة عند تصغير النافذة
- محلل طيف صوتي فوري (FFT) من 32 نطاقاً للملفات الصوتية
- مثبّت ويندوز أصلي وتكامل سطح مكتب لمستخدمي لينكس
- أداة سطر أوامر `rusty-media` للفحص والتقاط الإطارات والتحويل والتشغيل

---

## لقطات الشاشة

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/home-v1.1.png" alt="الشاشة الرئيسية">
      <br><sub>شاشة رئيسية متدرّجة نظيفة مع السحب والإفلات وزر التطبيق الافتراضي</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/video-playback-v1.1.png" alt="تشغيل الفيديو">
      <br><sub>شريط عائم بأيقونات 10 ثوانٍ ومضخّم صوت 0–300% ووضع PiP</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../screenshots/audio-player-v1.1.png" alt="محلل الطيف الصوتي">
      <br><sub>محلل طيف صوتي فوري (FFT) من 32 نطاقاً للمقاطع الصوتية</sub>
    </td>
    <td align="center" width="50%">
      <img src="../screenshots/setup-wizard-v1.1.png" width="380" alt="مثبّت ويندوز">
      <br><sub>مثبّت مستقل <code>RustyPlayer-Setup.exe</code> مع شاشة التعيين كتطبيق افتراضي بعد التثبيت</sub>
    </td>
  </tr>
</table>

---

## البنية المعمارية

يجمع Rusty Player بين واجهة Rust معجّلة بالرسوميات، ومحرك تشغيل ومعالجة صوتية متزامن، وتكامل أصلي مع النظام:

| الطبقة | المكوّن | الدور |
| --- | --- | --- |
| **واجهة سطح المكتب** | `rusty-player.exe` / `rusty-player` | واجهة `egui` معجّلة بالرسوميات، أزرار عائمة، ووضع PiP تلقائي |
| **مثبّت ويندوز** | `RustyPlayer-Setup.exe` | مثبّت مستقل يسجّل امتدادات الملفات وينشئ اختصارات قائمة ابدأ وسطح المكتب |
| **أدوات سطر الأوامر** | `rusty-media.exe` / `rusty-media` | فحص الوسائط، التقاط إطارات، تحويل أو قص الملفات، تضخيم الصوت دون اتصال، وفتح الملفات في الواجهة |
| **المحرك ومعالجة الصوت** | `engine.rs`, `dsp.rs` | توقيت وسرعة التشغيل، تخزين مؤقت محدود للفيديو، التحكم بالصوت، القص الناعم، وتحليل FFT |
| **فك الترميز والإخراج** | `symphonia`, `rodio`, `lewton`, `gif`, FFmpeg | فك ترميز صوتي و GIF بلغة Rust خالصة، فك ترميز الفيديو عبر FFmpeg، رفع الأنسجة إلى GPU، وإخراج الصوت للنظام |

<p align="center">
  <a href="../ARCHITECTURE.md">
    <img src="../architecture.svg" width="820" alt="مخطط البنية المعمارية لـ Rusty Player">
  </a>
</p>

اطّلع على التفاصيل الكاملة في **[docs/ARCHITECTURE.md](../ARCHITECTURE.md)**.

---

## الصيغ المدعومة

| الفئة | الصيغ | المحرك الخلفي |
| --- | --- | --- |
| **الفيديو والصور المتحركة** | `MP4` · `MKV` · `WebM` · `AVI` · `MOV` · `WMV` · `FLV` · `TS` · `M4V` · `MPG` · `MPEG` · `GIF` | GIF بلغة Rust خالصة + قناة FFmpeg RGBA الشاملة |
| **الصوت** | `MP3` · `FLAC` · `WAV` · `Ogg Vorbis` · `Opus` · `AAC` · `M4A` · `AIFF` | `symphonia` / `lewton` / `rodio` بلغة Rust خالصة + FFmpeg احتياطياً |

يسجّل مثبّت ويندوز الامتدادات المدعومة في **التطبيقات الافتراضية (Default Apps)** وقائمة **فتح باستخدام (Open with…)**. يعد FFmpeg اختيارياً على لينكس ولازماً لصيغ الفيديو التي لا تعالجها مفككات الترميز المدمجة.

---

## التثبيت

### الخيار 1 — مثبّت ويندوز بنقرة واحدة (موصى به)
1. حمّل **`RustyPlayer-Setup.exe`** من **[الإصدارات](https://github.com/zd10123334/rusty-player/releases/latest)**.
2. شغّل الملف واضغط **Install Rusty Player** (يُثبَّت في `%LOCALAPPDATA%\Programs\RustyPlayer` بدون الحاجة لصلاحيات المسؤول).
3. في الشاشة التالية (**"Make Rusty Player your default app?"**)، اختر **Yes, Make Default App** لفتح إعدادات التطبيقات الافتراضية في ويندوز أو **Skip / Not Now** لبدء المشاهدة فوراً.

### الخيار 2 — الملف التنفيذي المستقل `rusty-player.exe`
- شغّل `rusty-player.exe` مباشرة واضغط **Install to Windows** في الشاشة الرئيسية، أو استخدم أوامر الطرفية:
  <div dir="ltr">

  ```powershell
  rusty-player.exe --install
  rusty-player.exe --uninstall
  ```

  </div>

### الخيار 3 — التثبيت على لينكس (`x86_64`)
حمّل إحدى الحزمتين من **[الإصدارات](https://github.com/zd10123334/rusty-player/releases/latest)**:

- **Debian / Ubuntu (`.deb`):**
  <div dir="ltr">

  ```bash
  sudo apt install ./rusty-player_1.0.0_amd64.deb
  ```

  </div>
- **أي توزيعة لينكس أخرى (`.tar.gz` — Arch, Fedora, openSUSE, إلخ):**
  <div dir="ltr">

  ```bash
  tar -xzf rusty-player-1.0.0-linux-x86_64.tar.gz
  cd rusty-player-1.0.0-linux-x86_64
  ./install.sh
  ```

  </div>

### الخيار 4 — البناء من الشيفرة المصدرية

ثبّت إصدار Rust المستقر ومكتبات الصوت والواجهة المذكورة في [ملف سير عمل الإصدار](../../.github/workflows/release-linux.yml)، ثم قم بالبناء:

<div dir="ltr">

```powershell
git clone https://github.com/zd10123334/rusty-player.git
cd rusty-player

cargo test
cargo build --release --bin rusty-player --bin rusty-media
```

</div>

على ويندوز، ابنِ المثبّت المستقل بعد بناء `rusty-player.exe`:

<div dir="ltr">

```powershell
$env:RUSTY_EMBED_PLAYER_EXE = (Resolve-Path "target\release\rusty-player.exe").Path
cargo build --release --bin RustyPlayer-Setup
```

</div>

---

## اختصارات لوحة المفاتيح

| المفتاح | الإجراء |
| --- | --- |
| `Space` / النقر على الفيديو | تشغيل / إيقاف مؤقت |
| `←` / `→` | تخطي `-10s` / `+10s` |
| `↑` / `↓` | رفع / خفض الصوت وتضخيمه `+10%` / `-10%` (حتى `300%`) |
| `M` | كتم / إلغاء الكتم |
| `P` أو **تصغير النافذة** | تبديل **صورة داخل صورة (PiP)** (دائماً في المقدمة) |
| `F` / `F11` / النقر المزدوج | تبديل ملء الشاشة |
| `Esc` | الخروج من ملء الشاشة أو وضع PiP |

---

## أدوات سطر الأوامر

تأتي أداة `rusty-media` مع تطبيق سطح المكتب للمستخدمين المتقدمين والسكربتات:

<div dir="ltr">

```powershell
# فحص الحاوية والدقة وبرامج الترميز ومعدل البت والتدفقات
rusty-media inspect movie.mkv
rusty-media inspect movie.mkv --json

# التقاط لقطة إطار عند الثانية 12.5
rusty-media screenshot movie.mkv -t 12.5 -o frame.png

# قص أو تحويل أو استخراج الصوت أو تضخيمه بنسبة 200%
rusty-media convert movie.mkv clip.mp3 --start 10 --duration 30 --audio-only --boost 200

# فتح الملف(ات) في واجهة Rusty Player
rusty-media play movie.mkv
```

</div>

---

## التوثيق

| المستند | المحتوى |
| --- | --- |
| [نظرة عامة على البنية المعمارية](../ARCHITECTURE.md) | البنية الداخلية بلغة Rust، معادلة القص الناعم، دورة حياة PiP التلقائي، والتسجيل في HKCU |
| [سجل التغييرات](../../CHANGELOG.md) | سجل الإصدارات (`v1.0.0`) |
| [المساهمة](../../CONTRIBUTING.md) | إعداد بيئة التطوير والفحوصات وإرشادات المساهمة |
| [البلاغات والمقترحات](https://github.com/zd10123334/rusty-player/issues) | الإبلاغ عن الأخطاء وطلب الميزات |

---

## الرخصة

مرخّص بموجب ترخيص مزدوج: **[MIT License](../../LICENSE-MIT)** و **[Apache License, Version 2.0](../../LICENSE-APACHE)**.

## تاريخ النجوم

<a href="https://star-history.com/#zd10123334/rusty-player&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zd10123334/rusty-player&type=Date" />
  </picture>
</a>

</div>
