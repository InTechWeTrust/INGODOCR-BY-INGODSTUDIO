# ส่วนประกอบภายนอก / Third-party notices

INGODOCR's own code is under [LICENSE](LICENSE) (BSL 1.1 with INGODSTUDIO's Additional Use Grant).
The components below belong to their authors and keep their own licenses.
โค้ดของ INGODOCR ใช้ไลเซนส์ตาม LICENSE ส่วนประกอบด้านล่างเป็นของเจ้าของแต่ละรายและใช้ไลเซนส์ของเจ้าของ

## Used by INGODOCR / ที่ INGODOCR ใช้

| Component | Version | Author | License | Where |
| --- | --- | --- | --- | --- |
| [OpenThai2.2-OCR-Text](https://huggingface.co/iapp/OpenThai2.2-OCR-Text-20261127) (Thai + English line OCR: `det.onnx`, `rec.onnx`, `rec2.onnx`, `judge9.onnx`, `rec_dict.txt`) | 2.2 (20261127) | iApp Technology Co., Ltd.; includes PP-OCRv6_tiny_det / PP-OCRv6_tiny_rec / th_PP-OCRv5_mobile_rec character list, Copyright (c) PaddlePaddle Authors | [Apache-2.0](third-party/LICENSE-Apache-2.0.txt), NOTICE in [third-party/OpenThai2.2-OCR-Text-NOTICE.txt](third-party/OpenThai2.2-OCR-Text-NOTICE.txt) | **not shipped**: the person downloads the files from iApp's Hugging Face page (pinned commit; size and SHA-256 in `crates/packs`) into the Models folder, where the app puts them in `models\OpenThai2.2-OCR-Text-20261127` with the Apache-2.0 text |
| [PP-OCRv6_small_rec](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) (Chinese simplified + traditional, Japanese and English line reader: `inference.onnx` → `rec.onnx`, character list from `inference.yml` → `rec_dict.txt`) | Hugging Face commit `b8f84f0b` | Copyright (c) PaddlePaddle Authors | [Apache-2.0](third-party/LICENSE-Apache-2.0.txt) | **not shipped**: the person downloads `inference.onnx` and `inference.yml` from PaddlePaddle's Hugging Face page (pinned commit; size and SHA-256 in `crates/packs`) into the Models folder, where the app puts them in `models\PP-OCRv6_small_rec` with its LICENSE and NOTICE; uses OpenThai's `det.onnx` (PP-OCRv6_tiny_det, same SHA-256) for finding lines |
| [korean_PP-OCRv5_mobile_rec](https://huggingface.co/PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx) (Korean and English line reader) | Hugging Face commit `5c6f574b` | Copyright (c) PaddlePaddle Authors | [Apache-2.0](third-party/LICENSE-Apache-2.0.txt) | **not shipped**: downloaded by the person as above, into `models\korean_PP-OCRv5_mobile_rec` |
| OpenThai2.2 page logic ported to Rust (`crates/engine/src/openthai/*`, `crates/engine/src/thai.rs`) from iApp's `runtime/line_engine.py` and `runtime/thai_norm.py` | INGODOCR's own code | INGODSTUDIO. Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust). | the port is a derivative work under [Apache-2.0](third-party/LICENSE-Apache-2.0.txt) (each file says so); the rest BSL 1.1 | inside `ingodocr.exe` |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) through the [ort](https://github.com/pykeio/ort) crate | 1.31 (ort 2.0.0-rc.15) | Microsoft Corporation; ort by pyke.io | MIT ([third-party/LICENSE-onnxruntime-MIT.txt](third-party/LICENSE-onnxruntime-MIT.txt)); ort MIT or Apache-2.0 | inside `ingodocr.exe`; on Android the ort crate's Android build of ONNX Runtime (with NNAPI) inside `libingodocr_app.so` |
| DirectML (GPU fast mode, builds with `--features gpu`) | as in Windows / the ONNX Runtime DirectML package | Microsoft Corporation | part of Windows 10 1903 and later, under Windows' own terms (the redistributable DLL is under the [Microsoft Software License Terms](https://www.nuget.org/packages/Microsoft.AI.DirectML/1.15.4/License), not MIT) | **not shipped**: the copy that comes with Windows |
| [PDFium](https://pdfium.googlesource.com/pdfium/) binaries from [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) (reads PDF pages) | chromium/8206 | The PDFium Authors; builds by Benoit Blanchon | BSD-3-Clause and Apache-2.0, with its own third-party parts (FreeType, ICU, libjpeg-turbo, libpng, OpenJPEG, zlib, ...); every licence file ships beside it | `third-party/pdfium/` (pdfium.dll + licences), fetched by `tools/fetch-pdfium.ps1` (pinned SHA-256); Android: `libpdfium.so` (android-arm64, android-x64) in the APK, fetched by `tools/stage-android.ps1` (pinned SHA-256) |
| LLVM libc++ (`libc++_shared.so`, the C++ runtime ONNX Runtime needs on Android) | from Android NDK r27 (27.3.13750724) | the LLVM Project | Apache-2.0 with LLVM Exceptions | inside the Android APK |
| AndroidX (appcompat, activity, webkit, lifecycle) and Material Components, pulled in by Tauri's Android project | per `src-tauri/gen/android/app/build.gradle.kts` | Google / The Android Open Source Project | Apache-2.0 | inside the Android APK |
| [Tauri](https://tauri.app) 2 and its plugins (dialog, opener, single-instance); Microsoft Edge WebView2 (Windows) | per `Cargo.lock` | the Tauri Programme; Microsoft | MIT or Apache-2.0; WebView2 is part of Windows | inside `ingodocr.exe` |
| [tiny_http](https://github.com/tiny-http/tiny-http), [qrcode](https://github.com/kennytm/qrcode-rust), [reqwest](https://github.com/seanmonstar/reqwest) | per `Cargo.lock` | their authors | MIT or Apache-2.0 | inside `ingodocr.exe` (phone page, QR code, GODO's brain) |
| [Anuphan](https://github.com/cadsondemak/Anuphan) (screen typeface) and [Mali](https://github.com/cadsondemak/Mali) (GODO's name), woff2 from Fontsource | 5.3.0 packages | Copyright 2019 The Anuphan Project Authors; Copyright 2018 The Mali Project Authors | SIL OFL 1.1 ([Anuphan](ui/fonts/OFL-Anuphan.txt), [Mali](ui/fonts/OFL-Mali.txt)) | `ui/fonts/` inside `ingodocr.exe`; the OFL texts ship in `third-party/` (Windows) and `assets/licenses` (Android) |
| GODO's picture (`ui/godo.png`) and the INGODOCR icon | — | INGODSTUDIO | as LICENSE | inside `ingodocr.exe` |
| [sha2](https://github.com/RustCrypto/hashes) (checks the model files the person downloaded) | per `Cargo.lock` | RustCrypto developers | MIT or Apache-2.0 | inside `ingodocr.exe` |
| Rust crates (image, zip, flate2, serde, base64, unicode-normalization, windows-sys, ...) | per `Cargo.lock` | their authors | MIT / Apache-2.0 and others | inside `ingodocr.exe` |

INGODOCR writes PDF, DOCX and XLSX files itself (no PDF library, no Office). The searchable PDF's invisible text
uses a glyph-less font INGODOCR builds at run time (the same idea as Tesseract's PDF renderer; no font file is copied).

## Reference only, not shipped / ใช้อ้างอิงเท่านั้น ไม่ได้แจกจ่าย

| Component | Use |
| --- | --- |
| iApp's Python reference runtime (`runtime/line_engine.py`, OpenCV, pyclipper, onnxruntime) | run once on the synthetic pages in `tests/fixtures` to write `tests/golden/*.json`; the parity test compares the Rust engine with those files. No Python is in this repository or the app. |
| Windows fonts (Tahoma, Leelawadee UI, Courier New, Microsoft YaHei, Yu Gothic, Yu Mincho, Malgun Gothic) | drew the synthetic test pages in `tests/fixtures` (`tools/make-fixtures.ps1`); the fonts themselves are not copied. |
| PyYAML | read the two packs' `inference.yml` once, to check that `crates/packs/src/yml.rs` gives the same character lists. Not in this repository or the app. |
