# INGODOCR · by INGODSTUDIO

![INGOD Studio](docs/images/banner.png)

> **ภาษาไทยอยู่ด้านบน ฉบับภาษาอังกฤษอยู่ด้านล่าง → [English version below](#english)**

<a id="thai"></a>

## ภาษาไทย

**แอป OCR อ่านเอกสารภาษาไทย อังกฤษ จีน ญี่ปุ่น และเกาหลี ทำงานในเครื่องของคุณเอง** (Windows และ Android) พัฒนาโดย **[INGODSTUDIO · ingodstudio.com](https://ingodstudio.com)**
เขียนด้วย Rust + Tauri ใช้ CPU เป็นค่าเริ่มต้น มีโหมดเร็วผ่านการ์ดจอ ไม่มี Python ส่งออกได้ PDF (ค้นหาได้), Word, Excel, Markdown และ TXT

### ⬇ ดาวน์โหลด

#### [**INGODOCR-windows-x64-setup.exe · รุ่นล่าสุด**](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases/latest/download/INGODOCR-windows-x64-setup.exe) · Windows 10/11 64-bit · ~20 MB

#### [**INGODOCR-android-arm64.apk · รุ่นล่าสุด**](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases/latest/download/INGODOCR-android-arm64.apk) · Android 7.0 ขึ้นไป (ARM 64-bit) · ~55 MB

#### [**📘 คู่มือการใช้ (ไทย)**](docs/MANUAL.md) · [**📗 Manual (English)**](docs/MANUAL.en.md) · [คำสั่ง CLI](docs/CLI.md)

| | |
| --- | --- |
| ตัวติดตั้ง Windows | ราว 20 MB มีโมเดลภาษาไทย·อังกฤษและ PDFium ในตัว ติดตั้งแล้วใช้ได้เลย ลิงก์นี้ให้รุ่นล่าสุดเสมอ ถอนได้จาก "แอปที่ติดตั้ง" ของ Windows |
| แอป Android | คัดลอก APK ลงมือถือแล้วแตะเพื่อติดตั้ง (ต้องอนุญาต "ติดตั้งจากแหล่งที่ไม่รู้จัก") |
| ภาษาเพิ่ม | จีน·ญี่ปุ่น (~20 MB) และเกาหลี (~13 MB) กดดาวน์โหลดในแอปเมื่อเลือกภาษา |
| ยังไม่ได้เซ็น | Windows SmartScreen อาจเตือน ให้กด "ข้อมูลเพิ่มเติม" แล้ว "เรียกใช้ต่อไป" · APK เซ็นด้วยกุญแจทดสอบ |
| SHA-256 | [SHA256SUMS.txt](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases/latest/download/SHA256SUMS.txt) (รุ่นล่าสุด) · ทุกรุ่น: [Releases](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases) |

### 📸 หน้าตาแอป

<table>
<tr><td><img src="docs/images/screens/home.jpg" alt="หน้าแรก: ลากไฟล์มาวาง เลือกภาษาเอกสาร"></td><td><img src="docs/images/screens/review-columns.jpg" alt="ตรวจแก้ทีละบรรทัด เอกสารสองคอลัมน์"></td></tr>
<tr><td align="center">หน้าแรก: ลากไฟล์มาวาง เลือกภาษาเอกสาร</td><td align="center">ตรวจแก้ทีละบรรทัด เอกสารสองคอลัมน์</td></tr>
<tr><td><img src="docs/images/screens/review-table.jpg" alt="ตาราง ส่งออกเป็น Excel ได้"></td><td><img src="docs/images/screens/japanese-vertical.jpg" alt="ญี่ปุ่นแนวตั้ง อ่านจากขวาไปซ้าย"></td></tr>
<tr><td align="center">ตาราง ส่งออกเป็น Excel ได้</td><td align="center">ญี่ปุ่นแนวตั้ง อ่านจากขวาไปซ้าย</td></tr>
<tr><td><img src="docs/images/screens/android.jpg" alt="แอป Android"></td><td><img src="docs/images/screens/settings-dark.jpg" alt="ตั้งค่า แพ็กภาษา โหมดมืด"></td></tr>
<tr><td align="center">แอป Android</td><td align="center">ตั้งค่า แพ็กภาษา โหมดมืด</td></tr>
</table>

> **สถานะ: 0.1.0 · P1** ตัวติดตั้ง Windows 19.7 MB และแอป Android (APK 55 MB) ใช้ได้ทันทีหลังติดตั้ง · ภาษาจีน ญี่ปุ่น เกาหลี
> ดาวน์โหลดเมื่อเลือก · สแกนผ่านไดรเวอร์ Windows/eSCL และถ่ายรัวอัตโนมัติบนมือถือตามมาตามแผนใน [docs/PLAN.md](docs/PLAN.md)

### ทำอะไรได้

- **อ่าน PDF และรูป** (pdf, png, jpg, bmp, tif, webp) ด้วย **OpenThai2.2-OCR-Text** ของ iApp Technology ที่พอร์ตมาเป็น Rust ทั้งหมด
  รู้เองว่าหน้ากลับหัว ตะแคง เอียง แยกคอลัมน์ได้ อ่านได้ตรงกับต้นฉบับ (ต่างกัน 1 ตัวจาก 3,083 ตัว)
- **จีน (ตัวย่อ ตัวเต็ม) ญี่ปุ่น เกาหลี:** กดชิปภาษาแล้วดาวน์โหลดแพ็ก PaddlePaddle (20 MB / 13 MB, Apache-2.0, ตรวจ SHA-256) ครั้งเดียว
  อ่านญี่ปุ่น/จีนแนวตั้งเรียงคอลัมน์ขวาไปซ้ายได้
- **เร็ว:** ราว 0.1 วินาทีต่อหน้าบน CPU และเร็วขึ้นอีกในโหมด GPU (DirectML ใช้ได้กับการ์ดจอ DirectX 12 ทุกยี่ห้อ)
- **ส่งออก 5 แบบ:** PDF ค้นหาได้ (ภาพเดิม + ข้อความที่มองไม่เห็นวางตรงคำ), Word, Excel (ตารางลงช่อง), Markdown, TXT
  และปุ่ม **คัดลอก** ที่วางลง Word หรือ Excel แล้วยังเป็นตาราง
- **ตรวจทานและแก้:** ภาพหน้าพร้อมกรอบทุกบรรทัด บรรทัดที่เครื่องไม่มั่นใจเป็นสีเหลือง คลิกแก้ได้ทันที
- **สแกนรัว:** ลากหลายไฟล์ทั้งโฟลเดอร์ วางรูปด้วย Ctrl+V หรือรวมหลายหน้าเป็นเอกสารเดียว
- **เครื่องถ่ายเอกสารและสแกนเนอร์:** ตั้ง "Scan to Folder" มาที่ **โฟลเดอร์รับสแกน** ไฟล์ใหม่ถูกอ่านและส่งออกเอง
  ใช้ได้กับเครื่องสำนักงานแทบทุกยี่ห้อโดยไม่ต้องลงไดรเวอร์
- **มือถือ (iPhone และ Android):** สแกน QR บนจอ ถ่ายทีละหน้าแล้วส่งเข้าคอมเป็นเอกสารเดียว ไม่ต้องลงแอป
- **แอป Android:** อ่านในมือถือเองทั้งหมด เปิดไฟล์หรือถ่ายรูป ส่งออก 5 แบบลง Documents/INGODOCR ([คู่มือข้อ 10](docs/MANUAL.md#10-แอป-android))
- **โกโด (GODO):** สั่งงานด้วยภาษาไทยหรืออังกฤษ ใช้สมองในเครื่อง (LM Studio, llama.cpp, Ollama) หรือบัญชี ChatGPT ของคุณ
  สรุป แปล ส่งออก ค้นหา ทุกขั้นที่สำคัญถามก่อน · ไม่เลือกสมองก็ยังใช้ OCR ได้ครบ
- **ไม่มีจอดำเด้ง** และ **ปิดหน้าต่าง = ปิดทุกอย่าง** (เซิร์ฟเวอร์มือถือ งานที่ค้าง และ WebView ปิดตามหมด)
- สั่งงานจาก **CLI** ได้ทุกอย่างที่หน้าจอทำ ([docs/CLI.md](docs/CLI.md))

คู่มือการใช้งาน: **[docs/MANUAL.md](docs/MANUAL.md)** (ไทย) · **[docs/MANUAL.en.md](docs/MANUAL.en.md)** (English)

### ติดตั้งและถอน

ดับเบิลคลิก `INGODOCR_0.1.0_x64-setup.exe` (ติดตั้งให้ผู้ใช้คนเดียว ไม่ต้องใช้สิทธิ์ผู้ดูแล) แล้วเปิดใช้ได้เลย
Android: แตะ `INGODOCR-android.apk` ในมือถือ (Android 7.0 ขึ้นไป ARM 64 บิต) ถอนแบบแอปทั่วไป
ถอนผ่าน Windows → ตั้งค่า → แอป หรือ `uninstall.exe` ในโฟลเดอร์โปรแกรม ติ๊ก "ลบข้อมูลแอป" ถ้าจะลบเอกสารที่เก็บในแอปด้วย
(ไฟล์ที่ส่งออกไว้ใน Documents\INGODOCR ไม่ถูกลบ)

### สร้างจากซอร์ส

```powershell
.\tools\stage-resources.ps1                      # PDFium (ตรึง SHA-256) + แพ็กโมเดล ลง resources\
cargo build --release -p ingodocr --features gpu  # ตัวโปรแกรม (CPU + GPU)
cd src-tauri; cargo tauri build --features gpu    # ตัวติดตั้ง NSIS → target\release\bundle\nsis\
```

Android (ไม่ต้องมี Android Studio): `.\tools\android-setup.ps1` แล้ว `-Packages` (คุณยอมรับไลเซนส์ SDK ของ Google เอง) →
`.\tools\stage-android.ps1` (PDFium รุ่น Android ตรึง SHA-256) → `.\tools\build-android.ps1` → `target\INGODOCR-android.apk`

เครื่องมือนักพัฒนา (ไม่มี Python): `cargo xtask check` (กติกาโค้ด: ไฟล์ละไม่เกิน 1,500 บรรทัด) · `cargo xtask bench` ·
`cargo test --release --workspace` (รวมเทสต์ parity เทียบกับต้นฉบับ และเทสต์ทางมือถือตั้งแต่อัปโหลดจนได้เอกสาร)

ตอนออก release ให้อัปโหลดไฟล์ด้วยชื่อคงที่ `INGODOCR-windows-x64-setup.exe`, `INGODOCR-android-arm64.apk` และ
`SHA256SUMS.txt` แล้วตั้งเป็น Latest (ไม่ใช่ pre-release) เพราะลิงก์ดาวน์โหลดด้านบนชี้ไปที่ `releases/latest/download/<ชื่อไฟล์>`

### ไลเซนส์

**Business Source License 1.1** พร้อม Additional Use Grant ของ INGODSTUDIO (แบบเดียวกับ INGODVDO): ใช้ประมวลผลเอกสารได้ฟรี
ตราบที่รายได้หรือเงินทุนรวมไม่เกิน 100,000 USD ส่วนการขายหรือให้บริการแอปเป็นซอฟต์แวร์ต้องขอ Commercial License
แต่ละรุ่นเปลี่ยนเป็น GPL-2.0-or-later เมื่อครบ 4 ปี · สรุปภาษาไทย: [docs/LICENSE.th.md](docs/LICENSE.th.md) · ฉบับจริง: [LICENSE](LICENSE)

### โมเดลในแอป

ไลเซนส์ของ INGODOCR ข้างบนครอบคลุมเฉพาะโค้ดของ INGODSTUDIO **โมเดลไม่ใช่ของเรา** ยังเป็นของเจ้าของแต่ละราย และใช้ไลเซนส์ของเจ้าของ
โมเดลทุกตัวที่แอปใช้เป็น **Apache-2.0** ซึ่งอนุญาตให้แจกต่อได้ ถ้าระบุที่มาและแนบไลเซนส์ไปด้วย
ไฟล์ไลเซนส์และ NOTICE อยู่ในโฟลเดอร์ `third-party` และ `packs` ของตัวติดตั้ง และใน `assets/licenses` ของ APK

| โมเดล | ใช้อ่าน | เจ้าของ | ไลเซนส์ | แอปได้มาอย่างไร |
| --- | --- | --- | --- | --- |
| [OpenThai2.2-OCR-Text](https://huggingface.co/iapp/OpenThai2.2-OCR-Text-20261127) | ไทย อังกฤษ | iApp Technology Co., Ltd. (มีส่วนของ PaddlePaddle Authors) | Apache-2.0 | **แนบมาในตัวติดตั้งและ APK** ไฟล์ตรงกับต้นฉบับทุกไบต์ ไม่ได้แก้ |
| [PP-OCRv6_small_rec](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) | จีน ญี่ปุ่น | PaddlePaddle Authors | Apache-2.0 | **ไม่ได้แนบ** แอปดาวน์โหลดจาก Hugging Face ของ PaddlePaddle โดยตรงเมื่อคุณเลือกภาษา (ตรึงคอมมิตและ SHA-256) |
| [korean_PP-OCRv5_mobile_rec](https://huggingface.co/PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx) | เกาหลี | PaddlePaddle Authors | Apache-2.0 | **ไม่ได้แนบ** ดาวน์โหลดจากต้นทางเหมือนข้างบน |

INGODSTUDIO ไม่ได้ฝึกหรือแก้โมเดลเหล่านี้ และไม่ได้เก็บไว้บนเซิร์ฟเวอร์ของเรา ส่วนประกอบอื่นทั้งหมด: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

<a id="english"></a>

## English

**An OCR app for Thai, English, Chinese, Japanese and Korean documents that runs on your own device** (Windows and Android), by **[INGODSTUDIO · ingodstudio.com](https://ingodstudio.com)**.
Written in Rust + Tauri, CPU by default with a GPU fast mode, no Python. Exports a searchable PDF, Word, Excel,
Markdown and TXT.

### ⬇ Download

#### [**INGODOCR-windows-x64-setup.exe · latest**](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases/latest/download/INGODOCR-windows-x64-setup.exe) · Windows 10/11 64-bit · ~20 MB

#### [**INGODOCR-android-arm64.apk · latest**](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases/latest/download/INGODOCR-android-arm64.apk) · Android 7.0+ (ARM 64-bit) · ~55 MB

#### [**📗 User manual (English)**](docs/MANUAL.en.md) · [📘 คู่มือภาษาไทย](docs/MANUAL.md) · [CLI](docs/CLI.md)

| | |
| --- | --- |
| Windows installer | About 20 MB with the Thai·English model and PDFium inside; ready right after installing. The link always gives the latest release. Uninstall from Windows' Installed apps. |
| Android app | Copy the APK to the phone and tap it (allow "install unknown apps"). |
| More languages | Chinese·Japanese (~20 MB) and Korean (~13 MB) download in the app when you pick them. |
| Not signed yet | Windows SmartScreen may warn: choose "More info", then "Run anyway" · the APK is signed with a debug key. |
| SHA-256 | [SHA256SUMS.txt](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases/latest/download/SHA256SUMS.txt) (latest) · all releases: [Releases](https://github.com/InTechWeTrust/INGODOCR-BY-INGODSTUDIO/releases) |

### 📸 Screenshots

<table>
<tr><td><img src="docs/images/screens/home.jpg" alt="Home: drop files, pick the document language"></td><td><img src="docs/images/screens/review-columns.jpg" alt="Check and fix line by line, two columns"></td></tr>
<tr><td align="center">Home: drop files, pick the document language</td><td align="center">Check and fix line by line, two columns</td></tr>
<tr><td><img src="docs/images/screens/review-table.jpg" alt="Tables export to Excel"></td><td><img src="docs/images/screens/japanese-vertical.jpg" alt="Vertical Japanese, read right to left"></td></tr>
<tr><td align="center">Tables export to Excel</td><td align="center">Vertical Japanese, read right to left</td></tr>
<tr><td><img src="docs/images/screens/android.jpg" alt="The Android app"></td><td><img src="docs/images/screens/settings-dark.jpg" alt="Settings, language packs, dark mode"></td></tr>
<tr><td align="center">The Android app</td><td align="center">Settings, language packs, dark mode</td></tr>
</table>

> **Status: 0.1.0 · P1.** A 19.7 MB Windows installer and an Android app (55 MB APK), both ready right after
> installing. Chinese, Japanese and Korean download when picked. Scanning through Windows drivers / eSCL and hands-free
> page capture on phones follow the plan in [docs/PLAN.md](docs/PLAN.md).

### What it does

- **Reads PDF files and pictures** (pdf, png, jpg, bmp, tif, webp) with iApp Technology's **OpenThai2.2-OCR-Text**,
  ported to Rust in full: upside-down, sideways and skewed pages, columns; matches the reference (1 character in 3,083).
- **Chinese (simplified, traditional), Japanese, Korean:** pick the language and download PaddlePaddle's pack once
  (20 MB / 13 MB, Apache-2.0, SHA-256 checked); vertical Japanese/Chinese is read column by column, right to left.
- **Fast:** about 0.1 s a page on the CPU, faster in GPU mode (DirectML, any DirectX 12 card).
- **Five exports:** searchable PDF (the page picture with invisible text on each word), Word, Excel (tables in cells),
  Markdown, TXT, and a **Copy** button that pastes into Word or Excel as a table.
- **Review and correct:** the page with a box on every line; unsure lines are yellow; click to fix.
- **Rapid scanning:** drop many files or whole folders, paste pictures with Ctrl+V, or merge pages into one document.
- **Copiers and scanners:** point the machine's "Scan to Folder" at a **scan folder**; new files are read and exported
  on their own. Works with almost any office machine, no driver needed.
- **Phones (iPhone and Android):** scan the QR code on screen, take the pages, send them as one document. No app to install.
- **Android app:** reads on the phone itself; open files or take a picture; five exports into Documents/INGODOCR
  ([manual §10](docs/MANUAL.en.md#10-the-android-app)).
- **GODO:** give orders in Thai or English, with a brain on this computer (LM Studio, llama.cpp, Ollama) or your own
  ChatGPT account: summarise, translate, export, search; important steps ask first. OCR works fully with no brain.
- **No console windows**, and **closing the window ends everything** (phone server, jobs, WebView).
- Everything the screen does, the **CLI** does too ([docs/CLI.md](docs/CLI.md)).

User manual: **[docs/MANUAL.en.md](docs/MANUAL.en.md)** (English) · **[docs/MANUAL.md](docs/MANUAL.md)** (ไทย)

### Install and uninstall

Double-click `INGODOCR_0.1.0_x64-setup.exe` (per-user, no administrator rights) and open it. Android: tap
`INGODOCR-android.apk` on the phone (Android 7.0 or newer, 64-bit ARM); uninstall it like any app. Uninstall from Windows
Settings → Apps, or `uninstall.exe` in the program folder; tick "delete app data" to remove the documents kept in the
app too (exports in Documents\INGODOCR stay).

### Build

```powershell
.\tools\stage-resources.ps1                      # PDFium (pinned SHA-256) + the model pack into resources\
cargo build --release -p ingodocr --features gpu  # the program (CPU + GPU)
cd src-tauri; cargo tauri build --features gpu    # the NSIS installer → target\release\bundle\nsis\
```

Android (no Android Studio): `.\tools\android-setup.ps1`, then `-Packages` (you accept Google's SDK licences
yourself) → `.\tools\stage-android.ps1` (Android PDFium, pinned SHA-256) → `.\tools\build-android.ps1` →
`target\INGODOCR-android.apk`.

Developer tasks (no Python): `cargo xtask check` (code rules: at most 1,500 lines a file) · `cargo xtask bench` ·
`cargo test --release --workspace` (includes the parity test and an end-to-end phone upload test).

When releasing, upload the files under fixed names, `INGODOCR-windows-x64-setup.exe`, `INGODOCR-android-arm64.apk`
and `SHA256SUMS.txt`, and mark the release Latest (not pre-release): the download links above use
`releases/latest/download/<name>`.

### License

**Business Source License 1.1** with INGODSTUDIO's Additional Use Grant (as INGODVDO): free production use for
processing documents while Total Finances stay at or below USD 100,000; operating or selling INGODOCR as a commercial
software product or service needs a Commercial License. Each version becomes GPL-2.0-or-later four years after its
first release. Full text: [LICENSE](LICENSE) · Thai summary: [docs/LICENSE.th.md](docs/LICENSE.th.md).

### Models

The INGODOCR license above covers INGODSTUDIO's code only. **The models are not ours**: they belong to their authors
and keep their own licenses. Every model the app uses is **Apache-2.0**, which allows redistribution with credit and
the license text. Those texts and NOTICE files ship in the installer's `third-party` and `packs` folders and in the
APK's `assets/licenses`.

| Model | Reads | Author | License | How the app gets it |
| --- | --- | --- | --- | --- |
| [OpenThai2.2-OCR-Text](https://huggingface.co/iapp/OpenThai2.2-OCR-Text-20261127) | Thai, English | iApp Technology Co., Ltd. (with parts by the PaddlePaddle Authors) | Apache-2.0 | **Shipped in the installer and the APK**, byte for byte as published, unmodified |
| [PP-OCRv6_small_rec](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) | Chinese, Japanese | PaddlePaddle Authors | Apache-2.0 | **Not shipped**: downloaded straight from PaddlePaddle's Hugging Face page when you pick the language (pinned commit, SHA-256 checked) |
| [korean_PP-OCRv5_mobile_rec](https://huggingface.co/PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx) | Korean | PaddlePaddle Authors | Apache-2.0 | **Not shipped**: downloaded from the source as above |

INGODSTUDIO did not train or change these models and does not host them. All other components:
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
