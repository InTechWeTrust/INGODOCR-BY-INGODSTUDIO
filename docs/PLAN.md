# INGODOCR · แผนพัฒนาโดยละเอียด (Plan v0.2)

**วันที่:** 17 ธ.ค. 2026 · **สถานะ:** แผนก่อนเริ่มเขียนโค้ด เจ้าของตอบคำถามเปิดครบแล้ว (ข้อ 21.2) · **ผู้พัฒนา:** INGODSTUDIO
**ตั้งต้นจาก:** `F:\DOWNLOAD\INGOD_OCR_Research_and_Architecture.md` (งานวิจัย 17 ธ.ค. 2026) และโครงของ
`D:\Programs\INGODVDO-INGODSTUDIO` (INGODVDO 1.7.0: Rust + Tauri 2 + Yew, GODO, CLI, BUSL-1.1)

> แผนนี้แยก **ข้อเท็จจริงที่ตรวจแล้ว** ออกจาก **เป้าหมายที่ต้องวัดจริง** ตัวเลขความเร็ว ขนาด และความแม่นยำทุกตัวในแผนเป็นเป้าหรือค่าจากผู้พัฒนาโมเดล
> ยังไม่ใช่ผลวัดของ INGODSTUDIO จนกว่าจะผ่านเฟส P0

---

## 0. สรุปในหน้าเดียว

**INGODOCR** คือแอป OCR บน Windows ที่ทำงานในเครื่อง ไม่ต้องใช้เน็ต ไม่ต้องมีการ์ดจอ ติดตั้งแล้วใช้ได้ทันที

| เรื่อง | ตัดสินใจ |
| --- | --- |
| โครงแอป | Rust + Tauri 2 + หน้าจอ Yew (WASM) **โครงเดียวกับ INGODVDO** ไม่ fork DocCraft ทั้งก้อน (เหตุผลในข้อ 3) |
| สมอง OCR หลัก | OpenThai2.2-OCR-Text-20261127 (Apache-2.0, ONNX ~8 MB) ไทย + อังกฤษ **มากับตัวติดตั้ง** ใช้ได้ทันทีแบบออฟไลน์ |
| ภาษาเพิ่ม | แพ็กเลือกติดตั้ง: 中文 + 日本語 (PP-OCRv5), 한국어 (korean PP-OCRv5), อังกฤษ/ละติน |
| โหมด | **ปกติ (CPU)** เป็นค่าเริ่มต้นเสมอ · **เร็ว (GPU)** เมื่อเครื่องมีการ์ดจอ ผ่าน ONNX Runtime DirectML (ทุกยี่ห้อ) หรือ CUDA (แพ็กเสริม NVIDIA) |
| ส่งออกหลัก 5 แบบ | **PDF** (ค้นหาได้) · **MD** · **DOCX** · **XLSX** · **TXT** ทั้งบนคอมและในแอป Android (crate `export` ชุดเดียว) + JSON/CSV/HTML สำหรับระบบอื่น |
| ต่อ Word / Excel | ส่งออก .docx .xlsx ในตัว (ไม่ต้องมี Office) · คัดลอกแบบคงตาราง · ส่งเข้าเอกสาร/ชีตที่เปิดอยู่ (เมื่อมี Office) |
| ต่อเครื่องสแกน/เครื่องถ่ายเอกสาร | โฟลเดอร์รับสแกน (scan-to-folder) · สแกนตรงจาก Windows (USB/เครือข่าย, ถาดป้อนกระดาษ, สองหน้า) · สแกนไร้ไดรเวอร์ eSCL/AirScan |
| ต่อมือถือ | **แอป Android อยู่ในรุ่นแรก** (Tauri 2 mobile, ใช้ crate เดียวกับคอม): ถ่ายรัวอัตโนมัติ OCR ในมือถือได้ ส่งออก 5 แบบ ส่งเข้าคอม · iPhone ใช้หน้าเว็บผ่าน QR ในวง LAN (ยังไม่ทำแอป iOS) |
| สแกนรัว | ท่อแยกขั้น: รับภาพ → ทำความสะอาด → คิว OCR → ส่งออก รับภาพไม่ต้องรอ OCR เสร็จ |
| GODO (โกโด) | ผู้ช่วยในแอปตัวเดียวกับ INGODVDO สั่งได้ทั้งในแอปและ CLI สมอง = ในเครื่อง หรือบัญชี ChatGPT (ซับสคริปชัน) · สมองในเครื่อง **ผู้ใช้เลือกเอง**: แจ้งเตือนเสนอให้ครั้งแรก ปิดได้ แล้วไปเปิดเองใน ตั้งค่า |
| Python | **ไม่มีเลย** ทั้งในแอป ตัวติดตั้ง และเครื่องมือใน repo (เครื่องมือเขียนเป็น Rust `xtask` + PowerShell) สมองในเครื่องใช้ llama.cpp แบบ native ไม่ใช่ Basalt ที่มี Python |
| CLI | `ingodocr.exe --cli` รับ JSON หนึ่งออบเจ็กต์ทาง stdin เหมือน INGODVDO + `--headless` + คำสั่งสั้นสำหรับคน |
| ไลเซนส์ | BUSL-1.1 + Additional Use Grant ของ INGODSTUDIO แบบ INGODVDO (เกณฑ์ USD 100,000, เปลี่ยนเป็น GPL-2.0-or-later ใน 4 ปี) ปรับคำจาก "สื่อ" เป็น "เอกสาร" |
| เอกสาร | README ไทยก่อนแล้วอังกฤษ · คู่มือ + ถาม-ตอบ PDF ไทย/อังกฤษ · CLI.md / GODO.md / THIRD_PARTY_NOTICES.md |
| กติกาโค้ด | ไฟล์ละ **ไม่เกิน 1,500 บรรทัด** (ตรวจอัตโนมัติ) เป้าปกติ ≤ 800 · หนึ่งเรื่องมีเจ้าของโมดูลเดียว · repo เดียว `INGODOCR` ส่วนที่ยกจาก INGODVDO port เข้ามาครั้งเดียวแล้วเป็นของ INGODOCR (ข้อ 5.1) |

---

## 1. เป้าหมายและขอบเขต

### 1.1 ผู้ใช้และงานหลัก

| ผู้ใช้ | งานที่ต้องจบในไม่กี่คลิก |
| --- | --- |
| คนทั่วไป | ลากรูป/PDF มาวาง → ได้ข้อความ คัดลอกหรือบันทึกเป็น Word |
| สำนักงาน / ธุรการ | สแกนจากเครื่องถ่ายเอกสารเป็นปึก → ได้ PDF ค้นหาได้ + Word ทุกไฟล์ อัตโนมัติ |
| บัญชี / จัดซื้อ | ใบแจ้งหนี้/ตาราง → Excel ที่ตัวเลขไม่เพี้ยน มีธงเตือนช่องที่ไม่มั่นใจ |
| คนทำงานนอกออฟฟิศ | ถ่ายเอกสารรัว ๆ ด้วยมือถือ → เข้าคอมเป็นไฟล์เดียว |
| ทีม IT / นักพัฒนา / เอเจนต์ AI | สั่งผ่าน CLI หรือ GODO ต่อเข้า ERP / RPA / สคริปต์ |

### 1.2 หลักการที่ห้ามละเมิด

1. **ใช้ง่ายก่อน:** หน้าแรกมีปุ่มใหญ่ 4 ปุ่มและที่วางไฟล์ ไม่ต้องตั้งค่าก่อนใช้ ตั้งค่ามีไม่เกิน 6 ข้อ (ข้อ 13.4)
2. **ในเครื่องก่อน:** OCR ไม่ส่งเอกสารออกนอกเครื่อง ไม่มี telemetry การส่งข้อความให้ ChatGPT เกิดเฉพาะเมื่อผู้ใช้เลือกและอนุญาต
3. **CPU เป็นค่าเริ่มต้น:** ทุกฟังก์ชันพื้นฐานทำงานได้โดยไม่มีการ์ดจอ GPU เป็นตัวเร่งเท่านั้น
4. **ไม่แตะต้นฉบับ:** ไม่เขียนทับไฟล์ที่ผู้ใช้เลือก ผลลัพธ์เป็นไฟล์ใหม่เสมอ
5. **ไม่แก้ข้อมูลเงียบ ๆ:** ตัวเลข ยอดเงิน วันที่ เลขบัตร ชื่อคน ไม่ถูก "แก้ให้" อัตโนมัติ มีแต่ธงเตือนให้ตรวจ
6. **ไม่อ้างตัวเลขก่อนวัด:** ความเร็ว/ความแม่นยำที่ประกาศต้องมีผลวัดของเราเอง (ข้อ 19)
7. **ไม่มีโค้ดซ้ำ:** หนึ่งเรื่องมีโมดูลเจ้าของเดียว (ข้อ 18.2)

### 1.3 ไม่ทำในรุ่น 1.0

- โมเดลใหญ่ (VLM/LLM) เป็นเครื่อง OCR หลัก · PyTorch / Python / vLLM ในตัวติดตั้ง
- แก้ไข PDF เต็มรูปแบบ, cloud sync, ทำงานร่วมกันหลายคน, SSO/เซิร์ฟเวอร์องค์กร
- ลายมือทั้งหน้าเป็นความสามารถหลัก (OpenThai Text อ่านลายมือได้ ~10% ตาม Model Card) ให้เป็นทางเลือก "ให้สมองช่วยอ่าน" แทน (ข้อ 11.4)
- แอป iOS (เจ้าของตัดสิน 17 ธ.ค. 2026: ยังไม่ทำ; iPhone ใช้หน้าเว็บผ่าน QR ข้อ 10.3)
- Python ในทุกส่วนของผลิตภัณฑ์และ repo (ข้อ 18.4)

---

## 2. สิ่งที่มีอยู่แล้วและนำมาใช้ได้ทันที

| มีอยู่ | ที่ | ใช้ทำอะไร |
| --- | --- | --- |
| โครงแอป INGODVDO (workspace crates, Tauri 2, Yew UI, CLI, headless, GODO, updater, release.ps1, bump.py, third_party.py) | `D:\Programs\INGODVDO-INGODSTUDIO` | แม่แบบโครงทั้งหมด ไลเซนส์ README คู่มือ ขั้นออกรุ่น |
| `crates/onnx` (ort 2.0.0-rc.15, ONNX Runtime ลิงก์ในตัว ไม่มี DLL/Python) | INGODVDO | ฐานของ `crates/onnx` ใน INGODOCR |
| `crates/asr/src/openthai.rs` port โมเดล iApp เป็น Rust พร้อมบรรทัดเครดิต | INGODVDO | แบบอย่างการ port OpenThai + การเขียนเครดิต Apache/ชุมชน |
| `crates/director/src/{chatgpt,subscription}.rs`, `contracts/src/brain.rs` | INGODVDO | สมอง: ChatGPT device-code sign-in + local OpenAI-compatible |
| `crates/godo` (`Gate`: Look / Edit / Spend / Undo, 16 รอบต่อคำขอ, autopilot) | INGODVDO | แกน GODO |
| OpenThai2.2-OCR-Text-20261127 (det, rec, rec2, judge9, config.json, runtime/line_engine.py) | `F:\Models\Vision\OpenThai2.2-OCR-Text-20261127` | โมเดลหลัก + **ตัวอ้างอิง Python สำหรับเทียบผล (parity)** |
| korean_PP-OCRv5_rec_mobile.onnx | `F:\Models\Cache\rea-video\models` | ทดลองแพ็กเกาหลีใน P0 |
| rea-video `--ocr-lang th` (ใช้ OpenThai2.2 ใน Python อยู่แล้ว) | `D:\Programs\rea-video` | venv ที่มี runtime อ้างอิงพร้อม ใช้ **ครั้งเดียว** สร้างผลอ้างอิง (golden JSON) ไม่มีโค้ด Python เข้า repo (ข้อ 19.1) |

---

## 3. ADR-001: สร้างบนโครง INGODVDO ไม่ fork DocCraft ทั้งก้อน

**บริบท:** งานวิจัยแนะนำ fork DocCraft (MIT) เป็นฐาน แต่โจทย์ของเจ้าของต้องการ UI คล้าย INGODVDO, GODO, CLI แบบเดียวกัน และไลเซนส์เดียวกัน

| ทางเลือก | ข้อดี | ข้อเสีย |
| --- | --- | --- |
| A. Fork DocCraft (React + TS + MNN) | ฟีเจอร์ OCR เอกสารครบเร็ว | UI คนละระบบกับ INGODVDO (React vs Yew) ต้องเขียน GODO/CLI/ไลเซนส์/ออกรุ่นใหม่หมด, MNN ไม่รัน ONNX ของ OpenThai ตรง ๆ, repo เล็ก (~4 ดาว) ยังไม่ audit |
| B. Fork VelOCR | OCR-first | ปัญหาเดียวกับ A + ระบบแปล/remote provider เพิ่มพื้นผิวโจมตี |
| **C. โครง INGODVDO + ยืมเฉพาะโมดูลที่ต้องใช้** | UI/GODO/CLI/สมอง/ออกรุ่น/ไลเซนส์ ใช้ของที่ทดสอบแล้ว, ORT ตรงกับ OpenThai, ทีมรู้จักโค้ด | ต้องเขียนส่วน PDF/ตาราง/ส่งออกเอง (ยืมแนวคิดและโค้ดบางส่วนได้) |

**ตัดสินใจ: C.** อ่านและยืม (พร้อมเก็บ MIT/Apache notice ตามเงื่อนไข) เฉพาะ:

- DocCraft: การแยกหน้า TextBased / Scanned / Mixed, วาดเส้นแบ่งตาราง, region exclusion, smart paragraph merge
- paddle-ocr-rs / df-ppocr-rs (Apache-2.0): DBNet postprocess, crop/warp, CTC decode
- DeepOCR (MIT/Apache): แนวคิด invisible text layer
- Umi-OCR (MIT): เวิร์กโฟลว์และ UX อ้างอิง (ไม่ใช้โค้ด Python/Qt)

ทุก repo ที่ยืม: ตรึง commit, อ่านโค้ดก่อนรัน, บันทึกใน `docs/PROVENANCE.md` (ข้อ 17.1)

---

## 4. ภาพรวมสถาปัตยกรรม

```mermaid
flowchart LR
  subgraph IN[ทางเข้า]
    F[ไฟล์ / ลากวาง / Clipboard / จับจอ]
    S[เครื่องสแกน Windows<br/>ถาดป้อน + สองหน้า]
    E[เครื่องถ่ายเอกสาร eSCL]
    H[โฟลเดอร์รับสแกน<br/>scan-to-folder]
    P[มือถือ<br/>เว็บ LAN / แอป Android]
  end
  IN --> CAP[capture / bridge<br/>เก็บภาพลง inbox ทันที]
  CAP --> IMG[imaging<br/>หมุน ตัดขอบ ยืด ตัดหน้าว่าง/ซ้ำ]
  F --> DOC[docio<br/>PDF: แยกหน้า มีตัวอักษรแล้วหรือไม่]
  DOC -->|หน้ามีตัวอักษรใช้ได้| RES[ผลรายหน้า PageResult]
  DOC -->|หน้าเป็นภาพ| IMG
  IMG --> Q[คิวงาน store + worker]
  Q --> ENG[engine<br/>OpenThai / PP-OCRv5<br/>CPU หรือ GPU]
  ENG --> LAY[layout<br/>ลำดับอ่าน คอลัมน์ ตาราง]
  LAY --> RES
  RES --> UI[หน้าจอตรวจทาน]
  RES --> EXP[export<br/>TXT MD JSON CSV HTML DOCX XLSX PDF ค้นหาได้]
  EXP --> OFF[office<br/>เปิดใน Word/Excel, คัดลอกคงตาราง, ส่งเข้าเอกสารที่เปิด]
  GODO[GODO + สมอง<br/>ในเครื่อง / ChatGPT] -. คำสั่งชุดเดียวกับ CLI .-> Q
  CLI[ingodocr.exe --cli / --headless] --> Q
```

**หลักการไหลของงาน:** ทุกทางเข้าเขียนภาพหรือไฟล์ลง `inbox` ก่อนแล้วจบหน้าที่ทันที (รับต่อได้เลย) งานหนักอยู่ในคิว
หน้าจอ CLI และ GODO เรียก **ชุดคำสั่ง (op) ชุดเดียวกัน** ที่ผ่าน `src-tauri/src/ops.rs` จุดเดียว

---

## 5. โครง repository

