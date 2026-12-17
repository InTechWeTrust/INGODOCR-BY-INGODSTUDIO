# ADR-002: No OpenCV, no PDF or Office library: the few operations written in Rust

Date: 17 Dec 2026 · Status: accepted

## Context

OpenThai's reference pipeline uses OpenCV (resize, warps, contours, minAreaRect, fillPoly, medianBlur) and
pyclipper. Linking OpenCV would add tens of MB, a C++ toolchain and a second build system for Windows and Android.
The exports would normally pull in a PDF library and Office writers.

## Decision

- `crates/imaging` and `crates/engine/src/geom.rs` implement only what the pipeline uses, following OpenCV's and
  Clipper's definitions (fixed-point linear resize, 1/32-pixel cubic warps, hull-based minimum-area rectangle,
  round-joined offset). No code is copied from either project.
- `crates/export` writes PDF (searchable, glyph-less invisible font), DOCX and XLSX (minimal OOXML) directly.

## Result

- Parity with the reference: detector line count equal on 8/8 test pages, text CER 0.0003.
- `ingodocr.exe` is 25.8 MB with ONNX Runtime linked in; no DLLs beside it for the CPU build.
- CPU 0.11 s per page on the test pages (8 threads), DirectML 0.09 s after warm-up, identical text.

## Consequences

Any new image operation is added to `crates/imaging` and checked with the parity test; if the gap to the reference
grows past CER 0.01, the test fails.
