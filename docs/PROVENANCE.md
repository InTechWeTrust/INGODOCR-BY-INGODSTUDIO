# Provenance / ที่มาของโค้ด

Code that came from another project, where it came from and what changed.
โค้ดที่ยกมาจากโปรเจ้คอื่น มาจากไหน และเปลี่ยนอะไร

| INGODOCR file | Source | Change |
| --- | --- | --- |
| `crates/process/src/lib.rs` | INGODVDO 1.7.0 `crates/process/src/lib.rs`, commit `43e1f89` (INGODSTUDIO, BSL 1.1) | unchanged; module docs added |
| `crates/onnx/src/lib.rs` | INGODVDO 1.7.0 `crates/onnx/src/lib.rs`, commit `43e1f89` | same environment and session settings (telemetry off, Level 3, inter threads 1, no spinning); added `Device` (DirectML fast mode), `low_memory`, and the shared `Model` runner |
| `crates/engine/src/openthai/*.rs`, `crates/engine/src/thai.rs` | iApp Technology, OpenThai2.2-OCR-Text `runtime/line_engine.py` and `runtime/thai_norm.py` (Apache-2.0) | ported to Rust; OpenVINO and dewarp paths left out (ONNX Runtime only; dewarp is off in the shipped config) |
| `crates/engine/src/geom.rs` | written for INGODOCR, following OpenCV (`minAreaRect`, `fillPoly`, `findContours` hull) and Clipper 6.4.2 `ClipperOffset` (round joins) as pyclipper uses it | no code copied; behaviour matched and checked by the parity test |
| `crates/imaging/src/{resize,warp}.rs` | written for INGODOCR, following OpenCV's `resize` (INTER_LINEAR fixed point, INTER_AREA), `warpPerspective`/`warpAffine` (INTER_CUBIC, 1/32-pixel table) | no code copied |
| `crates/brain/src/chatgpt.rs` | INGODVDO 1.7.0 `crates/director/src/chatgpt.rs`, commit `43e1f89` | same device sign-in, token store and refresh, request headers and stream parsing; takes a conversation instead of a film brief, `originator: ingodocr`, no picture generation, sign-in kept in INGODOCR's data folder |
| `ui/app.css` (palette, GODO panel), `ui/fonts/*`, `ui/godo.png` | INGODVDO 1.7.0 `ui/style.css`, `ui/godo.css`, `ui/look.css`, fonts and GODO picture | the same colours, fonts and GODO look rewritten as plain CSS for a screen without a build step |
| `LICENSE`, `docs/LICENSE.th.md`, `robots.txt` | INGODVDO's, with the Media Production Grant rewritten as a Document Processing Grant | threshold (USD 100,000), grace period, change date rule and change license kept (owner decision, 17 Dec 2026) |

## Parity with the reference / ความตรงกับต้นฉบับ

`cargo test -p ingod-engine --release --test parity -- --nocapture` reads the 8 synthetic pages in `tests/fixtures`
and compares with `tests/golden/*.json` written by iApp's own runtime (`tests/golden/README.md`).
On 17 Dec 2026: detector line count equal on 8/8 pages; text CER against the reference 0.0003 (1 character in 3,083,
on the 4-degree page, where the Rust read is the correct one).