```text
INGODOCR-INGODSTUDIO/                    # GitHub: InTechWeTrust/INGODOCR-BY-INGODSTUDIO (topic machine-5090)
  Cargo.toml                             # workspace, version, license = "BUSL-1.1"
  LICENSE  README.md  THIRD_PARTY_NOTICES.md  robots.txt  CHANGELOG.md
  crates/
    contracts/    # ชนิดข้อมูลทั้งหมด (serde) + validate เท่านั้น ไม่มี I/O
    store/        # SQLite: เอกสาร หน้า งาน โฟลเดอร์รับสแกน, ผังโฟลเดอร์ data, นโยบายเก็บไฟล์
    imaging/      # ถอดรหัสภาพ, EXIF, หมุน/ตัดขอบ/ยืดมุม, หน้าว่าง, ภาพซ้ำ, thumbnail
    docio/        # PDF (PDFium): ตรวจชั้นตัวอักษร, ดึงข้อความ+พิกัด, เรนเดอร์หน้า, TIFF หลายหน้า
    engine/       # OcrEngine trait, router ภาษา, det/ctc ใช้ร่วม, openthai/, ppocr/, เลือก CPU/GPU
    layout/       # ลำดับอ่าน, คอลัมน์, ย่อหน้า, ตาราง (เส้น/เรขาคณิต, SLANet ภายหลัง)
    export/       # txt md json csv html docx xlsx searchable-pdf, กัน formula injection
    capture/      # สแกนเนอร์ Windows, eSCL, โฟลเดอร์รับสแกน, จับจอ, clipboard
    bridge/       # เซิร์ฟเวอร์ LAN สำหรับมือถือ: จับคู่ QR, รับภาพ, หน้าเว็บมือถือ
    office/       # (Windows) เปิดใน Word/Excel, clipboard แบบ HTML/RTF, ส่งเข้าเอกสารที่เปิด (COM)
    packs/        # แพ็กโมเดล: manifest, ดาวน์โหลดต่อได้, SHA-256, ติดตั้ง/ถอด, ไลเซนส์ต่อแพ็ก
    onnx/         # (จาก INGODVDO) ONNX Runtime: environment เดียว, session CPU + GPU (DirectML/CUDA) + Android (NNAPI ภายหลัง)
    process/      # (จาก INGODVDO) โปรเซสลูก + ยกเลิกทั้งต้นไม้ (llama.cpp sidecar)
    brain/        # (จาก INGODVDO) สมอง: ในเครื่อง (OpenAI-compatible / llama.cpp ที่แอปจัดการ) + ChatGPT device-code
    agent/        # (จาก INGODVDO) แกน GODO: loop, Gate, ขออนุญาต, ย่อแชต, เก็บแชต
    godo-ocr/     # ตารางเครื่องมือ GODO ของ OCR (ชื่อ = op ของ CLI) + สกิลเริ่มต้น
  src-tauri/      # แอปเดียวทั้ง Windows และ Android: ops.rs (ทางเดียวของทุกคำสั่ง), worker, setup, updater
                  # ส่วนเฉพาะ Windows (cli, tray, capture, office) อยู่หลัง cfg(desktop)
    gen/android/  # โปรเจกต์ Android ที่ Tauri สร้าง + ปลั๊กอินกล้อง Kotlin เล็ก ๆ (ข้อ 10.4)
  ui/             # Yew: หน้าจอเดียวกันทั้งคอมและมือถือ (จัดวางตามจอ), i18n th/en, ui_kit/ (ปุ่ม GODO, แผงแชต, dialog)
  resources/
    packs/th-en/  # OpenThai Text core ONNX + LICENSE + NOTICE (มากับตัวติดตั้งและ APK)
    phone-web/    # หน้าเว็บสำหรับ iPhone/มือถือที่ไม่ลงแอป (HTML/CSS/JS เล็ก ๆ ไม่มี CDN)
  skills/ingodocr-workflow/              # สกิลเริ่มต้นของ GODO
  third-party/DEPENDENCIES.txt           # สร้างจาก Cargo.lock โดย `cargo xtask third-party`
  xtask/          # เครื่องมือผู้พัฒนาเป็น Rust: bump, third-party, check-lines, parity, bench, pack-skills, manual-pdf
  tools/          # release.ps1, prepare-update.ps1, android-setup.ps1 (PowerShell เท่านั้น ไม่มี .py)
  tests/          # fixtures สาธารณะ/สังเคราะห์, golden (ผลอ้างอิง OpenThai), e2e, security
  docs/           # PLAN.md, ADR/, CLI.md(.en), GODO.md, DEVICES.md, PHONE.md, OFFICE.md, LANGUAGES.md,
                  # HARDWARE.md, RELEASE.md, PROVENANCE.md, LICENSE.th.md, manual/ (html → PDF)
```

### 5.1 ส่วนที่ยกมาจาก INGODVDO (repo เดียว ไม่มี repo กลาง)

เจ้าของตัดสิน (17 ธ.ค. 2026): **repo ใหม่ `INGODOCR` repo เดียว** ไม่สร้าง repo กลาง โค้ดต่อไปนี้ port จาก INGODVDO **ครั้งเดียว** ตอน P0
แล้วเป็นของ INGODOCR (แก้ให้เข้ากับ OCR ได้เต็มที่) หัวไฟล์บันทึกต้นทาง `Ported from INGODVDO <commit>` และรายการอยู่ใน `docs/PROVENANCE.md`

| crate ใน INGODOCR | มาจาก INGODVDO | ปรับอะไร |
| --- | --- | --- |
| `onnx` | `crates/onnx` | เพิ่ม execution provider GPU (DirectML/CUDA), ตัวเลือกลิงก์ ORT ของ Android |
| `process` | `crates/process` | ใช้ตามเดิม |
| `brain` | `contracts/brain.rs` + `director/{chatgpt,subscription}.rs` (เฉพาะส่วนสมองข้อความ) | ตัด GPT Image / Codex CLI ออก, เพิ่มสมองในเครื่องที่แอปจัดการด้วย llama.cpp (ไม่ใช่ Basalt) |
| `agent` | `crates/godo` ส่วนแกน (`lib.rs`, `reply.rs`, Gate ใน `tools.rs`) | แยกตารางเครื่องมือออกไป `godo-ocr` |
| `ui/src/ui_kit/` + `ui/kit.css` | `ui/src/web/godo.rs`, `godo.css`, `style.css` ส่วนสี/ฟอนต์ | หน้าตาเดียวกับ INGODVDO |
| `tools/release.ps1`, `prepare-update.ps1` | `tools/` | เปลี่ยนชื่อแอป; ส่วนที่เป็น `.py` เขียนใหม่ใน `xtask` |

ภายใน INGODOCR ห้ามซ้ำ: แต่ละเรื่องมีเจ้าของเดียวตามข้อ 18.2 ถ้าแก้บั๊กในส่วนที่ยกมาแล้วบั๊กนั้นมีใน INGODVDO ด้วย ให้จดใน CHANGELOG และเปิดงานแยกให้ INGODVDO

### 5.2 ทิศทางการพึ่งพา (ห้ามย้อน)

```text
contracts  ←  imaging, docio, packs, brain
onnx       ←  engine
imaging    ←  engine, capture, bridge
engine     ←  layout
layout     ←  export
brain      ←  agent  ←  godo-ocr
store      ←  src-tauri (เท่านั้น)
capture, bridge, office, packs, export, godo-ocr, process  ←  src-tauri
ui         →  contracts เท่านั้น (ผ่าน Tauri invoke)
```

crate ใน `crates/` ห้ามพึ่ง `src-tauri` หรือ `ui` · ห้ามมี crate ใดเรียก op ข้ามกันเอง ต้องผ่าน `ops.rs`
crate ที่ต้อง build บน Android ได้: `contracts`, `onnx`, `imaging`, `docio`, `engine`, `layout`, `export`, `store`, `packs`, `brain`, `agent`, `godo-ocr`, `bridge` (ฝั่งส่ง)
crate เฉพาะ Windows: `capture`, `office`

---

## 6. รายละเอียดโมดูล

ตัวเลข "งบบรรทัด" คือเป้าขนาดไฟล์ ถ้าไฟล์ใดจะเกิน 800 ให้แยกตามหน้าที่ย่อยก่อนถึงเพดาน 1,500

### 6.1 `contracts` — ชนิดข้อมูลเดียวของทั้งระบบ

| ไฟล์ | เนื้อหา | งบ |
| --- | --- | ---: |
| `lib.rs` | re-export, `SCHEMA_VERSION` | 100 |
| `page.rs` | `DocumentResult`, `PageResult`, `Block`, `Line`, `Word`, `Polygon`, `Source` (digital/ocr/hybrid/edited), `CoordSpace` | 400 |
| `job.rs` | `Job`, `JobKind`, `JobState`, `Progress`, `Attempt` | 300 |
| `settings.rs` | `Settings` (6 ข้อผู้ใช้ + ค่าภายใน), `Mode` (Cpu/Gpu/Auto), `LangSet` | 250 |
| `pack.rs` | `PackManifest`, `PackFile`, `PackState` | 200 |
| `device.rs` | `Scanner`, `ScanSource` (flatbed/feeder/duplex), `ScanOptions`, `HotFolder`, `PhoneSession` | 250 |
| `ops.rs` | `Op` enum ของทุกคำสั่ง CLI + `Reply` + รหัสข้อผิดพลาด | 600 |

ตัวอย่าง `PageResult` (ใช้ทั้ง JSON export, CLI, GODO):

```json
{
  "schema_version": 1,
  "page_index": 0,
  "source": "ocr",
  "engine": {"id": "openthai-text", "model": "2.2.1", "sha256": "…", "device": "cpu"},
  "coord_space": "image_px",
  "width": 2480, "height": 3508, "rotation": 0,
  "text": "…",
  "blocks": [{"kind": "paragraph", "lines": [
    {"text": "ใบแจ้งหนี้เลขที่ 0012", "confidence": 0.97, "flags": ["number"],
     "polygon": [[100,100],[900,100],[900,140],[100,140]], "lang": "th"}]}],
  "tables": [],
  "warnings": []
}
```

`confidence: null` = เครื่องไม่ได้ให้ค่า (ไม่ใช่ 0) · `flags` เช่น `number`, `money`, `date`, `low_confidence`, `judge9`

### 6.2 `imaging` — ภาพก่อน OCR

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `decode.rs` | PNG/JPEG/BMP/TIFF/WebP, จำกัดขนาด (กันภาพระเบิด), EXIF orientation | 300 |
| `geometry.rs` | หมุน, crop, perspective warp จาก 4 มุม, affine | 400 |
| `page_find.rs` | หาขอบกระดาษในภาพถ่ายมือถือ (ขอบ + สี่เหลี่ยมใหญ่สุด) | 500 |
| `clean.rs` | deskew, ปรับแสง/คอนทราสต์อัตโนมัติ, ตัวอักษรสว่างบนพื้นมืด | 400 |
| `checks.rs` | หน้าว่าง (blank), ภาพซ้ำ (perceptual hash), ภาพเบลอ (Laplacian variance), นิ่งพอจะถ่าย (สำหรับถ่ายรัว) | 350 |
| `thumb.rs` | thumbnail สำหรับ UI | 120 |

ใช้ crate `image` + `imageproc` (MIT) ไม่ใช้ OpenCV (ลดขนาดและ native deps) · dewarp ของ OpenThai (UVDoc) เป็นแพ็กเสริมภายหลัง

### 6.3 `docio` — PDF และไฟล์หลายหน้า

- PDFium ผ่าน `pdfium-render` (MIT/Apache) + `pdfium.dll` จาก pdfium-binaries (BSD-3/Apache) มากับตัวติดตั้ง
- ต่อหน้า: ตรวจว่ามีชั้นตัวอักษรที่ **ใช้ได้จริง** (ไม่ใช่แค่มี text object: วัดสัดส่วนอักขระที่ map Unicode ได้ และพื้นที่ที่ข้อความครอบคลุม)
- หน้าที่ใช้ได้: ดึงข้อความ + พิกัด → `PageResult{source: digital}` ไม่ผ่าน OCR
- หน้าภาพ: เรนเดอร์ที่ 300 DPI (ค่าเริ่ม; วัด 200/300 ใน P0) แล้วเข้าคิว OCR
- PDF มีรหัสผ่าน: ถามรหัส ไม่เดา · PDF ลงลายเซ็น: ไม่แตะ สร้างไฟล์ใหม่และเตือน
- ไม่รัน JavaScript/action ใน PDF

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `pdf.rs` | เปิด, นับหน้า, รหัสผ่าน, เรนเดอร์ (worker thread เดียวของ PDFium) | 500 |
| `text_layer.rs` | ตรวจคุณภาพชั้นตัวอักษร + ดึงข้อความ/พิกัด | 450 |
| `tiff.rs` | TIFF หลายหน้า (สแกนเนอร์ชอบส่งแบบนี้) | 150 |
| `source.rs` | `PageSource` เดียวสำหรับทุกชนิดไฟล์ (iterator หน้าแบบสตรีม ไม่โหลดทั้งไฟล์) | 250 |

### 6.4 `engine` — เครื่อง OCR

```rust
pub trait OcrEngine: Send + Sync {
    fn id(&self) -> &'static str;                 // "openthai-text", "ppocr5-zhja", "ppocr5-ko", "ppocr5-latin"
    fn langs(&self) -> &'static [Lang];
    fn read(&self, page: &PageImage, opts: &ReadOptions) -> Result<PageResult>;
}
```

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `lib.rs` | trait, `ReadOptions`, `EngineSet` (โหลดครั้งเดียว ใช้ซ้ำ) | 250 |
| `router.rs` | เลือกเครื่องตาม `LangSet`; หลายภาษา = det ครั้งเดียว แล้วส่งบรรทัดให้ rec ที่เลือก (ข้อ 8.2) | 300 |
| `device.rs` | เลือก CPU/GPU, จำนวน worker × thread, fallback เป็น CPU เมื่อ GPU ล้ม | 300 |
| `det.rs` | DBNet: resize, normalize, threshold, unclip, polygon (ใช้ร่วมทุกเครื่อง) | 600 |
| `crop.rs` | ตัดบรรทัดตาม polygon + perspective, เรียงความสูงสำหรับ batch | 300 |
| `ctc.rs` | CTC greedy decode + dictionary + confidence (ใช้ร่วม) | 250 |
| `openthai/mod.rs` | ประกอบ pipeline ตาม `line_engine.py` + `config.json` | 700 |
| `openthai/rec2.rs` | เงื่อนไขใช้ rec2 (ฟอนต์ไม่มีหัว) | 300 |
| `openthai/judge9.rs` | แยก ๙/๕ (threshold 0.95 ตาม config) | 200 |
| `openthai/thai_norm.rs` | normalization ตาม `thai_norm.py` ทุกกฎ + เทสต่อกฎ | 300 |
| `openthai/join.rs` | รวมเครื่องหมายลอย, decimal comma, junk filter (`drop_below`, `junk_below`, `min_chars…`) | 400 |
| `ppocr/mod.rs` | PP-OCRv5 det + rec ตามแพ็ก (zh-ja, ko, latin) ใช้ `det.rs`/`ctc.rs` ร่วม | 400 |
| `ppocr/orient.rs` | หมุนหน้า 0/90/180/270 + บรรทัดแนวตั้ง (CJK) | 300 |

**กติกา port OpenThai (จากงานวิจัยข้อ 2.1.2):** ห้ามเดา threshold/normalization ทุกค่ามาจาก `config.json`, `det.yml`, `line_engine.py`
พร้อมอ้างบรรทัดต้นทางใน comment · ทุกไฟล์ที่ port ใส่หัว "Based on OpenThai2.2-OCR-Text by iApp Technology (Apache-2.0). Modified by INGODSTUDIO (ported to Rust)."

### 6.5 `layout` — ลำดับอ่านและตาราง

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `order.rs` | ลำดับอ่าน: บน→ล่าง, หลายคอลัมน์ (XY-cut), ข้อความแนวตั้งขวา→ซ้าย (ญี่ปุ่น/จีน) | 500 |
| `paragraph.rs` | รวมบรรทัดเป็นย่อหน้า, หัวข้อ, รายการ | 350 |
| `table_lines.rs` | ตารางมีเส้น: morphology หาเส้นแนวนอน/ตั้ง → กริด → cell | 600 |
| `table_geom.rs` | ตารางไม่มีเส้น: จัดคอลัมน์จากพิกัดบรรทัด + ตารางที่ผู้ใช้วาดเส้นแบ่งเอง | 500 |
| `table_fill.rs` | จับบรรทัด OCR ลง cell, cell ว่าง, merged cell, row/col span | 400 |
| `slanet.rs` | (P5) SLANet_plus สำหรับตารางซับซ้อน แพ็กเสริม | 400 |
| `exclude.rs` | ตัด header/footer/ลายน้ำ/พื้นที่ที่ผู้ใช้ระบาย | 200 |

