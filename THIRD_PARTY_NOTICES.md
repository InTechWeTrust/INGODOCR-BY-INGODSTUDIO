# ส่วนประกอบภายนอก / Third-party notices

INGODOCR's own code is under [LICENSE](LICENSE) (BSL 1.1 with INGODSTUDIO's Additional Use Grant).
The components below belong to their authors and keep their own licenses.
โค้ดของ INGODOCR ใช้ไลเซนส์ตาม LICENSE ส่วนประกอบด้านล่างเป็นของเจ้าของแต่ละรายและใช้ไลเซนส์ของเจ้าของ

## Used by INGODOCR / ที่ INGODOCR ใช้

| Component | Version | Author | License | Where |
| --- | --- | --- | --- | --- |
| [OpenThai2.2-OCR-Text](https://huggingface.co/iapp) (Thai + English line OCR: `det.onnx`, `rec.onnx`, `rec2.onnx`, `judge9.onnx`, `rec_dict.txt`) | 2.2 (20261127) | iApp Technology Co., Ltd.; includes PP-OCRv6_tiny_det / PP-OCRv6_tiny_rec / th_PP-OCRv5_mobile_rec character list, Copyright (c) PaddlePaddle Authors | [Apache-2.0](third-party/LICENSE-Apache-2.0.txt), NOTICE in [third-party/OpenThai2.2-OCR-Text-NOTICE.txt](third-party/OpenThai2.2-OCR-Text-NOTICE.txt) | model pack `packs/OpenThai2.2-OCR-Text-20261127` (not in this repository; shipped with the installer from P1) |
| OpenThai2.2 page logic ported to Rust (`crates/engine/src/openthai/*`, `crates/engine/src/thai.rs`) from iApp's `runtime/line_engine.py` and `runtime/thai_norm.py` | INGODOCR's own code | INGODSTUDIO. Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust). | the port is a derivative work under [Apache-2.0](third-party/LICENSE-Apache-2.0.txt) (each file says so); the rest BSL 1.1 | inside `ingodocr.exe` |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) through the [ort](https://github.com/pykeio/ort) crate | 1.31 (ort 2.0.0-rc.15) | Microsoft Corporation; ort by pyke.io | [MIT](https://github.com/microsoft/onnxruntime/blob/main/LICENSE); ort MIT or Apache-2.0 | inside `ingodocr.exe` |
| DirectML (GPU fast mode, builds with `--features gpu`) | as in Windows / the ONNX Runtime DirectML package | Microsoft Corporation | [MIT](https://github.com/microsoft/DirectML/blob/master/LICENSE) | Windows system or beside the program |
| Rust crates (image, zip, flate2, serde, unicode-normalization, windows-sys, ...) | per `Cargo.lock` | their authors | MIT / Apache-2.0 and others | inside `ingodocr.exe` |

INGODOCR writes PDF, DOCX and XLSX files itself (no PDF library, no Office). The searchable PDF's invisible text
uses a glyph-less font INGODOCR builds at run time (the same idea as Tesseract's PDF renderer; no font file is copied).

## Reference only, not shipped / ใช้อ้างอิงเท่านั้น ไม่ได้แจกจ่าย

| Component | Use |
| --- | --- |
| iApp's Python reference runtime (`runtime/line_engine.py`, OpenCV, pyclipper, onnxruntime) | run once on the synthetic pages in `tests/fixtures` to write `tests/golden/*.json`; the parity test compares the Rust engine with those files. No Python is in this repository or the app. |
| Windows fonts (Tahoma, Leelawadee UI, Courier New) | drew the synthetic test pages in `tests/fixtures` (`tools/make-fixtures.ps1`); the fonts themselves are not copied. |
