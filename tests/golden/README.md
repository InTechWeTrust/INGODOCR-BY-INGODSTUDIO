# Golden outputs / ผลอ้างอิง

`*.json` here were written once by iApp's own Python runtime of OpenThai2.2-OCR-Text (`runtime/line_engine.py`,
ONNX Runtime 1.31.1 on CPU, OpenCV 4.14.0, NumPy 2.5.4) from the synthetic pages in `../fixtures`
(drawn by `tools/make-fixtures.ps1`; no real documents). The Rust engine is compared with them by
`cargo test -p ingod-engine --release --test parity -- --nocapture`.

Each file holds `det` (detector boxes), `rec` (each box read alone) and `read` (the full page result).

How they were made (17 Dec 2026, on the 5090 workstation, with a Python that is not part of this repository): a
throw-away script loaded `LineOCR(model_dir, threads=1)` and, for every fixture, wrote `detect(img)`,
`recognize_detail([crop_line(img, b, turn=0) for b in boxes])` and `read(img)` (without `timing`) as JSON.
Regenerate them only when the model pack changes, and say so in the commit.

ไฟล์ JSON ในนี้สร้างครั้งเดียวด้วยรันไทม์ Python ต้นฉบับของ iApp จากหน้าทดสอบสังเคราะห์ใน `../fixtures`
ใช้เทียบกับเอนจิน Rust ในเทสต์ parity สร้างใหม่เฉพาะตอนเปลี่ยนแพ็กโมเดล
