// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! INGODOCR's OCR engines. Today: OpenThai2.2-OCR-Text (Thai + English). The CJK packs (PP-OCRv5) plug in here
//! behind the same `read_page` (plan §8).

pub mod geom;
pub mod openthai;
pub mod thai;

use ingod_contracts::{EngineInfo, Line, PageResult, Source, Word};
pub use ingod_onnx::Device;
pub use openthai::OpenThai;

/// Default model folder name inside the packs folder.
pub const OPENTHAI_PACK: &str = "OpenThai2.2-OCR-Text-20261127";

/// The engine's read of one page as INGODOCR's page result.
pub fn to_page(read: &openthai::Read, page_index: usize, width: usize, height: usize, device: Device) -> PageResult {
    let lines = read
        .lines
        .iter()
        .map(|l| Line {
            text: l.text.clone(),
            confidence: Some(l.confidence),
            row: l.row,
            quad: l.quad,
            words: l.words.iter().map(|w| Word { text: w.text.clone(), confidence: w.confidence, quad: w.quad }).collect(),
            flags: if l.confidence < 0.9 { vec!["low_confidence".to_string()] } else { Vec::new() },
        })
        .collect();
    PageResult {
        page_index,
        source: Source::Ocr,
        engine: EngineInfo { id: "openthai".into(), model: OPENTHAI_PACK.into(), device: device.name().into() },
        width,
        height,
        rotation: read.rotation,
        text: read.text.clone(),
        lines,
        warnings: Vec::new(),
    }
}

/// Where the OpenThai pack is: INGODOCR_OPENTHAI, else `packs\<name>` beside the program, else
/// `%LOCALAPPDATA%\INGODOCR\packs\<name>` (Android: the app's files folder, passed in the variable).
pub fn find_openthai() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("INGODOCR_OPENTHAI") {
        candidates.push(PathBuf::from(p));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        candidates.push(dir.join("packs").join(OPENTHAI_PACK));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("INGODOCR").join("packs").join(OPENTHAI_PACK));
    }
    candidates.into_iter().find(|d| d.join("det.onnx").is_file() && d.join("rec.onnx").is_file())
}