### 6.6 `export` — ส่งออก

**5 แบบหลักที่ต้องได้ทุกช่องทาง (คอม, Android, CLI, GODO):** PDF ค้นหาได้ · MD · DOCX · XLSX · TXT
ทุก crate ด้านล่างเป็น Rust ล้วน ไม่ต้องมี Office/LibreOffice/Python จึง build บน Android ได้ด้วย

| ไฟล์ | รูปแบบ | crate | งบ |
| --- | --- | --- | ---: |
| `text.rs` | TXT, Markdown, HTML (escape ทุกอย่าง) | — | 300 |
| `json.rs` | JSON ตาม `contracts::page` | serde_json | 80 |
| `csv.rs` | CSV UTF-8 BOM (Excel ไทยเปิดถูก) + กัน formula injection (`=`, `+`, `-`, `@`, tab, CR นำหน้า → ใส่ `'`) | csv | 200 |
| `docx.rs` | Word: ย่อหน้า, หัวข้อ, ตาราง, ฟอนต์ไทย (TH Sarabun New ถ้าเครื่องมี ไม่ฝังฟอนต์), หมายเลขหน้าเป็นตัวแบ่ง | docx-rs (MIT) | 600 |
| `xlsx.rs` | Excel: หนึ่งตาราง = หนึ่งชีต, ตัวเลขเก็บเป็น **ข้อความ** ถ้ามีศูนย์นำหน้า/เลขยาว/เลขไทย, ช่องไม่มั่นใจระบายเหลือง + comment, ชีต "แหล่งที่มา" บอกหน้า/พิกัด | rust_xlsxwriter (MIT/Apache) | 600 |
| `pdf_search.rs` | PDF ค้นหาได้: ภาพเดิมไม่บีบซ้ำ + ชั้นข้อความล่องหน (render mode 3), ToUnicode ถูก, ฟอนต์ไทยแบบ subset | krilla หรือ pdf-writer (MIT/Apache) — เลือกใน P1 spike | 800 |
| `naming.rs` | ตั้งชื่อไฟล์ผลลัพธ์ไม่ชนกัน, เขียนไฟล์ชั่วคราวแล้ว rename (atomic) | — | 150 |

**ทดสอบเฉพาะไทยของ PDF ค้นหาได้ (gate):** ค้นคำไทยใน Edge/Acrobat/Foxit ได้, คัดลอกแล้วสระ-วรรณยุกต์ไม่แตก, ตำแหน่งตรงภาพ, หน้าหมุนแล้วไม่เพี้ยน, PDF ผสมไม่มีข้อความซ้ำ

