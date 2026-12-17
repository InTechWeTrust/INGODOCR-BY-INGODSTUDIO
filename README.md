# INGODOCR · by INGODSTUDIO

> **ภาษาไทยอยู่ด้านบน ฉบับภาษาอังกฤษอยู่ด้านล่าง → [English version below](#english)**

<a id="thai"></a>

## ภาษาไทย

**แอป OCR อ่านเอกสารภาษาไทยและอังกฤษ ทำงานในเครื่องของคุณเอง** พัฒนาโดย **[INGODSTUDIO · ingodstudio.com](https://ingodstudio.com)**
เขียนด้วย Rust ใช้ CPU เป็นค่าเริ่มต้น มีโหมดเร็วผ่านการ์ดจอ ไม่มี Python ส่งออกได้ PDF (ค้นหาได้), Word, Excel, Markdown และ TXT

> **สถานะ: 0.1.0 · P0 (เอนจิน + CLI)** หน้าต่างแอป สแกนเนอร์ มือถือ Android และโกโด จะตามมาตามแผนใน [docs/PLAN.md](docs/PLAN.md)

### ตอนนี้ทำอะไรได้

- อ่านรูปเอกสาร (png, jpg, bmp, tif, webp) ด้วย **OpenThai2.2-OCR-Text** ของ iApp Technology ที่พอร์ตมาเป็น Rust ทั้งหมด
  ทั้งตรวจหน้ากลับหัว หน้าตะแคง หน้าเอียง แยกคอลัมน์ วรรณยุกต์ลอย ฟอนต์ไม่มีหัว และ ๙ ของพิมพ์ดีด
- อ่านได้ตรงกับรันไทม์ต้นฉบับของ iApp (ต่างกัน 1 ตัวอักษรจาก 3,083 ตัว บนหน้าทดสอบ 8 หน้า)
- เร็ว: เฉลี่ย 0.11 วินาทีต่อหน้าบน CPU (8 เธรด) และ 0.09 วินาทีบนการ์ดจอ (DirectML) โดยได้ข้อความเหมือนกันทุกตัว
- ส่งออก 5 แบบ: **PDF ค้นหาได้** (รูปเดิม + ชั้นข้อความที่มองไม่เห็นวางตรงคำ), **DOCX**, **XLSX** (ตารางลงช่อง), **MD**, **TXT**
- สั่งงานผ่าน CLI (ดู [docs/CLI.md](docs/CLI.md)) **ไม่มีจอดำเด้งขึ้นมา** ทุกโปรแกรมที่แอปเปิดจะปิดตามเมื่อปิดแอป

```powershell
ingodocr.exe --cli ocr scan1.png scan2.jpg --to pdf,docx,xlsx
```

### สร้างจากซอร์ส

```powershell
cargo build --release -p ingodocr
```

บิลด์ที่ใช้การ์ดจอได้ (`--fast`): `cargo build --release -p ingodocr --features gpu`
ต้องมีแพ็กโมเดล `OpenThai2.2-OCR-Text-20261127` (ดูที่ค้นหาใน [docs/CLI.md](docs/CLI.md#แพ็กโมเดล))

เครื่องมือนักพัฒนา (ไม่มี Python): `cargo xtask check` (กติกาโค้ด: ไฟล์ละไม่เกิน 1,500 บรรทัด) · `cargo xtask bench` ·
`cargo test --release` (รวมเทสต์ parity เทียบกับต้นฉบับ)

### ไลเซนส์

**Business Source License 1.1** พร้อม Additional Use Grant ของ INGODSTUDIO (แบบเดียวกับ INGODVDO): ใช้ประมวลผลเอกสารได้ฟรี
ตราบที่รายได้หรือเงินทุนรวมไม่เกิน 100,000 USD ส่วนการขายหรือให้บริการแอปเป็นซอฟต์แวร์ต้องขอ Commercial License
แต่ละรุ่นเปลี่ยนเป็น GPL-2.0-or-later เมื่อครบ 4 ปี · สรุปภาษาไทย: [docs/LICENSE.th.md](docs/LICENSE.th.md) · ฉบับจริง: [LICENSE](LICENSE)

โมเดลและส่วนประกอบของผู้อื่นใช้ไลเซนส์ของเจ้าของ: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
OCR ภาษาไทยโดย **OpenThai2.2-OCR-Text ของ iApp Technology Co., Ltd. (Apache-2.0)**

<a id="english"></a>

## English

**An OCR app for Thai and English documents that runs on your own computer**, by **[INGODSTUDIO · ingodstudio.com](https://ingodstudio.com)**.
Written in Rust, CPU by default with a GPU fast mode, no Python. Exports a searchable PDF, Word, Excel, Markdown and TXT.

> **Status: 0.1.0 · P0 (engine + CLI).** The app window, scanners, the Android app and GODO follow the plan in
> [docs/PLAN.md](docs/PLAN.md).

### What it does today

- Reads document pictures (png, jpg, bmp, tif, webp) with iApp Technology's **OpenThai2.2-OCR-Text**, ported to
  Rust in full: upside-down, sideways and skewed pages, columns, floating tone marks, loopless fonts, typewriter ๙.
- Matches iApp's reference runtime (1 character in 3,083 differs on the 8 test pages).
- Fast: 0.11 s per page on CPU (8 threads), 0.09 s on the GPU (DirectML), with identical text.
- Five exports: **searchable PDF** (the page picture with an invisible text layer on each word), **DOCX**, **XLSX**
  (tables land in cells), **MD**, **TXT**.
- Driven from the CLI ([docs/CLI.md](docs/CLI.md)). **No console window ever opens**, and every program the app
  starts ends when the app ends.

```powershell
ingodocr.exe --cli ocr scan1.png scan2.jpg --to pdf,docx,xlsx
```

### Build

```powershell
cargo build --release -p ingodocr
```

GPU build (for `--fast`): `cargo build --release -p ingodocr --features gpu`.
Needs the `OpenThai2.2-OCR-Text-20261127` model pack (where it is looked for: [docs/CLI.md](docs/CLI.md#model-pack)).

Developer tasks (no Python): `cargo xtask check` (code rules: at most 1,500 lines a file) · `cargo xtask bench` ·
`cargo test --release` (includes the parity test against the reference).

### License

**Business Source License 1.1** with INGODSTUDIO's Additional Use Grant (as INGODVDO): free production use for
processing documents while Total Finances stay at or below USD 100,000; operating or selling INGODOCR as a commercial
software product or service needs a Commercial License. Each version becomes GPL-2.0-or-later four years after its
first release. Full text: [LICENSE](LICENSE) · Thai summary: [docs/LICENSE.th.md](docs/LICENSE.th.md).

Models and other components keep their own licenses: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Thai OCR by **OpenThai2.2-OCR-Text, iApp Technology Co., Ltd. (Apache-2.0)**.
