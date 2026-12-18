// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! INGODOCR's OCR engine: OpenThai2.2-OCR-Text (Thai + English) and, on its detector and page logic, the language
//! packs with PaddlePaddle's recognizers (Chinese + Japanese, Korean). Every language reads through `open` and
//! `to_page` (plan §8).

pub mod geom;
pub mod openthai;
pub mod thai;

use anyhow::{Result, bail};
use ingod_contracts::{EngineInfo, Line, PageResult, Source, Word};
pub use ingod_onnx::Device;
pub use openthai::OpenThai;
use std::path::PathBuf;

/// Default model folder name inside the packs folder.
pub const OPENTHAI_PACK: &str = "OpenThai2.2-OCR-Text-20261127";

/// A document language: which recognizer reads the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// Thai + English (OpenThai2.2-OCR-Text; the base every other pack reads lines with).
    Th,
    /// Chinese (simplified and traditional) + Japanese + English (PP-OCRv6_small_rec pack).
    ZhJa,
    /// Korean + English (korean_PP-OCRv5_mobile_rec pack).
    Ko,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Th, Lang::ZhJa, Lang::Ko];

    /// "th", "zh-ja", "ko"; "zh", "ja", "cjk", "kr" and "thai" are accepted on the way in.
    pub fn parse(s: &str) -> Option<Lang> {
        match s.trim().to_ascii_lowercase().as_str() {
            "th" | "thai" | "th-en" | "en" => Some(Lang::Th),
            "zh-ja" | "zh" | "ja" | "cjk" | "zh-cn" | "zh-tw" | "jp" | "cn" => Some(Lang::ZhJa),
            "ko" | "kr" | "kor" => Some(Lang::Ko),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Lang::Th => "th",
            Lang::ZhJa => "zh-ja",
            Lang::Ko => "ko",
        }
    }

    /// The pack folder the language needs (besides the OpenThai pack every language reads on).
    pub fn folder(self) -> &'static str {
        match self {
            Lang::Th => OPENTHAI_PACK,
            Lang::ZhJa => "PP-OCRv6_small_rec",
            Lang::Ko => "korean_PP-OCRv5_mobile_rec",
        }
    }
}

/// The engine's read of one page as INGODOCR's page result.
pub fn to_page(
    engine: &OpenThai,
    read: &openthai::Read,
    page_index: usize,
    width: usize,
    height: usize,
    device: Device,
) -> PageResult {
    let lines = read
        .lines
        .iter()
        .map(|l| Line {
            text: l.text.clone(),
            confidence: Some(l.confidence),
            row: l.row,
            quad: l.quad,
            words: l
                .words
                .iter()
                .map(|w| Word { text: w.text.clone(), confidence: w.confidence, quad: w.quad })
                .collect(),
            flags: if l.confidence < 0.9 { vec!["low_confidence".to_string()] } else { Vec::new() },
        })
        .collect();
    let id = if engine.name == OPENTHAI_PACK { "openthai" } else { "ppocr" };
    PageResult {
        page_index,
        source: Source::Ocr,
        engine: EngineInfo { id: id.into(), model: engine.name.clone(), device: device.name().into() },
        width,
        height,
        rotation: read.rotation,
        text: read.text.clone(),
        lines,
        warnings: Vec::new(),
    }
}

static PACKS: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Sets the app's own pack folder (the Android app, which has no environment to point INGODOCR_PACKS with).
pub fn set_pack_dir(dir: PathBuf) {
    let _ = PACKS.set(dir);
}

/// Folders packs are looked for in, in order: the folder `set_pack_dir` gave, INGODOCR_PACKS (the app points it at
/// its Models folder, where the person's downloaded models are put in place), `packs` beside the program, `%LOCALAPPDATA%\INGODOCR\packs`.
pub fn pack_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = PACKS.get().cloned().into_iter().collect();
    if let Some(p) = std::env::var_os("INGODOCR_PACKS") {
        dirs.push(PathBuf::from(p));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        dirs.push(dir.join("packs"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join("INGODOCR").join("packs"));
    }
    dirs
}

/// Where the OpenThai pack is: INGODOCR_OPENTHAI, else the pack folders (`pack_dirs`).
pub fn find_openthai() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("INGODOCR_OPENTHAI") {
        candidates.push(PathBuf::from(p));
    }
    candidates.extend(pack_dirs().into_iter().map(|d| d.join(OPENTHAI_PACK)));
    candidates.into_iter().find(|d| d.join("det.onnx").is_file() && d.join("rec.onnx").is_file())
}

/// Where a language's pack is, if it is installed.
pub fn find_pack(lang: Lang) -> Option<PathBuf> {
    if lang == Lang::Th {
        return find_openthai();
    }
    pack_dirs()
        .into_iter()
        .map(|d| d.join(lang.folder()))
        .find(|d| ["rec.onnx", "rec_dict.txt", "config.json"].iter().all(|f| d.join(f).is_file()))
}

/// Opens the engine for a language.
pub fn open(lang: Lang, threads: usize, device: Device) -> Result<OpenThai> {
    let Some(base) = find_openthai() else {
        bail!(
            "model {OPENTHAI_PACK} not found: INGODOCR does not ship it; download its files into the Models folder and rescan (or set INGODOCR_OPENTHAI)"
        )
    };
    if lang == Lang::Th {
        return OpenThai::open(&base, threads, device);
    }
    let Some(pack) = find_pack(lang) else { bail!("language pack {} ({}) is not installed", lang.folder(), lang.id()) };
    OpenThai::open_pack(&pack, &base, threads, device)
}