### 6.7 `capture` — เครื่องสแกนและเครื่องถ่ายเอกสาร (รายละเอียดข้อ 10.2)

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `lib.rs` | trait `Scanner { list, capabilities, scan(opts, sink) }`, รวมผลจากทุกแหล่ง | 200 |
| `windows_scan.rs` | WinRT `Windows.Devices.Scanners.ImageScanner` (ผ่าน crate `windows`): flatbed, feeder, duplex, DPI, สี/เทา/ขาวดำ, สแกนรัวจากถาด | 600 |
| `escl.rs` | eSCL/AirScan: ค้นหาด้วย mDNS `_uscan._tcp` / `_uscans._tcp`, `ScannerCapabilities`, `ScanJobs`, ดึง `NextDocument` วนจนถาดหมด | 600 |
| `hot_folder.rs` | เฝ้าโฟลเดอร์ (notify crate), รอไฟล์เขียนเสร็จ (ขนาดนิ่ง + เปิดแบบ exclusive ได้), ย้ายต้นฉบับไป `done\` | 400 |
| `screen.rs` | จับภาพหน้าจอ/บางส่วน (xcap, Apache-2.0) + hotkey ทั่วระบบ | 250 |
| `clipboard.rs` | รับภาพจาก clipboard | 100 |
| `twain.rs` | (ภายหลัง ถ้ามีผู้ใช้ต้องการ) TWAIN DSM 64-bit สำหรับสแกนเนอร์ที่มีแต่ไดรเวอร์ TWAIN | — |

### 6.8 `bridge` — มือถือในวง LAN (รายละเอียดข้อ 10.3)

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `server.rs` | axum (MIT) ผูกกับ IP วงภายใน, เปิดเมื่อกด "ถ่ายจากมือถือ" เท่านั้น, ปิดเองเมื่อว่าง 30 นาที | 400 |
| `pair.rs` | โทเคนสุ่ม 128 บิตต่อรอบ, QR (crate `qrcode`), จำกัดอุปกรณ์ที่จับคู่, ยกเลิกได้ | 250 |
| `upload.rs` | รับภาพทีละใบ (จำกัดขนาด/ชนิด), เขียนลง inbox, ตอบลำดับหน้า | 300 |
| `events.rs` | ส่งสถานะกลับมือถือ (SSE): "ได้ภาพหน้า 7 แล้ว", "OCR เสร็จ" | 200 |
| `discover.rs` | (P1) ประกาศ `_ingodocr._tcp` ทาง mDNS ให้แอป Android ต่อกลับเองโดยไม่ต้องสแกน QR ซ้ำ | 150 |

### 6.9 `office` — Word / Excel (รายละเอียดข้อ 10.1)

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `open.rs` | เปิดไฟล์ผลลัพธ์ด้วยโปรแกรมเริ่มต้นของ Windows (Word/Excel/LibreOffice) | 80 |
| `clipboard.rs` | คัดลอกพร้อมกันสามแบบ: ข้อความล้วน + HTML (ตาราง/ย่อหน้า) + RTF → วางใน Word ได้ตาราง วางใน Excel ได้ช่อง | 300 |
| `automation.rs` | (P4, Windows + มี Office) COM: แทรกที่เคอร์เซอร์ใน Word ที่เปิดอยู่, วางตารางที่ช่องที่เลือกใน Excel; ไม่มี Office → ปุ่มนี้ซ่อน | 600 |

### 6.10 `packs` — แพ็กโมเดล

- manifest ฝังในแอปต่อรุ่น (ไม่ดึง manifest จากเน็ตตอนรัน): id, เวอร์ชัน, URL ต้นทาง, ขนาด, SHA-256 ทุกไฟล์, ไลเซนส์, ข้อความเครดิต, ภาษา, ต้องใช้ ORT รุ่นใด
- ดาวน์โหลดเมื่อผู้ใช้กดเท่านั้น, ต่อจากที่ค้างได้, ตรวจ SHA-256 ก่อนเปิดใช้, ไฟล์ไม่ตรง = ลบทิ้งและแจ้ง
- ติดตั้งแบบออฟไลน์: ลากไฟล์ `.ingodpack` (zip ที่มี manifest) เข้าหน้าโมเดล (องค์กรที่ปิดเน็ต)
- ถอดแพ็ก: ย้ายไปถังรีไซเคิล

| ไฟล์ | งบ |
| --- | ---: |
| `catalog.rs` (รายการแพ็กของรุ่นนี้) | 300 |
| `download.rs` (resume, hash, ยกเลิก) | 400 |
| `install.rs` (ติดตั้ง/ถอด/ตรวจซ้ำ/ออฟไลน์) | 350 |

### 6.11 `store` — ฐานข้อมูลและโฟลเดอร์

SQLite (rusqlite bundled, MIT) ที่ `data\ingodocr.db`

| ตาราง | เก็บอะไร |
| --- | --- |
| `documents` | ชื่อ, ไฟล์ต้นทาง (พาธ + hash), เวลา, ภาษา, สถานะ, จำนวนหน้า |
| `pages` | ลำดับ, ภาพที่ใช้ OCR (พาธใน `temp`/`work`), `PageResult` JSON, แก้ไขโดยผู้ใช้หรือไม่ |
| `jobs` | งานคิว, ความคืบหน้า, ความพยายาม, ข้อผิดพลาด |
| `hot_folders` | โฟลเดอร์ต้นทาง, ภาษา, รูปแบบส่งออก, โฟลเดอร์ปลายทาง |
| `audit` | metadata เท่านั้น (ใคร/อะไร/เมื่อไร/กี่หน้า) **ไม่เก็บข้อความ OCR** |

| ไฟล์ | งบ |
| --- | ---: |
| `lib.rs` (เปิด, migration, ผังโฟลเดอร์ `INGODOCR_DATA`) | 400 |
| `documents.rs` | 500 |
| `jobs.rs` (คิว, claim, retry, cancel) | 600 |
| `retention.rs` (ลบ temp/ภาพทำงานตามนโยบาย) | 200 |

### 6.12 `src-tauri` — ตัวแอป

| ไฟล์ | หน้าที่ | งบ |
| --- | --- | ---: |
| `main.rs` | แยกโหมด: หน้าจอ / `--cli` / `--headless` / `--watch` / คำสั่งสั้น / `--setup-runtime` | 200 |
| `ops.rs` | **จุดเดียว** แปลง `Op` → การทำงาน (หน้าจอ CLI GODO เรียกที่นี่) | 1,000 → แยก `ops/*.rs` ตามหมวดเมื่อเกิน 800 |
| `commands.rs` | Tauri commands บาง ๆ ที่เรียก `ops.rs` | 400 |
| `worker.rs` | worker pool, ท่อสแกนรัว (ข้อ 9), ยกเลิก, ความคืบหน้าไปหน้าจอ | 700 |
| `cli.rs` | อ่าน JSON stdin → `ops` → stdout, exit code, คำสั่งสั้นสำหรับคน | 500 |
| `godo.rs` | ต่อ `agent` กับตารางเครื่องมือของ `godo-ocr` | 400 |
| `mobile.rs` | (Android) จุดเข้าแอปมือถือ, สิทธิ์กล้อง/ไฟล์, แชร์ไฟล์ไปแอปอื่น, ส่งเข้าคอม | 400 |
| `tray.rs` | ไอคอนถาด: เฝ้าโฟลเดอร์รับสแกนเบื้องหลัง, จับจอด่วน | 200 |
| `setup.rs` | ติดตั้งครั้งแรก, ตรวจแพ็กไทย, ย้ายโฟลเดอร์ data | 300 |
| `desktop.rs` | หน้าต่าง, drag-drop, deep link `ingodocr://`, updater | 400 |

### 6.13 `ui` — หน้าจอ (รายละเอียดข้อ 13)

| ไฟล์ | หน้าจอ | งบ |
| --- | --- | ---: |
| `web.rs` | router, state, invoke wrapper | 600 |
| `web/home.rs` | หน้าแรก | 500 |
| `web/queue.rs` | คิวงาน | 400 |
| `web/library.rs` | เอกสารทั้งหมด (ค้นหาในข้อความได้) | 500 |
| `web/review.rs` + `web/review/overlay.rs` + `web/review/table.rs` | ตรวจทาน: ภาพ+กรอบ / ข้อความ / ตาราง | 700 + 500 + 600 |
| `web/devices.rs` | สแกนเนอร์ มือถือ โฟลเดอร์รับสแกน | 600 |
| `web/packs.rs` | ภาษาและโมเดล | 400 |
| `web/settings.rs` | ตั้งค่า 6 ข้อ + สมอง GODO | 400 |
| `i18n/th.rs`, `i18n/en.rs` | ข้อความหน้าจอทั้งหมด (ห้ามฝังข้อความในโค้ดหน้าจอ) | ไฟล์ละ ≤ 800 |
| `web/camera.rs` | (Android) กล้องสด + กรอบขอบกระดาษ + ถ่ายอัตโนมัติ + แถบหน้าที่ถ่าย | 700 |
| `ui_kit/*.rs` | ปุ่ม GODO, แผงแชต, toast, dialog อนุญาต (ยกจาก INGODVDO ข้อ 5.1) | ไฟล์ละ ≤ 700 |

---

## 7. โหมด CPU (ค่าเริ่ม) และ GPU (เร็ว)

| | ปกติ (CPU) | เร็ว (GPU) |
| --- | --- | --- |
| ใช้เมื่อ | ทุกเครื่อง ค่าเริ่มต้นเสมอ | ผู้ใช้เปิดเอง; ปุ่มนี้ขึ้นเมื่อพบการ์ดจอที่ใช้ได้ |
| runtime | ONNX Runtime CPU (ลิงก์ในตัว) | ORT **DirectML** (NVIDIA/AMD/Intel บน Windows, มากับตัวติดตั้ง) · ORT **CUDA** (แพ็กเสริม "เร่งด้วย NVIDIA" เพราะ DLL ใหญ่) |
| worker | ~ จำนวนคอร์จริง ÷ 2, thread ต่อ worker 1–2 (วัดใน P0), จำกัด RAM | det + rec เป็น batch บน GPU, CPU ทำงานภาพและ layout ขนานไป |
| โมเดลใหญ่ | ไม่ใช้ | ปลดล็อก "อ่านเอกสารซับซ้อน" (OpenThai2.2-OCR-Markdown GGUF ผ่าน llama.cpp fork ของ iApp เป็น sidecar) |
| ถ้าล้ม | — | กลับไป CPU อัตโนมัติ บอกผู้ใช้หนึ่งบรรทัด |

**ข้อควรระวังที่ต้องวัดใน P0:** โมเดล OpenThai เล็กมาก (~2M พารามิเตอร์) GPU อาจไม่เร็วกว่า CPU หลายคอร์ต่อหน้าเดียว
GPU คุ้มเมื่อ batch หลายบรรทัด/หลายหน้า (สแกนรัว) และกับโมเดล PP-OCRv5 server/โมเดล Markdown
ถ้าวัดแล้วโมเดลใดไม่เร็วขึ้นบน GPU โหมดเร็วจะใช้ CPU กับโมเดลนั้นเอง (ตาราง `device.rs` ตัดสินจากผลวัด ไม่ใช่ความเชื่อ)
DirectML อยู่ในสถานะดูแลต่อเนื่องของ Microsoft (ไม่มีฟีเจอร์ใหม่) ให้ประเมิน Windows ML เป็นทางถัดไปใน P5

---

## 8. ภาษา

### 8.1 แพ็กภาษา

| แพ็ก | โมเดล | ไลเซนส์ | ขนาด (ต้องวัด) | มากับตัวติดตั้ง |
| --- | --- | --- | ---: | :---: |
| **ไทย + อังกฤษ** (ค่าเริ่ม) | OpenThai2.2-OCR-Text 2.2.1: det, rec, rec2, judge9 | Apache-2.0 | ~8.3 MB | ✅ |
| 中文 + 日本語 (+ อังกฤษ) | ✅ **PP-OCRv6_small_rec** (ONNX ทางการของ PaddlePaddle บน Hugging Face, 18,708 ตัว: จีนตัวย่อ ตัวเต็ม ญี่ปุ่น อังกฤษ) ใช้ det ของ OpenThai ร่วม | Apache-2.0 | 20 MB | ดาวน์โหลด |
| 中文 + 日本語 แม่นยำสูง | PP-OCRv5 server rec (ต้องเครื่องแรงหรือโหมด GPU) | Apache-2.0 | ~80 MB | ดาวน์โหลด |
| 한국어 (+ อังกฤษ) | ✅ **korean_PP-OCRv5_mobile_rec** (11,945 ตัว รวมฮันกึล 11,172) ใช้ det ของ OpenThai ร่วม | Apache-2.0 | 13 MB | ดาวน์โหลด |
| อังกฤษ/ละติน (ฝรั่งเศส เยอรมัน เวียดนาม มลายู อินโดฯ…) | latin PP-OCRv5 rec | Apache-2.0 | ~10 MB | ดาวน์โหลด |
| เอกสารซับซ้อน ไทย-อังกฤษ (P5) | OpenThai2.2-OCR-Markdown GGUF (Q8 decoder + F16 mmproj ~1.12 GB) | OpenMDW-1.1 | ~1.1 GB | ดาวน์โหลด |
| ตารางซับซ้อน (P5) | SLANet_plus ONNX | Apache-2.0 | ~7 MB | ดาวน์โหลด |

**ทำแล้ว (18 ธ.ค. 2026):** `det.onnx` ของ OpenThai คือ PP-OCRv6_tiny_det (SHA-256 ตรงกับของ PaddlePaddle) แพ็กภาษาจึงมีแค่ตัวอ่าน
(`rec.onnx` + `rec_dict.txt` ที่ดึงจาก `inference.yml` + `config.json`) แล้วอ่านหน้าด้วยตรรกะหน้าของ OpenThai ชุดเดียว (หมุน เอียง แยกคอลัมน์)
บวกตัวเลือกต่อแพ็ก: `thai_text=false`, `rec.plain` (ภาพสี + normalize แบบ Paddle), `vertical_text` (zh-ja: คอลัมน์ขวา→ซ้าย),
`rec.space_hint` (ใส่ช่องว่างเมื่อโมเดลให้ความน่าจะเป็นของช่องว่างถึงเกณฑ์) · แคตตาล็อกตรึง commit, SHA-256 และขนาดใน `crates/packs`
· ผล: หน้าทดสอบ 4 หน้า (จีน ญี่ปุ่นแนวนอน ญี่ปุ่นแนวตั้ง 3 คอลัมน์ เกาหลี) CER 0.000 (`cargo test -p ingod-engine --release --test cjk`)
· ความเร็ว CPU 8 เธรด 0.135 วิ/หน้า (zh-ja), 0.12 (ko); DirectML 0.09 · ภาษาหน้าแรกเป็นชิปแบบ "ทั้งเอกสารใช้ภาษาที่เลือก" (ตัวจำแนกสคริปต์ยังเป็นงาน P5)

### 8.2 เลือกภาษาแบบไม่ปวดหัว

- หน้าแรกมีชิปภาษา: **ไทย·EN** (เปิดไว้) · **中文·日本語** · **한국어** · **อื่น ๆ** — กดชิปที่ยังไม่มีแพ็ก = ถาม "ดาวน์โหลด ~20 MB?" ครั้งเดียว
- เลือกได้หลายชิป: ตรวจจับบรรทัดครั้งเดียว แล้วให้แต่ละบรรทัดผ่าน recognizer ตามสคริปต์ที่ตรวจได้จากตัวจำแนกสคริปต์เล็ก ๆ
  **ไม่ตัดสินจากการเทียบ confidence ข้ามโมเดล** (งานวิจัยข้อ 7 เตือนว่าเทียบกันตรง ๆ ไม่ได้) — ถ้าตัวจำแนกสคริปต์ยังไม่ผ่านเทสใน P5
  ให้ใช้วิธีเรียบง่ายก่อน: ทั้งเอกสารใช้ภาษาตามชิปที่เลือก
- ภาษาที่เลือกจำไว้ต่อโฟลเดอร์รับสแกนและต่อการจับคู่มือถือ
- ข้อความแนวตั้ง (ญี่ปุ่น/จีน): `ppocr/orient.rs` + ลำดับอ่านขวา→ซ้ายใน `layout/order.rs` เป็นเทสบังคับของแพ็ก CJK

### 8.3 ภาษาหน้าจอ

ไทย และ อังกฤษ ใน 1.0 (เหมือน INGODVDO) · โครง i18n รองรับ 中文/日本語/한국어 ภายหลังโดยเพิ่มไฟล์ `i18n/*.rs` อย่างเดียว

---

## 9. สแกนรัว: ท่องานแบบไม่ติดขัด

```mermaid
flowchart LR
  A[ทางเข้า<br/>ADF / eSCL / มือถือ / โฟลเดอร์] -->|เขียนไฟล์ลง inbox ทันที| B[(inbox บนดิสก์)]
  B --> C[ขั้นเตรียมภาพ<br/>2 thread]
  C -->|หน้าว่าง/ซ้ำ ข้าม| X[ทิ้งพร้อมบันทึก]
  C --> D[คิว OCR มีขอบเขต<br/>bounded channel]
  D --> E[OCR workers<br/>CPU N ตัว หรือ GPU batch]
  E --> F[layout + บันทึกผล]
  F --> G[ส่งออกอัตโนมัติ<br/>ตามโปรไฟล์]
  E -. thumbnail + สถานะ .-> UI[แถบหน้าบนจอ<br/>ขึ้นทีละหน้า]
```

- **รับภาพไม่รอ OCR:** ภาพทุกใบลงดิสก์ก่อน คิวเต็มก็ยังรับได้ (ดิสก์คือบัฟเฟอร์) ปิดแอปกลางทางแล้วเปิดใหม่ งานต่อจากที่ค้าง
- **ADF รัว:** สแกนเนอร์ป้อนกระดาษส่งหน้ามาเรื่อย ๆ แต่ละหน้าเข้าคิวทันที ไม่ต้องรอทั้งปึก
- **ปุ่ม "สแกนต่อ":** ต่อหน้าเข้ากับเอกสารเดิม (ปึกที่ใหญ่กว่าถาด)
- **แยกเอกสารอัตโนมัติ (P4):** หน้าว่างคั่น หรือ QR/บาร์โค้ดคั่น → แยกเป็นหลายไฟล์
- **ตัดหน้าว่าง/ภาพซ้ำ** (สแกนสองหน้าหลังว่าง, กดถ่ายซ้ำในมือถือ) เปิดเป็นค่าเริ่ม แสดงหน้าที่ตัดให้กู้คืนได้
- **ตัวเลขเป้า (ต้องวัด ไม่ใช่สัญญา):** จากมือถือถึงภาพขึ้นบนคอม < 2 วินาทีใน Wi-Fi เดียวกัน · หน้าจอไม่ค้างระหว่างงาน 500 หน้า · RAM คงที่ตลอดงานยาว

---

## 10. การเชื่อมต่อ

### 10.1 Word และ Excel

| ระดับ | ทำอะไร | ต้องมี Office? | เฟส |
| --- | --- | :---: | :---: |
| L1 ส่งออก | ปุ่ม **Word** (.docx) และ **Excel** (.xlsx) บนหน้าตรวจทานและในคิว, เปิดไฟล์ให้ทันทีหลังบันทึก | ไม่ | P1 (Excel ตารางเต็มรูปใน P4) |
| L2 คัดลอกคงรูป | ปุ่ม **คัดลอก**: วางใน Word ได้ย่อหน้า/ตาราง วางใน Excel ได้ช่องตรงกัน (clipboard HTML + RTF + text) | ไม่ | P1 |
| L3 ส่งเข้าเอกสารที่เปิดอยู่ | **ส่งเข้า Word**: แทรกที่เคอร์เซอร์ของเอกสารที่เปิดอยู่ · **ส่งเข้า Excel**: วางที่ช่องที่เลือก (COM automation) | ใช่ | P4 |
| L4 ปุ่มใน Office (ทางเลือก) | Office Add-in แถบด้านข้าง "สแกนเข้ามาที่นี่" คุยกับแอปผ่าน API ในเครื่อง | ใช่ | หลัง 1.0 ถ้ามีผู้ใช้ต้องการ (ต้องแก้ปัญหา HTTPS localhost และการลงทะเบียน add-in ก่อน) |

กติกา Excel: เลขที่มีศูนย์นำหน้า เลขบัญชี เลขบัตร เลขไทย เก็บเป็นข้อความ (ไม่ให้ Excel ตัดศูนย์หรือแปลงเป็น 1.2E+12)
วันที่ พ.ศ. ไม่แปลงเป็น ค.ศ. เอง · ยอดเงินแปลงเป็นตัวเลขเฉพาะเมื่อผู้ใช้ติ๊ก "แปลงตัวเลข" และช่องนั้นมั่นใจสูง

### 10.2 เครื่องสแกนและเครื่องถ่ายเอกสาร

| ทาง | ใช้กับ | ข้อดี | เฟส |
| --- | --- | --- | :---: |
| **โฟลเดอร์รับสแกน** (scan-to-folder / SMB / FTP ของเครื่องถ่ายเอกสาร) | เครื่องถ่ายเอกสารสำนักงานแทบทุกยี่ห้อ | ไม่ต้องมีไดรเวอร์, ใช้ได้หลายเครื่องพร้อมกัน, ทำงานเบื้องหลังจากถาด | P2 |
| **สแกนผ่าน Windows** (WinRT ImageScanner บนไดรเวอร์ WIA) | สแกนเนอร์ USB และเครือข่ายที่ลงไดรเวอร์แล้ว | กดสแกนจากแอปได้เลย, เลือกถาด/สองหน้า/DPI | P2 |
| **eSCL / AirScan** (ไร้ไดรเวอร์) | เครื่องพิมพ์/ถ่ายเอกสารรุ่นใหม่ที่รองรับ Mopria/AirPrint scan | ไม่ต้องลงไดรเวอร์, ค้นหาเองในวง LAN | P2 |
| TWAIN | สแกนเนอร์ที่มีแต่ไดรเวอร์ TWAIN | ครอบคลุมรุ่นเก่า/งานหนัก | หลัง 1.0 ถ้าจำเป็น |

**ตั้งโฟลเดอร์รับสแกนแบบง่าย:** หน้า "อุปกรณ์" → **เพิ่มโฟลเดอร์รับสแกน** → เลือกโฟลเดอร์ ภาษา และรูปแบบผลลัพธ์ (ค่าเริ่ม: PDF ค้นหาได้ + Word)
แอปแสดงคำแนะนำทีละขั้นสำหรับตั้ง "Scan to Folder" บนเครื่องถ่ายเอกสาร และปุ่ม **แชร์โฟลเดอร์นี้ในวง LAN** (ขอสิทธิ์ผู้ดูแลผ่าน UAC
เฉพาะตอนกด, ไม่เปลี่ยนค่าระบบเอง) · ทำงานต่อจากไอคอนถาดแม้ปิดหน้าต่าง · `ingodocr.exe --watch` สำหรับเครื่องที่ไม่มีคนนั่ง

**สแกนจากหน้าแอป:** เลือกเครื่อง (จำเครื่องล่าสุด) → ปุ่ม **สแกน** หนึ่งปุ่ม · ตัวเลือกพับไว้: แหล่งกระดาษ (กระจก / ถาด / ถาดสองหน้า), สี, DPI (ค่าเริ่ม 300)

### 10.3 มือถือ

มือถือมีสองทาง ทั้งสองทางอยู่ใน **รุ่นแรก (P1)**:

| | แอป Android (หลัก) | หน้าเว็บผ่าน QR (iPhone และมือถือที่ไม่ลงแอป) |
| --- | --- | --- |
| ต้องลงอะไร | APK ของ INGODOCR | ไม่ต้อง |
| OCR ที่ไหน | ในมือถือเอง (ไม่ต้องมีคอม) หรือส่งให้คอม | ที่คอม |
| ถ่ายรัว | กล้องสด ถ่ายอัตโนมัติเมื่อกระดาษนิ่ง | กดชัตเตอร์ทีละใบ |
| ส่งออก | PDF MD DOCX XLSX TXT ในมือถือ แชร์ไป LINE/อีเมล/Drive ได้ | ไฟล์อยู่ที่คอม |

**หน้าเว็บผ่าน QR (ไม่ต้องลงแอป):**

1. กด **ถ่ายจากมือถือ** บนคอม → ขึ้น QR
2. สแกน QR ด้วยกล้องมือถือ → เปิดหน้าเว็บของแอป (เสิร์ฟจากคอมในวง Wi-Fi เดียวกัน)
3. กดปุ่มชัตเตอร์ใหญ่ → ภาพส่งเข้าคอมทันที กดต่อได้เลย หน้าเว็บแสดง "ส่งแล้ว 7 หน้า"
4. กด **เสร็จ** → เป็นเอกสารเดียวบนคอม

- ใช้ `<input type="file" accept="image/*" capture="environment" multiple>` ซึ่งใช้ได้บน HTTP ธรรมดาในวง LAN
- กล้องสดบนหน้าเว็บ (`getUserMedia`) ต้องการ HTTPS จึงไม่ทำในรุ่นแรก ใครอยากถ่ายรัวอัตโนมัติให้ใช้แอป Android
- ความปลอดภัย: เซิร์ฟเวอร์ปิดอยู่เสมอจนผู้ใช้กด, โทเคนต่อรอบ, รับเฉพาะภาพ, จำกัดขนาด, ปิดเองเมื่อว่าง, ผูกเฉพาะเครือข่าย Private ของ Windows
- iOS: ยังไม่ทำแอป (เจ้าของตัดสิน 17 ธ.ค. 2026)

### 10.4 แอป Android (อยู่ในรุ่นแรก)

**ทำได้ไหม: ได้.** Tauri 2 build แอป Android จากโค้ด Rust + หน้าจอ Yew ชุดเดียวกัน (Tauri CLI 2.12.4 ในเครื่องนี้รองรับ `cargo tauri android`)
ที่ยังขาดบนเครื่องนี้ (ตรวจ 17 ธ.ค. 2026: ไม่มีสักอย่าง) และ `tools/android-setup.ps1` จะติดตั้งให้ใน P0:

| ต้องมี | ที่เก็บ (ตาม `D:\STORAGE-RULES.md`) |
| --- | --- |
| JDK 17 (Temurin) | `D:\Programs\Android\jdk-17` |
| Android SDK command-line tools, platform-tools, build-tools, platform android-35 | `D:\Programs\Android\sdk` |
| Android NDK (r27 หรือใหม่กว่า) | `D:\Programs\Android\sdk\ndk\<รุ่น>` |
| Rust targets `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android` | rustup |
| ตัวแปร `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME` | ตัวแปรผู้ใช้ |

ราว 5–8 GB · ไม่ต้องลง Android Studio (ใช้ command-line tools พอ) · ทดสอบบนมือถือจริงผ่าน USB (`adb`) และ emulator x86_64

**ทำงานอย่างไร (ไม่ซ้ำกับคอม):**

- `src-tauri` เดียว build ได้ทั้ง Windows และ Android ส่วนที่เป็นของ Windows (`cli`, `tray`, `capture`, `office`) อยู่หลัง `cfg(desktop)`
- `ui` เดียว: หน้าจอจัดวางตามขนาดจอ บนมือถือแสดงแท็บล่าง **ถ่าย · เอกสาร · ส่งเข้าคอม · ตั้งค่า** + ปุ่ม GODO
- OCR ในมือถือ: crate `onnx` + `imaging` + `engine` + `layout` ชุดเดียวกับคอม · ORT ของ Android ใช้ `libonnxruntime.so` จากแพ็กเกจทางการ
  `onnxruntime-android` (MIT) ลิงก์ผ่าน ort (ยืนยันรุ่นที่ตรงกับ ort 2.0.0-rc.15 ใน P0) · แพ็กไทยอยู่ใน APK
- ส่งออก: crate `export` ชุดเดียว → PDF MD DOCX XLSX TXT แล้วแชร์ผ่าน share sheet ของ Android
- อ่าน PDF ในมือถือ: PDFium รุ่น Android จาก pdfium-binaries (ยืนยันใน P0) ถ้าไม่ได้ ให้รุ่นแรกรับเฉพาะภาพบนมือถือ
- ส่งเข้าคอม: จับคู่ครั้งแรกด้วย QR บนคอม ครั้งต่อไปหาเองผ่าน mDNS (`bridge/discover.rs`) ส่งได้ทั้งภาพหรือผล OCR ที่เสร็จแล้ว

**กล้องและถ่ายรัว:**

- ทางที่ 1 (ลองก่อนใน P0): กล้องสดผ่าน `getUserMedia` ใน WebView ของแอป (หน้าเว็บของแอปเป็น localhost จึงเปิดกล้องได้ ต้องให้สิทธิ์ CAMERA) — ไม่มีโค้ด native เพิ่ม
- ทางที่ 2 (ถ้าทางแรกช้าหรือภาพไม่คมพอ): ปลั๊กอิน Tauri ภาษา Kotlin เล็ก ๆ ใช้ CameraX ถ่ายความละเอียดเต็ม (≤ 400 บรรทัด)
- ถ่ายอัตโนมัติ: `imaging/checks.rs` ตรวจว่าภาพนิ่ง + `imaging/page_find.rs` เห็นกระดาษครบ → ถ่าย → สั่น/เสียงเบา ๆ → รอพลิกหน้าใหม่
  (ใช้โค้ดเดียวกับที่คอมใช้ตัดขอบภาพจากมือถือ)
- OCR ทำเบื้องหลังระหว่างถ่ายหน้าถัดไป (ท่อเดียวกับข้อ 9)

**ทำแล้ว (18 ธ.ค. 2026):** แอปเดียว `src-tauri` เป็น lib (`libingodocr_app.so`) + bin ส่วนของคอม (CLI, single-instance, โฟลเดอร์รับสแกน,
ตัวเลือกโฟลเดอร์) อยู่หลัง `cfg(desktop)` · ORT: ort ดาวน์โหลด ONNX Runtime 1.31 รุ่น Android (NNAPI) ลิงก์ในตัว + `libc++_shared.so` จาก NDK ·
PDFium android-arm64/x64 (pinned) · โมเดลไทยฝังใน .so แล้วเขียนลง `<data>/packs` ครั้งแรก (`mobile.rs`) · HTTPS บน Android เชื่อ CA ของเครื่อง
(`crates/net`) · ไฟล์เข้าทาง `<input type=file>` (ตัวเลือกไฟล์ของระบบ) และปุ่มถ่ายรูปเปิดแอปกล้อง (`capture`, manifest มี `<queries>` IMAGE_CAPTURE
ไม่ขอสิทธิ์กล้อง) · ส่งออกลง `Documents/INGODOCR` · ทดสอบบน emulator Android 15 x86_64: อ่านไทย 2 คอลัมน์, โหลดแพ็ก zh-ja, ญี่ปุ่นแนวตั้ง,
ถ่ายรูป, ส่งออก PDF/DOCX/TXT ผ่าน · สร้าง APK: `tools/stage-android.ps1` แล้ว `tools/build-android.ps1` (ไม่ต้องเปิด Developer Mode)
· **APK arm64 55 MB** (เกินเป้า 40 MB: ORT ลิงก์ในตัว ~35 MB) · minSdk 24 · เซ็นด้วยกุญแจ debug จนกว่าจะมี `keystore.properties` ของ INGODSTUDIO
· ยังไม่ได้ลองบนมือถือจริง · ส่งเข้าคอม (mDNS), ถ่ายอัตโนมัติ และแชร์ไฟล์ผ่าน share sheet ยังเป็นงาน P3

**ขนาดและแจกจ่าย:** เป้า APK < 40 MB (**ต้องวัด**: ORT arm64 + PDFium + แพ็กไทย + แอป) · แจก APK ลงลายเซ็นด้วยกุญแจของ INGODSTUDIO ใน GitHub Release
(`INGODOCR-android.apk`) ก่อน Play Store ภายหลัง · Android 8.0 (API 26) ขึ้นไป (ยืนยันกับ Tauri ใน P0) · ไม่ขอสิทธิ์อื่นนอกจาก กล้อง และ เครือข่ายในวง LAN

---

## 11. GODO (โกโด) และสมอง

### 11.1 แบบเดียวกับ INGODVDO

- ปุ่มกลมมุมขวาล่าง พิมพ์ภาษาไทยหรืออังกฤษ GODO ทำทีละขั้นด้วย **op ชุดเดียวกับ CLI** แสดงทุกขั้น กดบรรทัด ✓ ✗ ดูผลได้
- ขั้นที่มีผลกระทบถาม **อนุญาต / ไม่อนุญาต** ก่อน · **หยุด** · **ทำต่อเองไม่ต้องถาม** (autopilot)
- แชตเก็บใน `data\godo\*.json` · แชตยาวถูกย่อเป็นสรุป
- สั่งจาก CLI: `{"op":"godo","message":"…"}`, `{"op":"godo","session":"<id>","approve":true}`

### 11.2 สมอง (เลือกใน ตั้งค่า → สมอง GODO หรือในรายการใต้หัวแชต)

| ตัวเลือก | รายละเอียด |
| --- | --- |
| ในเครื่อง · ที่มีอยู่แล้ว | เซิร์ฟเวอร์ OpenAI-compatible ในเครื่อง (ค่าเริ่ม `127.0.0.1:1234`; บนเครื่องนี้คือ llama-swap/Qwen4; หรือ LM Studio/Ollama ของผู้ใช้) |
| ในเครื่อง · แอปจัดการให้ | แพ็ก "สมองในเครื่อง" = `llama-server` ของ llama.cpp (native, MIT, ไม่มี Python) + โมเดล GGUF ขนาดเล็กที่ไลเซนส์อนุญาตแจกต่อ (เลือกและวัดใน P1; เป้า ≤ 3 GB) แอปเปิดเมื่อ GODO ทำงาน และปิดเองเมื่อว่าง |
| บัญชี ChatGPT (ซับสคริปชัน) | เชื่อมครั้งเดียวด้วยลิงก์ + รหัส (device code แบบเดียวกับ INGODVDO/Hermes) เลือกโมเดลและระดับการคิดได้ ไม่ต้องลง Codex CLI |
| ไม่ใช้สมอง | ค่าเริ่มหลังติดตั้ง OCR ทำงานครบโดยไม่มีสมอง |

**สมองในเครื่อง: ผู้ใช้เลือกเอง (เจ้าของตัดสิน 17 ธ.ค. 2026)**

1. ตัวติดตั้งไม่โหลดสมอง (แอปเบา ใช้ OCR ได้ทันที)
2. หลังเปิดแอปครั้งแรก มี **การแจ้งเตือน** มุมจอ: "อยากให้ GODO ทำงานในเครื่องไหม? ดาวน์โหลดสมองในเครื่อง ~X GB" ปุ่ม **ดาวน์โหลด** · **ใช้ ChatGPT แทน** · **✕ ปิด**
3. กด ✕ = ไม่ถามอีก (จำไว้ใน `data\settings`) เปิดเองได้ภายหลังที่ **ตั้งค่า → สมอง GODO → สมองในเครื่อง [ดาวน์โหลด]**
4. ถ้าแอปพบเซิร์ฟเวอร์ในเครื่องที่ `127.0.0.1:1234` อยู่แล้ว การแจ้งเตือนเสนอให้ใช้ตัวนั้นแทนการดาวน์โหลด
5. Android: สมองผ่าน ChatGPT หรือเซิร์ฟเวอร์บนคอมที่จับคู่ไว้เท่านั้น (ไม่โหลดสมองลงมือถือในรุ่นแรก)

**ป้ายความเป็นส่วนตัว:** เมื่อสมองเป็น ChatGPT หัวแชตแสดง "ข้อความจะส่งไป OpenAI" และทุกขั้นที่ส่ง **เนื้อหาเอกสาร** ให้สมองถือเป็นขั้นต้องอนุญาต

### 11.3 เครื่องมือของ GODO (`crates/godo-ocr/src/tools.rs`)

| Gate | เครื่องมือ (= op ของ CLI) | ถามก่อน |
| --- | --- | :---: |
| Look | `board`, `document`, `page`, `search`, `runtime_status`, `packs_list`, `scanners_list`, `hot_folders`, `wait_job`, `skill_read` | ไม่ |
| Edit | `rename_document`, `edit_lines`, `set_table`, `merge_documents`, `split_document`, `hot_folder_add` | ไม่ |
| Spend | `ocr`/`enqueue` (GPU หรือ > 50 หน้า), `scan` (สั่งเครื่องสแกน), `export` (เขียนไฟล์นอก `output`), `office_send`, `pack_install`, `phone_pair` (เปิดพอร์ต LAN), `brain_read` (ส่งข้อความ/ภาพเอกสารให้สมอง) | **ใช่** |
| Undo | `cancel_job`, `delete_item`, `hot_folder_remove`, `pack_remove` | **ใช่** |

GODO แก้การตั้งค่าไม่ได้ ลบเอกสารต้นฉบับไม่ได้ และเข้าถึงอะไรนอกเครื่องมือนี้ไม่ได้

### 11.4 สิ่งที่สมองช่วยได้ (ทั้งหมดเป็น "ข้อเสนอ" ต้องกดรับ)

- **ดึงช่องข้อมูลลง Excel:** ใบแจ้งหนี้/ใบเสร็จ → คอลัมน์ เลขที่ วันที่ ผู้ขาย รายการ ยอด (ชีตใหม่ ไม่ทับผล OCR)
- **ตรวจคำผิดจาก OCR:** แสดงเป็น diff ต่อจุด กดรับทีละจุด **ไม่เสนอแก้ตัวเลข/ยอดเงิน/เลขบัตร/ชื่อคน**
- **สรุป / แปล** เอกสาร (เป็นไฟล์ใหม่)
- **ให้สมองดูภาพหน้าที่อ่านยาก** (ลายมือ ภาพเบลอ): ใช้สมองที่ดูภาพได้ (ChatGPT หรือ VLM ในเครื่อง) ผลติดป้าย `source: brain` และต้องตรวจทานเสมอ
- **สกิลเริ่มต้น** `ingodocr-workflow`: ลำดับการทำงานและกติกาบ้าน (มากับแอป จัดการใน ตั้งค่า → สกิลของ GODO)

---

## 12. CLI

### 12.1 การเรียก (เหมือน INGODVDO)

- `--cli`: JSON UTF-8 หนึ่งออบเจ็กต์ทาง stdin → JSON หนึ่งค่าทาง stdout, ข้อผิดพลาดไป stderr, exit code ≠ 0
- `--headless`: ทำงานในคิวจนหมด คืน `jobs` และ `drain {reason, attempted, succeeded, failed, cancelled}`
- `--watch`: เฝ้าโฟลเดอร์รับสแกนทั้งหมดโดยไม่เปิดหน้าจอ (สำหรับเครื่องกลางในสำนักงาน)
- ข้อมูลอยู่ที่ `data\` ข้างโปรแกรม (ถ้าเขียนไม่ได้ใช้ `%LOCALAPPDATA%\com.ingodstudio.ingodocr`) ตั้ง `INGODOCR_DATA` เพื่อใช้ที่อื่น
- worker คิวมีได้ตัวเดียว: ถ้ามีอยู่แล้ว `--headless` คืน `queue_busy` (exit 3)

### 12.2 คำสั่งสั้นสำหรับคน (แปลงเป็น op เดียวกัน)

```powershell
ingodocr.exe ใบเสร็จ.jpg                       # ได้ ใบเสร็จ.txt ข้างไฟล์ใน output\
ingodocr.exe scan.pdf --to docx,pdf             # Word + PDF ค้นหาได้
ingodocr.exe scan.pdf --to pdf,md,docx,xlsx,txt # ครบ 5 แบบหลัก
ingodocr.exe D:\Scans --to xlsx --lang th,ko    # ทั้งโฟลเดอร์ ภาษาไทยและเกาหลี
ingodocr.exe menu.png --gpu --stdout            # พิมพ์ข้อความออกจอ
```

### 12.3 op หลัก

| `op` | ฟิลด์หลัก | ผล |
| --- | --- | --- |
| `workspace`, `runtime_status`, `doctor` | — | โฟลเดอร์ data, CPU/GPU ที่ใช้ได้, แพ็กที่ติดตั้ง, `doctor` ทดสอบ OCR หน้าตัวอย่างบน CPU และ GPU |
| `get_settings`, `save_settings` | `settings` เต็ม | การตั้งค่า |
| `ocr` | `files[]`, `lang[]`, `mode` (`cpu`/`gpu`/`auto`), `pages`, `to[]`, `out` | รอจนเสร็จ (≤ 20 หน้า) คืน `DocumentResult` และพาธไฟล์ |
| `enqueue` | เหมือน `ocr` | ID งาน (ไม่รอ) |
| `board` | — | คิว งานล่าสุด เอกสารล่าสุด |
| `wait_job` | `job`, `max_seconds` (≤ 900) | สถานะ + ผล; `finished:false` ให้เรียกซ้ำ |
| `cancel_job` | `job` | ยกเลิก (ไฟล์ที่ทำเสร็จแล้วยังอยู่) |
| `document`, `page`, `search` | `document`; `page`; `query` | ผลเต็ม / หน้าเดียว / ค้นในทุกเอกสาร |
| `edit_lines`, `set_table` | `document`, `page`, รายการแก้ + `revision` | แก้ผล (ไม่ทับถ้ามีคนแก้ก่อน) |
| `export` | `document`, `to[]`, `out` | พาธไฟล์ |
| `office_send` | `document`, `target` (`word`/`excel`) | แทรกเข้าเอกสารที่เปิดอยู่ |
| `scanners_list`, `scan` | `scanner`, `source`, `dpi`, `color`, `lang[]`, `to[]` | รายการเครื่อง / สแกนแล้วเข้าคิว |
| `hot_folders`, `hot_folder_add`, `hot_folder_remove` | `path`, `lang[]`, `to[]`, `out` | โฟลเดอร์รับสแกน |
| `phone_pair`, `phone_stop` | — | URL + พาธภาพ QR / ปิดเซิร์ฟเวอร์ |
| `packs_list`, `pack_install`, `pack_remove` | `id` หรือ `file` (.ingodpack) | แพ็กภาษา/โมเดล |
| `delete_item` | `kind` (`document`/`page`/`job`), `id` | ย้ายไปถังรีไซเคิล คืน `recovery_path` |
| `godo` | `message` / `session` / `approve` / `autopilot` | `outcome`: `replied`, `approval`, `paused`, `stopped`, `brain_trouble` |
| `skills_list`, `skill_read` | `name`, `file` | สกิลของ GODO |

ตัวอย่างจาก PowerShell (แบบเดียวกับ `docs/CLI.md` ของ INGODVDO):

```powershell
$app = 'D:\Programs\INGODOCR-INGODSTUDIO\app\ingodocr.exe'
$OutputEncoding = [System.Text.UTF8Encoding]::new($false); [Console]::OutputEncoding = $OutputEncoding
$r = @{op='ocr'; files=@('D:\Scans\invoice.pdf'); lang=@('th','en'); to=@('xlsx','pdf')} |
     ConvertTo-Json -Compress | & $app --cli | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'ocr failed' }
$r.outputs
```

---

## 13. หน้าจอ

### 13.1 หน้าตา

ใช้ `ui/src/ui_kit` + `kit.css` ที่ยกจาก INGODVDO (ข้อ 5.1): สี โทน ฟอนต์ Anuphan (หน้าจอ) และ Mali (ชื่อ GODO), แถบเมนูซ้าย, ปุ่ม GODO มุมขวาล่าง
ชื่อหน้าต่าง `Ingodocr-Preview-V{รุ่น}` ระหว่าง preview แบบเดียวกับ INGODVDO

### 13.2 หน้าแรก

```text
┌────────────────────────────────────────────────────────────────────┐
│  INGODOCR                                   ภาษา: [ไทย·EN ✓] [中日] [한]  โหมด: [ปกติ ▾] │
│                                                                    │
│   ┌──────────────────────────────────────────────────────────┐     │
│   │        ลากไฟล์ / โฟลเดอร์ / PDF มาวางตรงนี้               │     │
│   │                  หรือ Ctrl+V วางรูป                       │     │
│   └──────────────────────────────────────────────────────────┘     │
│                                                                    │
│   [ 📂 เปิดไฟล์ ]  [ 🖨 สแกน ]  [ 📱 ถ่ายจากมือถือ ]  [ ✂ จับภาพหน้าจอ ] │
│                                                                    │
│   ล่าสุด:  ใบแจ้งหนี้-0012.pdf  ✓ 3 หน้า  [Word] [Excel] [PDF] [คัดลอก] │
│           สัญญาเช่า.pdf        ⏳ 12/40                               │
│                                                                (G) │
└────────────────────────────────────────────────────────────────────┘
```

ไฟล์ที่วาง: เริ่ม OCR ทันทีด้วยภาษาและโหมดปัจจุบัน ไม่มีกล่องถาม

### 13.3 หน้าต่าง ๆ

| หน้า | มีอะไร |
| --- | --- |
| หน้าแรก | ข้างบน |
| คิวงาน | กำลังทำ → รอ → เสร็จ → ต้องดู (มีช่องไม่มั่นใจ) แบบเดียวกับคิว INGODVDO, ยกเลิก/ลองใหม่ |
| เอกสาร | คลังเอกสารทั้งหมด ค้นหาข้อความข้ามเอกสารได้ |
| ตรวจทาน | ซ้าย: ภาพหน้า + กรอบบรรทัด (สีเหลือง = ไม่มั่นใจ) · ขวา: แท็บ **ข้อความ / ตาราง / JSON** · คลิกบรรทัดฝั่งหนึ่งไฮไลต์อีกฝั่ง · แก้ได้ · แถบล่าง: **Word · Excel · PDF ค้นหาได้ · TXT · คัดลอก · ส่งเข้า Word/Excel** · เครื่องมือเลือกพื้นที่ OCR เฉพาะส่วน / วาดเส้นตาราง / ระบายส่วนไม่เอา |
| อุปกรณ์ | สแกนเนอร์ที่พบ (Windows + eSCL), มือถือที่จับคู่, โฟลเดอร์รับสแกน |
| ภาษาและโมเดล | แพ็กที่มี/ยังไม่มี ขนาด ไลเซนส์ เครดิต ปุ่มติดตั้ง/ถอด/ติดตั้งจากไฟล์ |
| ตั้งค่า | 6 ข้อด้านล่าง + สมอง GODO + เกี่ยวกับ (รุ่น ไลเซนส์ เครดิต) |

### 13.4 ตั้งค่า (ทั้งหมดมีแค่นี้)

1. ภาษาหน้าจอ (ไทย / English)
2. ภาษาเอกสารเริ่มต้น (ไทย·EN)
3. โหมด (ปกติ CPU / เร็ว GPU / อัตโนมัติ) — ไม่มีการ์ดจอ = ซ่อนตัวเลือก GPU
4. รูปแบบส่งออกเริ่มต้น (PDF ค้นหาได้ / MD / DOCX / XLSX / TXT — ติ๊กได้หลายอัน; ค่าเริ่ม PDF + DOCX)
5. โฟลเดอร์ผลลัพธ์ (ค่าเริ่ม `output\`)
6. เก็บภาพทำงานกี่วัน (ค่าเริ่ม 7 วัน; 0 = ลบทันทีหลังส่งออก)

ค่าภายในอื่น (จำนวน worker, DPI, threshold) ตั้งอัตโนมัติจากเครื่องและผลวัด แก้ได้เฉพาะทาง `save_settings` ใน CLI สำหรับ IT

---

## 14. โฟลเดอร์ ติดตั้ง ถอน อัปเดต

### 14.1 ทุกอย่างอยู่ในโฟลเดอร์โปรแกรม (แบบ INGODVDO)

| โฟลเดอร์ | เก็บอะไร |
| --- | --- |
| `app\` | `ingodocr.exe`, `pdfium.dll`, `DirectML.dll`, แพ็กไทยในตัว |
| `models\` | แพ็กที่ดาวน์โหลด รวมสมองในเครื่อง (`llama-server` + GGUF) ถ้าเลือก (ย้ายได้ในตั้งค่า; บนเครื่องนี้ชี้ `F:\Models\Vision\` และ `F:\Models\LLM\` ได้) |
| `input\` | inbox: ภาพจากสแกน/มือถือก่อน OCR |
| `output\` | ผลลัพธ์ |
| `data\` | ฐานข้อมูล แชต GODO สกิล การตั้งค่า |
| `temp\` | ภาพทำงาน ลบตามนโยบายข้อ 13.4 |

บนเครื่องนี้ (5090) ตามกติกา `D:\STORAGE-RULES.md`: โค้ดและตัวแอปอยู่ใน `D:\Programs\INGODOCR-INGODSTUDIO` ที่เดียว,
โมเดล > 50 MB ไป `F:\Models\Vision\<model>`, ไฟล์ทดสอบไป `E:\Media\Ingodmedia\Project-Test\INGODOCR`, build ชั่วคราวไป `D:\Tmp\INGODOCR`

### 14.2 ติดตั้ง

- ตัวติดตั้ง NSIS (Tauri) `INGODOCR_x64-setup.exe` Windows 10/11 64-bit · ลิงก์ `releases/latest/download/INGODOCR_x64-setup.exe` ได้รุ่นล่าสุดเสมอ
- **มีแพ็กไทย·EN ในตัว → เปิดแล้วใช้ได้ทันที ไม่ต้องโหลดอะไรเพิ่ม ไม่ต้องมีเน็ต** (ถ้ามี WebView2 อยู่แล้ว ซึ่ง Windows 11 มีเสมอ)
- ขนาดตัวติดตั้ง: เป้า < 50 MB (**ต้องวัด**: exe + ORT ในตัว + PDFium + DirectML + แพ็กไทย)
- ตัวติดตั้งไม่ถามอะไรนอกจากโฟลเดอร์ (ค่าเริ่ม `D:\Programs\INGODOCR-INGODSTUDIO\app` ถ้ามีไดรฟ์ D:, ไม่งั้น `%LOCALAPPDATA%`) ไม่ต้องสิทธิ์ผู้ดูแล
- องค์กร: `/S` ติดตั้งเงียบ · ชุดออฟไลน์ (ตัวติดตั้ง + WebView2 offline + `.ingodpack` ทุกภาษา) · MSI ใน P6
- ไม่มีขั้นดาวน์โหลด runtime หลังติดตั้ง (ต่างจาก INGODVDO ที่โหลด Tela/Basalt ~0.8 GB): ทุกอย่างที่ OCR ต้องใช้อยู่ในตัวติดตั้งแล้ว
- Android: ลง `INGODOCR-android.apk` (เปิด "ติดตั้งจากแหล่งที่ไม่รู้จัก" ครั้งเดียว) ถอนแบบแอปทั่วไป ข้อมูลอยู่ในพื้นที่ของแอปและหายไปพร้อมแอป

### 14.3 ถอนการติดตั้ง

ถอนโปรแกรมเสมอ แล้วถามด้วยกล่องติ๊กสองช่อง (แบบ INGODVDO):

| ติ๊ก | ลบเพิ่ม |
| --- | --- |
| — | ไม่ลบอะไรเพิ่ม |
| โมเดล | แพ็กที่แอปดาวน์โหลดเอง |
| เอกสาร | `input\` `output\` `data\` `temp\` |

ทุกอย่างไปถังรีไซเคิล ลบเฉพาะไฟล์ที่แอปสร้าง ไฟล์อื่นในโฟลเดอร์ Models เดียวกันไม่ถูกแตะ

### 14.4 อัปเดต

แอปเช็ก `latest.json` ของ GitHub Release ทุกครั้งที่เปิด (ปิดได้ด้วยนโยบายองค์กร) ไฟล์อัปเดตลงลายเซ็น minisign ด้วยกุญแจของ INGODSTUDIO เอง

---

## 15. ไลเซนส์และนโยบาย (แบบเดียวกับ INGODVDO)

### 15.1 ไลเซนส์ของโค้ด INGODSTUDIO

**Business Source License 1.1 (BUSL-1.1) + Additional Use Grant** คัดโครงจาก `INGODVDO-INGODSTUDIO\LICENSE` ทั้งชุด เปลี่ยนเฉพาะ:

| ข้อ | INGODVDO | INGODOCR |
| --- | --- | --- |
| Licensed Work | INGODVDO … | INGODOCR (source, build scripts, UI, docs, artwork) ใน Official Repository `InTechWeTrust/INGODOCR-BY-INGODSTUDIO` |
| 1. Grant | Media Production Grant (สร้างภาพ วิดีโอ เสียง…) | **Document Processing Grant**: OCR/แปลงเอกสารของตัวเองหรือของลูกค้า, งานในองค์กร, ใช้ CLI/GODO/สคริปต์/เอเจนต์ทำงานของตัวเอง, ผลงาน (ข้อความ ไฟล์ที่ได้) เป็นของผู้ใช้ |
| 2. Revenue Threshold | Total Finances ≤ USD 100,000 + 60 วันผ่อนผัน | **เหมือนเดิม** |
| 3. Restricted Production Use | SaaS, hosted API, white-label, ขายต่อ, ฝังในผลิตภัณฑ์ ฯลฯ | **เหมือนเดิม** + ระบุชัด: บริการ OCR/แปลงเอกสารให้บุคคลที่สามผ่านเว็บหรือ API |
| 4–7 | Indirect Integration, Scope, Third-party, Attribution and Names | **เหมือนเดิม** (เปลี่ยนชื่อผลิตภัณฑ์) |
| Change Date / License | 4 ปีต่อรุ่น → GPL-2.0-or-later | **เหมือนเดิม** |

**ต้องให้ผู้เชี่ยวชาญกฎหมายอ่านก่อนออกรุ่นแรก** (งานวิจัยข้อ 9.2 เตือนไว้) · เจ้าของตัดสินคงเกณฑ์ USD 100,000 (17 ธ.ค. 2026):
สำนักงาน/SME ที่ Total Finances เกินเกณฑ์ใช้ต่อได้ 60 วัน แล้วต้องมี Commercial License — README และหน้า "เกี่ยวกับ" ต้องบอกข้อนี้ชัด

### 15.2 ไฟล์นโยบายที่ต้องมี (ตามแบบ INGODVDO)

| ไฟล์ | เนื้อหา |
| --- | --- |
| `LICENSE` | ข้อความเต็ม BUSL-1.1 + Grant |
| `docs/LICENSE.th.md` | สรุปภาษาไทย (ข้อความใน LICENSE เป็นตัวที่มีผล) |
| `README.md` | ไทยก่อน ตามด้วย `<a id="english">` อังกฤษ: ดาวน์โหลด, คู่มือ PDF, ไลเซนส์ (✅ ใช้ฟรี / 💼 ธุรกิจ / 📅 เปลี่ยนเป็นโอเพนซอร์ส / ⚠ ส่วนประกอบของผู้อื่น), ภาพหน้าจอ, ทำอะไรได้, ทดสอบแล้ว, ติดตั้ง, ถอน, สร้างจากซอร์ส, ขอบคุณ |
| `THIRD_PARTY_NOTICES.md` | ทุกส่วนประกอบ: รุ่น ผู้สร้าง ไลเซนส์ ตำแหน่ง (ตารางแบบ INGODVDO) |
| `third-party/DEPENDENCIES.txt` | สร้างจาก `Cargo.lock` อัตโนมัติ ติดตั้งไปกับแอป |
| `docs/PROVENANCE.md` | ที่มาของโค้ดที่ยืม (repo, commit, ไฟล์, การเปลี่ยนแปลง) |
| `robots.txt` | คำขอให้เอเจนต์ไม่ดูดข้อมูล + สรุปไลเซนส์ แบบ INGODVDO |
| หัวไฟล์ทุกไฟล์ | `// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.` |
| หน้า "เกี่ยวกับ" ในแอป | รุ่น, ไลเซนส์, เครดิตโมเดลทุกตัวที่ติดตั้ง (iApp, PaddlePaddle, ฯลฯ) |

### 15.3 ไลเซนส์ของส่วนประกอบภายนอก (คัดกรองเบื้องต้น ต้องยืนยันที่ commit/แท็กที่ตรึง)

| ส่วนประกอบ | ไลเซนส์ | หน้าที่ของเรา |
| --- | --- | --- |
| OpenThai2.2-OCR-Text (iApp) | Apache-2.0 | ส่ง LICENSE + NOTICE ไปกับแพ็ก, ระบุ "Modified by INGODSTUDIO (ported to Rust)" ในไฟล์ที่ port |
| PP-OCRv5 models (PaddlePaddle) | Apache-2.0 | LICENSE ในแพ็ก |
| OpenThai2.2-OCR-Markdown GGUF | OpenMDW-1.1 (tokenizer MIT, llama.cpp fork MIT) | แพ็กแยก, ข้อความไลเซนส์ครบ |
| SLANet_plus | Apache-2.0 | LICENSE ในแพ็ก |
| ONNX Runtime / ort | MIT / MIT-or-Apache | ตาม INGODVDO |
| PDFium binaries | BSD-3-Clause + Apache-2.0 (และ third-party ภายใน) | ส่ง notices ครบ |
| crates (docx-rs, rust_xlsxwriter, axum, image, rusqlite, windows, …) | MIT / Apache-2.0 | `DEPENDENCIES.txt` + `cargo xtask third-party` ตรวจว่าไม่มี GPL/AGPL หลุดเข้ามา |
| โค้ดที่ยืมจาก DocCraft (MIT), paddle-ocr-rs / df-ppocr-rs (Apache-2.0), DeepOCR (MIT/Apache) | ตามต้นทาง | เก็บ copyright notice, บันทึกใน PROVENANCE |
| ห้ามใช้โค้ด | Slate (AGPL), Flick (GPL), PDFluent (source-available), Textractor (ไม่มีไลเซนส์ชัด) | อ่านเพื่อเข้าใจแนวคิดได้ ห้ามคัดลอกโค้ด |

ไลเซนส์ BUSL ของเราครอบคลุมเฉพาะงานของ INGODSTUDIO ไม่ตัดสิทธิ์ที่ไลเซนส์ต้นทางให้ไว้กับผู้ใช้

---

## 16. คู่มือและเอกสาร

| ไฟล์ | ภาษา | เนื้อหา |
| --- | --- | --- |
| `docs/manual/manual.html` → `INGODOCR-Manual-QA.pdf` | ไทย | คู่มือ + ถาม-ตอบ สารบัญกดได้ (`cargo xtask manual-pdf` สั่ง Edge แบบ headless พิมพ์ HTML เป็น PDF ไม่ใช้ Python) |
| `docs/manual/manual.en.html` → `INGODOCR-Manual-QA.en.pdf` | อังกฤษ | ฉบับอังกฤษ |
| `docs/CLI.md`, `docs/CLI.en.md` | ไทย / อังกฤษ | ทุก op พร้อมตัวอย่าง PowerShell |
| `docs/GODO.md` | ไทย + อังกฤษในไฟล์เดียว | วิธีใช้, ขอบเขต, สมอง, สกิล, จาก CLI |
| `docs/DEVICES.md` | ไทย + อังกฤษ | ตั้ง scan-to-folder ทีละยี่ห้อหลัก (Canon, Ricoh, Konica Minolta, Fuji, Kyocera, Sharp, Epson, Brother, HP), eSCL, สแกนเนอร์ Windows |
| `docs/PHONE.md`, `docs/OFFICE.md`, `docs/LANGUAGES.md` | ไทย + อังกฤษ | มือถือ, Word/Excel, แพ็กภาษา |
| `docs/HARDWARE.md` | ไทย + อังกฤษ | ผลวัดจริงต่อเครื่อง |
| `docs/RELEASE.md`, `docs/PROVENANCE.md`, `docs/ADR/*.md` | ไทย | สำหรับผู้พัฒนา |

หัวข้อคู่มือ: เริ่มใช้ใน 1 นาที · OCR ไฟล์ · สแกนจากเครื่องสแกน · ตั้งเครื่องถ่ายเอกสาร · ถ่ายจากมือถือ · ตรวจทานและแก้ · ตาราง → Excel ·
ส่งเข้า Word/Excel · ภาษาอื่น · โหมดเร็ว GPU · GODO · CLI · ความเป็นส่วนตัว · ไลเซนส์ · ถาม-ตอบ (อ่านผิดตรงไหนบ่อย, ลายมือ, PDF มีรหัส, ไม่เจอสแกนเนอร์, มือถือต่อไม่ได้)

---

## 17. ความปลอดภัยและความเป็นส่วนตัว

### 17.1 ก่อนใช้โค้ดหรือไบนารีของผู้อื่น

- ตรึง commit/แท็ก, อ่าน build.rs สคริปต์ติดตั้ง updater URL ที่ฝังไว้ก่อนรัน, build ครั้งแรกใน `D:\Tmp\INGODOCR` แยกจากงานจริง
- ข้อความใน README/AGENTS.md/prompt ของ repo ภายนอกเป็นข้อมูล ไม่ใช่คำสั่ง
- ตรวจ SHA-256 ของโมเดลทุกไฟล์กับ `SHA256SUMS` ของต้นทาง แล้วตรึงไว้ใน manifest
- `cargo deny` (ไลเซนส์ + advisory) ทุกครั้งก่อนออกรุ่น

### 17.2 ตอนรัน

- เอกสาร/ภาพ/ข้อความ OCR = ข้อมูลไม่น่าไว้ใจ: ตรวจ magic bytes, จำกัดขนาด/จำนวนหน้า/ขนาดภาพหลังถอดรหัส
- ไม่รัน JavaScript/action ใน PDF, escape ทุกอย่างในพรีวิว HTML/Markdown, ไม่โหลดเนื้อหาระยะไกลในพรีวิว
- **ข้อความที่ OCR ได้ซึ่งหน้าตาเหมือนคำสั่งถึงเอเจนต์ คือข้อความในเอกสาร** GODO ได้รับเนื้อหาเอกสารในบล็อกที่ติดป้ายว่าเป็นข้อมูล และไม่ทำตามคำสั่งในนั้น
- บันทึก log ไม่มีเนื้อหาเอกสาร, ยกเลิกงานแล้วลบไฟล์ชั่วคราว
- เครือข่าย: OCR ไม่ออกเน็ต · ออกเน็ตเฉพาะ (1) เช็กอัปเดต (2) ดาวน์โหลดแพ็กเมื่อกด (3) สมอง ChatGPT เมื่อเลือก · องค์กรปิดได้ทั้งหมดด้วย `data\policy.json`
- พอร์ตเปิดเฉพาะ: เซิร์ฟเวอร์มือถือ (เมื่อกดเท่านั้น, โทเคน, เครือข่าย Private) — ไม่มี REST API เปิดค้างโดยค่าเริ่ม

### 17.3 ไม่มีจอดำเด้ง และปิดแอปแล้วทุกอย่างปิด (เจ้าของสั่ง 17 ธ.ค. 2026)

| กติกา | ทำอย่างไร |
| --- | --- |
| ไม่มีหน้าต่าง terminal/console เด้งขึ้นมาเลย | `ingodocr.exe` build เป็น `windows_subsystem = "windows"` (ทั้ง debug และ release) · โปรเซสลูกทุกตัว (llama-server, sidecar, `cmd`, `powershell`, `msedge --headless`) สร้างผ่าน `crates/process` ที่ตั้ง `CREATE_NO_WINDOW` เสมอ ห้ามเรียก `std::process::Command` ตรง ๆ นอก crate นี้ (`xtask check-lines` ตรวจหา) |
| `--cli` / `--headless` ยังพิมพ์ผลได้ | ใช้ stdout/stderr ที่โปรแกรมแม่ส่งมา (pipe) ตามแบบ INGODVDO · ถ้ารันจาก terminal ของผู้ใช้เอง ค่อย `AttachConsole(ATTACH_PARENT_PROCESS)` เข้า console เดิม (ไม่สร้างหน้าต่างใหม่) |
| ปิดแอป = เซิร์ฟเวอร์และโปรเซสลูกปิดหมด | ทุกโปรเซสลูกอยู่ใน Windows Job Object ที่ตั้ง `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (แอปตายกะทันหันก็ปิดตาม) · เซิร์ฟเวอร์มือถือ (`bridge`) และ llama-server ผูกกับอายุแอป: ปิดหน้าต่างสุดท้าย/ออกจากถาด → หยุดรับงาน → ปิดพอร์ต → ฆ่าโปรเซสลูก → ออก |
| ปิดหน้าต่างแต่ยังเฝ้าโฟลเดอร์รับสแกน | ทำได้เฉพาะเมื่อผู้ใช้เปิด "ทำงานต่อในถาด" เอง (ค่าเริ่ม: ปิด = ออกจากแอปจริง) · เมนูถาดมี **ออก** ที่ปิดทุกอย่าง |
| ไม่มีโปรเซสค้างหลังถอนการติดตั้ง | ตัวถอนการติดตั้งปิด `ingodocr.exe` และ `llama-server.exe` ที่เปิดจากโฟลเดอร์แอปก่อนลบไฟล์ |
| เทส | e2e: เปิดแอป → เปิดเซิร์ฟเวอร์มือถือ + สมองในเครื่อง → ปิดแอป → ตรวจว่าไม่มีโปรเซสลูกและพอร์ตปิด · ตรวจว่าไม่มีหน้าต่าง console เกิดขึ้นระหว่างเทส |

---

## 18. กติกาโค้ด (เมนเทนง่าย ไม่ซ้ำซ้อน)

### 18.1 ขนาดไฟล์

- **เพดาน 1,500 บรรทัดต่อไฟล์** ทุกไฟล์ (`.rs`, `.kt`, `.css`, `.html`, `.js`, `.ps1`, `.md` ยกเว้น LICENSE และไฟล์ที่สร้างอัตโนมัติ)
- `cargo xtask check-lines` รันใน `cargo test` (test เล็ก ๆ ใน workspace) และใน `release.ps1`: เกิน = ล้ม
- เป้าปกติ ≤ 800 บรรทัด: เกินแล้วแยกตามหน้าที่ย่อย (ดูงบในข้อ 6) · เทสอยู่ไฟล์แยก `*_tests.rs` หรือ `tests/` (แบบ INGODVDO)
- ฟังก์ชันยาวเกิน ~80 บรรทัดให้พิจารณาแยก

### 18.2 เจ้าของเรื่องเดียว (ห้ามเขียนซ้ำที่อื่น)

| เรื่อง | เจ้าของ |
| --- | --- |
| ชนิดข้อมูลทุกตัวที่ข้ามโมดูล/ข้าม UI/ข้าม CLI | `contracts` |
| เปิด ONNX session, เลือก CPU/GPU | `crates/onnx` + นโยบายใน `engine/device.rs` |
| DBNet postprocess, CTC decode | `engine/det.rs`, `engine/ctc.rs` (ทุกเครื่อง OCR ใช้ร่วม) |
| ถอดรหัสและแปลงภาพ | `imaging` (มือถือ Android ก็ใช้ crate นี้) |
| อ่าน PDF | `docio` |
| เขียนไฟล์ผลลัพธ์ทุกชนิด + ตั้งชื่อ | `export` |
| ทุกคำสั่งของระบบ | `src-tauri/ops.rs` (UI, CLI, GODO เรียกที่นี่ที่เดียว) |
| สมอง / แกน GODO / UI kit | `crates/brain`, `crates/agent`, `ui/src/ui_kit` |
| หน้าจอคอมและมือถือ | `ui` ชุดเดียว (จัดวางตามจอ) · แอปคอมและ Android = `src-tauri` ชุดเดียว |
| ข้อความหน้าจอ | `ui/i18n/*` |
| เลขรุ่น | `Cargo.toml` workspace (`cargo xtask bump` เขียนที่อื่นให้เอง รวม `versionCode` ของ Android) |
| เครื่องมือผู้พัฒนา | `xtask` (Rust) + `tools/*.ps1` |

### 18.3 อื่น ๆ

- Rust edition 2024, `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace --locked`
- comment ในโค้ดเป็นภาษาอังกฤษ ข้อความผู้ใช้อยู่ใน i18n
- commit แบบ conventional (`feat:`, `fix:`, `docs:`) สองภาษาแบบ INGODVDO · ทำงานบน `main` push ตรง · `git config ingod.machine 5090`
- ไม่มี dependency ใหม่ที่หนักโดยไม่มีเหตุผลใน ADR

### 18.4 ไม่มี Python (เจ้าของตัดสิน 17 ธ.ค. 2026: แอปกระชับ ไม่หนัก ไม่บวม)

| ที่ | ภาษา |
| --- | --- |
| แอป คอม + Android | Rust (+ Kotlin ไม่เกิน ~400 บรรทัดถ้าต้องใช้ปลั๊กอินกล้อง CameraX) |
| หน้าจอ | Rust/Yew (WASM) + CSS · หน้าเว็บมือถือ (QR) เป็น HTML/CSS/JS ล้วนไฟล์เล็ก |
| เครื่องมือผู้พัฒนา | `cargo xtask …` (Rust): `bump`, `third-party`, `check-lines`, `parity`, `bench`, `pack-skills`, `manual-pdf` |
| ออกรุ่น / ติดตั้งเครื่องมือ | PowerShell: `tools/release.ps1`, `prepare-update.ps1`, `android-setup.ps1` |
| สมองในเครื่อง | `llama-server` (C++ native) ไม่ใช่ Basalt (ที่พก CPython มาด้วย) |
| โมเดล Markdown (P5) | llama.cpp fork ของ iApp แบบ native ไม่ใช้ vLLM/PyTorch |

ข้อยกเว้นเดียว: สร้าง **ผลอ้างอิง** ของ OpenThai ครั้งเดียวด้วยโค้ด Python ของ iApp เองใน venv ของ rea-video ที่มีอยู่แล้ว (ข้อ 19.1)
ผลเป็นไฟล์ JSON ใน `tests/golden/` ไม่มีไฟล์ `.py` เข้า repo และไม่มี Python ในตัวติดตั้ง · `xtask check-lines` ล้มถ้าพบไฟล์ `.py` ใน repo

---

## 19. ทดสอบและวัดผล

### 19.1 Parity กับต้นฉบับ Python (gate ของ P0)

- ตัวอ้างอิง: `F:\Models\Vision\OpenThai2.2-OCR-Text-20261127\runtime\line_engine.py` รันด้วย venv ของ `D:\Programs\rea-video` (ไม่สร้าง venv ใหม่)
  **ครั้งเดียวต่อรุ่นโมเดล** บน fixtures ทั้งชุด เก็บผล (บรรทัด, polygon, confidence, การเลือก rec2, ผล judge9 + ค่า tensor ตัวอย่าง) เป็น `tests/golden/*.json`
  คำสั่งที่ใช้บันทึกใน `tests/golden/README.md` (รันจาก PowerShell เรียก python ของ rea-video ตรง ๆ ไม่มีสคริปต์ .py ของเรา)
- `cargo xtask parity` รันฝั่ง Rust แล้วเทียบกับ golden: tensor ของ det/rec (ค่าคลาดเคลื่อนสูงสุด), polygon, ข้อความหลัง normalize, การเลือก rec2, ผล judge9
- golden ชุดเดียวกันรันบน Android emulator ด้วย (OCR ในมือถือต้องได้ผลเท่ากับคอม)
- เกณฑ์: ข้อความตรงกันทุกบรรทัดบนชุด parity (ต่างได้เฉพาะที่บันทึกเหตุผลใน `docs/ADR/`)

### 19.2 ชุดทดสอบ (สาธารณะหรือสังเคราะห์เท่านั้น ไม่ใช้เอกสารจริงของใคร)

PDF ดิจิทัลไทย (ราชกิจจานุเบกษา) · สแกนไทย · ฟอนต์มีหัว/ไม่มีหัว · เลขไทย ๕/๙ · ไทย+อังกฤษ · ตารางมีเส้น/ไม่มีเส้น/merged ·
ใบเสร็จ thermal · ภาพมือถือเอียง/มืด · จีน ญี่ปุ่น (แนวนอน+แนวตั้ง) เกาหลี · PDF ผสม/มีรหัส/เสีย · หน้าว่าง · PDF 500 หน้า

### 19.3 ตัววัด

CER (normalize ไทยแบบเดียวกัน), ความถูกของตัวเลข/ช่องสำคัญ, ลำดับอ่าน, โครงตาราง, ความถูกของ PDF ค้นหาได้ (ค้น/คัดลอกไทย),
cold start, วินาที/หน้า (median/p95), หน้า/นาที, RAM สูงสุดทั้งแอป, ขนาดตัวติดตั้ง/ติดตั้งแล้ว/แพ็ก, ไม่มีการออกเน็ตระหว่าง OCR

### 19.4 เครื่องทดสอบ

| เครื่อง | ใช้ทำ |
| --- | --- |
| RTX 5090 + RAM 128 GB (เครื่องนี้) | พัฒนา, โหมด GPU (DirectML/CUDA), โมเดล Markdown |
| RTX 5070 Ti + RAM 64 GB (`ssh 5070pc`) | GPU ระดับกลาง |
| จำกัด 4 thread + RAM 8 GB (job object) | จำลองคอมสำนักงาน |
| โน้ตบุ๊ก/คอมสำนักงานจริงอย่างน้อย 1 เครื่อง (ไม่มี GPU) | ก่อนออก 1.0 |
| Android emulator x86_64 + มือถือ Android จริงอย่างน้อย 2 เครื่อง (รุ่นกลางและรุ่นประหยัด) | OCR ในมือถือ, กล้อง, ถ่ายรัว, ส่งเข้าคอม |

### 19.5 อื่น ๆ

- e2e หน้าจอด้วย `windows-desktop-e2e`: วางไฟล์ → OCR → ส่งออก Word
- เทสความปลอดภัย: ไฟล์เสีย/ระเบิดขนาด, path traversal ใน zip `.ingodpack`, อัปโหลดจากมือถือที่ไม่มีโทเคน
- ทดสอบการออกเน็ต: รันชุดทดสอบโดยเฝ้าการเชื่อมต่อ ต้องเป็นศูนย์

---

## 20. แผนงานเป็นเฟส

แต่ละเฟสจบด้วยของที่ใช้ได้จริงและเกณฑ์ผ่าน ไม่ข้ามเฟสก่อนผ่านเกณฑ์

### P0 — รากฐานและพิสูจน์เครื่อง OCR

| งาน | ส่งมอบ |
| --- | --- |
| สร้าง repo `INGODOCR-BY-INGODSTUDIO` (private ก่อน), LICENSE ร่าง, README โครง, `ingod.machine 5090`, hooks | repo พร้อม |
| port จาก INGODVDO ครั้งเดียว: `onnx` (+ GPU EP), `process`, `brain`, `agent`, `ui_kit` (ข้อ 5.1) | crate ผ่านเทส + PROVENANCE |
| `contracts`, `imaging/decode`, `engine` (det, ctc, openthai ครบ: rec2, judge9, thai_norm, join) | crate ผ่านเทส |
| CLI ทดลอง `ingodocr.exe --cli {"op":"ocr"}` (ยังไม่มีหน้าจอ) | exe |
| `xtask`: `parity`, `bench`, `check-lines` + golden ของ OpenThai | ผล parity + ผลวัด CPU/DirectML/CUDA บน 3 เครื่อง |
| `tools/android-setup.ps1` ติดตั้ง JDK 17, Android SDK, NDK, Rust targets ลง `D:\Programs\Android` | `cargo tauri android init` ผ่าน |
| `engine` บน Android: ลิงก์ ORT Android, รัน golden บน emulator, ลองกล้อง `getUserMedia` ใน WebView ของแอป | APK ทดลอง OCR ภาพในเครื่องได้ + ผลวัดบนมือถือจริง |
| ยืนยัน PP-OCRv5 (zh-ja, ko) รันบน `engine/ppocr` ได้ | ผลทดลอง CJK |
| คัดลอกงานวิจัยเข้า `docs/research/` (เก็บในเครื่องเท่านั้น อยู่ในรายการกักกัน `.quarantine` ห้ามขึ้น git/GitHub) + ADR-001 ถึง 003 | เอกสาร |

**ผ่านเมื่อ:** parity ตรงตามข้อ 19.1 ทั้งบนคอมและ Android emulator · มีตัวเลขวินาที/หน้าและ RAM จริง · รู้แล้วว่า GPU ช่วยโมเดลไหน · รู้แล้วว่ากล้องใช้ทางที่ 1 หรือ 2 (ข้อ 10.4)

**สถานะ P0 (17 ธ.ค. 2026):**

| งาน | ผล |
| --- | --- |
| engine OpenThai ครบ (det, rec, rec2, judge9, thai_norm, ลำดับการอ่าน, วรรณยุกต์ลอย, หน้าเอียง/ตะแคง/กลับหัว) | ✅ parity บนคอม: บรรทัดที่ตรวจเจอเท่ากัน 8/8 หน้า, CER เทียบต้นฉบับ 0.0003 (`cargo test -p ingod-engine --release --test parity`) |
| ผลวัดบน 5090 (หน้าทดสอบ 8 หน้า, 8 เธรด) | ✅ CPU 0.11 วิ/หน้า · DirectML 0.09 วิ/หน้าหลังอุ่นเครื่อง (รอบแรก 0.17) · ข้อความ GPU = CPU ทุกตัว → **โมเดล OpenThai เล็ก CPU พอ** GPU ช่วยน้อย จะคุ้มกับ CJK และงานชุดใหญ่ |
| ส่งออก 5 แบบ (PDF ค้นหาได้, MD, DOCX, XLSX, TXT) | ✅ ทำไว้ก่อน (เดิมอยู่ P1) เขียนเองไม่ใช้ไลบรารี PDF/Office (ADR-002); PDF ไทยค้นและคัดลอกได้ (ตรวจด้วย pdftotext) |
| CLI `ingodocr.exe --cli` (คำสั่งสั้น + JSON) ไม่มีจอดำ | ✅ `windows_subsystem` ทุกบิลด์, AttachConsole เมื่อเรียกจากเทอร์มินัล |
| port `onnx`, `process` จาก INGODVDO | ✅ (PROVENANCE) · `brain`, `agent`, `ui_kit` ย้ายไปทำพร้อม UI/GODO ใน P1 เพราะยังไม่มีผู้ใช้ |
| `xtask check` / `bench` | ✅ (`parity` เป็น cargo test) · ยังไม่ได้วัด CUDA และเครื่องอื่น |
| Android | ✅ (18 ธ.ค. 2026) เจ้าของยอมรับไลเซนส์ SDK · SDK 35, NDK 27.3, emulator ติดตั้งแล้ว · APK ทำงานบน emulator (ข้อ 10.4) |
| PP-OCRv5 CJK | ✅ (18 ธ.ค. 2026) ใช้ PP-OCRv6_small_rec (zh-ja) และ korean_PP-OCRv5_mobile_rec (ko) แทน (ข้อ 8.1) |
| repo GitHub | ⏳ ยังไม่สร้าง (รอเจ้าของสั่ง) · git ในเครื่องพร้อม |

### P1 — รุ่นแรก: คอม + Android (MVP)

**คอม:** หน้าแรก (ลากวาง/เปิดไฟล์/Ctrl+V/จับจอ), คิว, ตรวจทาน (ภาพ+กรอบ+ข้อความ แก้ได้), `docio` (PDF ผสม),
ส่งออกครบ 5 แบบ **PDF ค้นหาได้ · MD · DOCX · XLSX · TXT** (+ JSON) — XLSX รุ่นนี้เป็นบรรทัด/ตารางพื้นฐานจากพิกัด ตารางเต็มรูปใน P4,
คัดลอกคงรูป, ตั้งค่า 6 ข้อ, ไทย/อังกฤษ, GODO + สมอง (ChatGPT / เซิร์ฟเวอร์ในเครื่อง / แพ็ก llama.cpp + การแจ้งเตือนปิดได้),
CLI ครบชุดพื้นฐาน, `--headless`, ตัวติดตั้ง NSIS + ถอน + อัปเดต, หน้าเว็บมือถือผ่าน QR (iPhone)

**Android:** ถ่ายทีละหน้า (กล้องสด), ตัดขอบ/ยืดมุม, OCR ในมือถือ (ไทย·EN), ตรวจทาน, ส่งออก 5 แบบแล้วแชร์, ส่งเข้าคอมที่จับคู่ด้วย QR, GODO ผ่าน ChatGPT, APK ลงลายเซ็น

**ผ่านเมื่อ:** คนที่ไม่ใช่สายเทคนิคติดตั้ง → OCR PDF → ได้ไฟล์ 5 แบบ โดยไม่ต้องถามใคร · PDF ไทยค้น/คัดลอกได้ถูก · ตัวติดตั้งและ APK วัดขนาดแล้ว ·
ถ่ายเอกสารด้วยมือถือ Android แล้วได้ PDF/DOCX ในมือถือโดยไม่ต้องมีคอม

**สถานะ P1 คอม (17 ธ.ค. 2026):**

| งาน | สถานะ |
| --- | --- |
| หน้าต่าง Tauri 2 หน้าตาแบบ INGODVDO (HTML/CSS/JS ล้วน ไม่มีขั้น build) หน้าแรก คิว เอกสาร ค้นหา ตรวจทาน ตั้งค่า ไทย/อังกฤษ ธีมมืด | ✅ |
| ลากวาง ไฟล์/โฟลเดอร์ · เปิดไฟล์ · Ctrl+V · "เปิดด้วย" + single-instance | ✅ (จับภาพหน้าจอใช้ Win+Shift+S แล้ว Ctrl+V) |
| `docio`: PDF ด้วย PDFium (bblanchon chromium/8206, ตรึง SHA-256) หน้า 300 DPI ทีละหน้า | ✅ PDF สแกน: ข้อความตรงกับ PNG เดิมทุกตัว · ชั้นข้อความดิจิทัลของ PDF ยังไม่ใช้ (ถึงคิวใน P2) |
| ตรวจทาน ภาพ+กรอบ (เหลือง = ไม่มั่นใจ) แก้ทีละบรรทัด ส่งออกตามที่แก้ | ✅ |
| ส่งออก 5 แบบ + คัดลอกคงรูป (HTML + text) · ไม่ทับไฟล์ต้นฉบับ (`a (OCR).pdf`) | ✅ |
| ตั้งค่า (โหมด, รูปแบบ, ส่งออกเอง, รวมไฟล์, โฟลเดอร์ผลลัพธ์, โฟลเดอร์รับสแกน, สมอง, วันเก็บ) | ✅ ภาษาเอกสารยังมีไทย·EN อย่างเดียว |
| โฟลเดอร์รับสแกน + `--watch` (ดึงจาก P2 มาไว้ก่อน เพราะเครื่องถ่ายเอกสารทุกยี่ห้อใช้ได้) | ✅ |
| มือถือผ่าน QR (หน้าเว็บ iPhone/Android, ในตัวแอป, คีย์สุ่ม, ปิดตามแอป) | ✅ เทสต์อัตโนมัติ + เปิดหน้าเว็บจริงใน LAN |
| GODO + สมองในเครื่อง / ChatGPT (device code แบบ INGODVDO) + แจ้งเตือนปิดได้ + ถามก่อนขั้นสำคัญ | ✅ ทดสอบจริงกับ qwen4-35b-a3b ผ่าน llama-swap · ChatGPT ยังไม่ได้ลงชื่อทดสอบ (บัญชีของเจ้าของ) |
| แพ็ก llama.cpp "สมองในเครื่อง" ให้แอปโหลดเอง | ⏳ ยังไม่ทำ (การแจ้งเตือนเสนอเซิร์ฟเวอร์ในเครื่องที่มีอยู่ หรือ ChatGPT แทน) |
| CLI: `ocr`, `board`, `read_files`, `document`, `search`, `export`, `save_text`, `godo`, settings, `--watch` | ✅ `--headless` ยังไม่แยก (ใช้ `read_files`/`--watch`) |
| ตัวติดตั้ง NSIS ต่อผู้ใช้ 19.6 MB (โมเดล + PDFium + ไลเซนส์) · ถอน | ✅ ติดตั้ง/ถอนเงียบผ่าน · อัปเดตอัตโนมัติยังไม่ทำ (ต้องมี release + กุญแจลงนาม) |
| ไม่มีจอดำ · ปิดหน้าต่างแล้ว WebView / เซิร์ฟเวอร์มือถือ / งาน ปิดตามหมด | ✅ ตรวจด้วยจำนวน process และพอร์ตหลังปิด |
| Android | ✅ APK arm64 55 MB (`target\INGODOCR-android.apk`): เปิดไฟล์ ถ่ายรูป อ่านไทย/CJK ในเครื่อง ส่งออก 5 แบบ แพ็กภาษา GODO (ChatGPT) · ทดสอบบน emulator, ยังไม่ได้ลองมือถือจริง |
| ภาษาจีน ญี่ปุ่น เกาหลี (ดึงจาก P5) | ✅ แพ็กดาวน์โหลดได้จากตั้งค่า, ชิปภาษาหน้าแรก, `--lang` ใน CLI, `lang` ในเครื่องมือของโกโด (ข้อ 8.1) |

### P2 — เครื่องสแกน เครื่องถ่ายเอกสาร สแกนรัว

โฟลเดอร์รับสแกน + `--watch` + ไอคอนถาด, สแกนผ่าน Windows (กระจก/ถาด/สองหน้า), eSCL ไร้ไดรเวอร์, ท่อสแกนรัว (ข้อ 9), ตัดหน้าว่าง/ซ้ำ, สแกนต่อ, `docs/DEVICES.md`

**ผ่านเมื่อ:** เครื่องถ่ายเอกสารจริงอย่างน้อย 1 ยี่ห้อส่ง scan-to-folder แล้วได้ไฟล์อัตโนมัติ · สแกนจากถาด 50 หน้าไม่สะดุด · หน้าจอไม่ค้าง

### P3 — มือถือสแกนรัว

Android: ถ่ายอัตโนมัติเมื่อกระดาษนิ่ง (แค่พลิกหน้า), OCR เบื้องหลังระหว่างถ่าย, ตัดหน้าซ้ำ/เบลอ, ส่งเข้าคอมแบบหาเองผ่าน mDNS, ส่งทั้งปึกเป็นเอกสารเดียว,
แพ็ก 中文·日本語 / 한국어 บนมือถือ (โหลดเมื่อเลือก), เตรียม Play Store · หน้าเว็บ QR: ส่งหลายใบต่อเนื่องเสถียรเมื่อ Wi-Fi สะดุด

**ผ่านเมื่อ:** ถ่าย 30 หน้าด้วยแอป Android โดยไม่ต้องกดชัตเตอร์ ได้เอกสารเดียวครบลำดับ · ถ่าย 20 หน้าจาก iPhone ผ่านหน้าเว็บเข้าคอมเป็นเอกสารเดียว

### P4 — Office และตาราง

ตารางมีเส้น/ไม่มีเส้น/วาดเส้นเอง → Excel, CSV ปลอดภัย, ช่องไม่มั่นใจระบายสี, ส่งเข้า Word/Excel ที่เปิดอยู่ (COM), แยกเอกสารด้วยหน้าว่าง/QR,
GODO ดึงช่องใบแจ้งหนี้ลง Excel

**ผ่านเมื่อ:** ตารางทดสอบออกเป็น Excel ที่แถว/คอลัมน์ถูก ตัวเลขไม่เพี้ยน (เลขศูนย์นำหน้า เลขไทย พ.ศ.)

### P5 — ภาษาเพิ่มและโหมดขั้นสูง

แพ็ก 中文·日本語 server, ละติน (中文·日本語 small, 한국어 และข้อความแนวตั้งทำแล้วใน P1), ตัวจำแนกสคริปต์สำหรับเอกสารหลายภาษา, แพ็ก CUDA, OpenThai Markdown GGUF (sidecar llama.cpp ของ iApp),
SLANet_plus, dewarp (UVDoc), ประเมิน Windows ML

**ผ่านเมื่อ:** แต่ละแพ็กมีผลวัด CER บนชุดทดสอบของภาษานั้นใน `docs/LANGUAGES.md`

### P6 — ออกรุ่น 1.0 และองค์กร

คู่มือ PDF ไทย/อังกฤษ, README สมบูรณ์พร้อมภาพหน้าจอ, ตรวจไลเซนส์ทั้งหมด + ทนาย, ลงลายเซ็นโค้ด, ชุดติดตั้งออฟไลน์, MSI, `policy.json` องค์กร,
ทดสอบบนคอมสำนักงานจริง, ทำ repo เป็น public

**ผ่านเมื่อ:** Gate 1–8 ของงานวิจัยข้อ 12.4 ผ่านครบ

---

## 21. ความเสี่ยงและการตัดสินใจของเจ้าของ

### 21.1 ความเสี่ยง

| ความเสี่ยง | ลดอย่างไร |
| --- | --- |
| port OpenThai แล้วความแม่นยำตก | parity test เป็น gate ของ P0, อ้างบรรทัดต้นทางทุกกฎ |
| PDF ค้นหาได้ภาษาไทยคัดลอกแล้วสระแตก | spike ตั้งแต่ P1 ทดสอบหลาย viewer, ถ้าไม่ผ่านไม่ประกาศฟีเจอร์ |
| GPU ไม่เร็วกว่า CPU สำหรับโมเดลเล็ก | วัดก่อน, โหมดเร็วเลือกอุปกรณ์ต่อโมเดลตามผลวัด |
| ไดรเวอร์สแกนเนอร์หลากหลาย | สามทาง (โฟลเดอร์/Windows/eSCL) ครอบคลุมก่อน TWAIN |
| กล้องสดบนเว็บมือถือต้อง HTTPS | หน้าเว็บ QR ใช้ปุ่มถ่ายธรรมดา, กล้องสดอยู่ในแอป Android |
| DirectML หยุดพัฒนา | CPU ยังเป็นค่าเริ่ม, ประเมิน Windows ML ใน P5 |
| ORT / PDFium บน Android ไม่ตรงรุ่นกับ ort crate | ทดลองตั้งแต่ P0, ถ้า PDFium ไม่ได้ ให้มือถือรับเฉพาะภาพในรุ่นแรก |
| Android รุ่นประหยัด OCR ช้า/RAM น้อย | วัดบนเครื่องจริงใน P0, ลดขนาดภาพก่อน det, ส่งให้คอม OCR แทนได้ |
| กล้องใน WebView ไม่คมพอ | ทางที่ 2: ปลั๊กอิน Kotlin CameraX (ข้อ 10.4) |
| ส่วนที่ยกจาก INGODVDO แยกกันพัฒนาต่อ | บันทึก commit ต้นทางใน PROVENANCE, บั๊กที่เจอในส่วนนั้นจดให้ INGODVDO |
| ไลเซนส์ grant เดิมเขียนไว้สำหรับสื่อ | ปรับคำ + ทนายตรวจก่อน public |

### 21.2 คำตอบของเจ้าของ (17 ธ.ค. 2026)

| ข้อ | ตัดสิน |
| --- | --- |
| รูปแบบส่งออก | ต้องได้ **PDF · MD · DOCX · XLSX · TXT** ครบ (ข้อ 6.6, ตั้งแต่ P1 ทั้งคอมและ Android) |
| 1. ชื่อ | `INGODOCR` · exe `ingodocr.exe` · repo `InTechWeTrust/INGODOCR-BY-INGODSTUDIO` |
| 2. โค้ดร่วม | repo ใหม่ `INGODOCR` repo เดียว ไม่มี repo กลาง (ข้อ 5.1) |
| 3. ไลเซนส์ | คงเกณฑ์ USD 100,000 เหมือน INGODVDO |
| 4. มือถือ | ยังไม่ทำ iOS · **Android ทำได้ อยู่ในรุ่นแรก** (ข้อ 10.4, P0–P1) |
| 5. สมองในเครื่อง | ผู้ใช้เลือกเอง: แจ้งเตือนครั้งแรก ปิดได้ แล้วเปิดเองใน ตั้งค่า (ข้อ 11.2) |
| เพิ่มเติม | Python น้อยที่สุดหรือไม่มีเลย เพื่อให้แอปกระชับ → ไม่มีเลย (ข้อ 18.4) |

---

## ภาคผนวก A: ตัวอย่าง manifest แพ็ก

```json
{
  "id": "th-en",
  "title": {"th": "ไทย + อังกฤษ", "en": "Thai + English"},
  "version": "2.2.1",
  "engine": "openthai-text",
  "langs": ["th", "en"],
  "license": "Apache-2.0",
  "credit": "OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified pipeline by INGODSTUDIO (ported to Rust).",
  "source": "https://huggingface.co/iapp/OpenThai2.2-OCR-Text-20261127/tree/v2.2.1",
  "files": [
    {"name": "det.onnx",    "bytes": 1780590, "sha256": "…"},
    {"name": "rec.onnx",    "bytes": 2392837, "sha256": "…"},
    {"name": "rec2.onnx",   "bytes": 2392837, "sha256": "…"},
    {"name": "judge9.onnx", "bytes": 1689357, "sha256": "…"},
    {"name": "rec_dict.txt", "bytes": 1783, "sha256": "…"},
    {"name": "config.json", "bytes": 520, "sha256": "…"},
    {"name": "det.yml", "bytes": 883, "sha256": "…"},
    {"name": "LICENSE-Apache-2.0.txt", "bytes": "…", "sha256": "…"},
    {"name": "NOTICE", "bytes": 1117, "sha256": "…"}
  ],
  "bundled": true,
  "ort": ">=1.31"
}
```

(ขนาดไฟล์ ONNX/txt/json ข้างบนวัดจากสำเนาใน `F:\Models\Vision\OpenThai2.2-OCR-Text-20261127` · SHA-256 เติมจาก `SHA256SUMS` ตอน P0)

## ภาคผนวก B: จุดเริ่ม P0 (ลำดับคำสั่งแรก ๆ)

1. สร้างโฟลเดอร์ `D:\Programs\INGODOCR-INGODSTUDIO` (มีแล้ว: แผนนี้) → `git init`, `git config ingod.machine 5090`, hooks ตามกติกาเครื่อง
2. สร้าง repo GitHub private `InTechWeTrust/INGODOCR-BY-INGODSTUDIO` (topic `machine-5090`, คำอธิบาย `[5090] …`) — **ทำเมื่อเจ้าของอนุมัติ**
3. คัดลอกโครง workspace, `tools/*.ps1`, `LICENSE`, `robots.txt` จาก INGODVDO แล้วแก้ชื่อ/ข้อความตามข้อ 15 (`.py` ของ INGODVDO เขียนใหม่ใน `xtask`)
4. port `onnx`, `process`, `brain`, `agent`, `ui_kit` จาก INGODVDO (ข้อ 5.1)
5. สร้าง golden ของ OpenThai ครั้งเดียว → `engine` + `cargo xtask parity` บน `F:\Models\Vision\OpenThai2.2-OCR-Text-20261127`
6. `tools/android-setup.ps1` → `cargo tauri android init` → รัน `engine` บน emulator
