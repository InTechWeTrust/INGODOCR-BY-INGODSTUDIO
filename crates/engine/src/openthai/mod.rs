// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! OpenThai2.2-OCR-Text (Thai + English) in Rust: a DB line detector and CTC line recognizers on ONNX Runtime,
//! with OpenThai's own page logic (orientation, deskew, gap splitting, floating marks, loopless-font re-read, the ๙
//! judge, reading order, line filter). Output follows the reference runtime (`runtime/line_engine.py`); the parity
//! test compares the two on the pages in tests/fixtures.
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

pub mod config;
mod lines;
mod marks;
pub mod order;
mod page;

pub use config::Config;
pub use lines::{CharRead, LineRead, crop_line, flatten};
pub use page::{Dropped, Line, Read, Word};

use anyhow::{Context, Result};
use ingod_onnx::{Device, Model, Options};
use std::path::{Path, PathBuf};

/// Credit shown wherever this engine's output is shown.
pub const CREDIT: &str = "OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0)";

pub struct OpenThai {
    pub cfg: Config,
    /// The folder of the recognizer: the OpenThai pack itself, or a language pack read on its detector.
    pub dir: PathBuf,
    /// Pack folder name, shown as the engine's model.
    pub name: String,
    /// Who made the models, shown wherever the output is.
    pub credit: String,
    chars: Vec<String>,
    det: Model,
    rec: Model,
    rec2: Option<Model>,
    judge9: Option<Model>,
}

impl OpenThai {
    /// Opens the model folder (det.onnx, rec.onnx, rec_dict.txt, det.yml, config.json, rec2.onnx, judge9.onnx).
    pub fn open(dir: &Path, threads: usize, device: Device) -> Result<Self> {
        Self::build(Config::load(dir)?, dir, dir, CREDIT.to_string(), threads, device)
    }

    /// Opens a language pack (rec.onnx, rec_dict.txt, config.json) that reads pages with the OpenThai pack in
    /// `base`: its detector and page logic, without OpenThai's Thai-only second reader and ๙ judge. The pack's
    /// config.json overrides the base settings and names its models' makers in "credit".
    pub fn open_pack(pack: &Path, base: &Path, threads: usize, device: Device) -> Result<Self> {
        let mut cfg = Config::load(base)?;
        cfg.rec2_file.clear();
        cfg.judge9_file.clear();
        let own: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(pack.join("config.json")).context("config.json")?)
                .with_context(|| format!("config.json in {}", pack.display()))?;
        cfg.apply(&own);
        let credit = own.get("credit").and_then(|c| c.as_str()).unwrap_or_default();
        Self::build(cfg, base, pack, format!("{credit} · {CREDIT}"), threads, device)
    }

    fn build(cfg: Config, det_dir: &Path, dir: &Path, credit: String, threads: usize, device: Device) -> Result<Self> {
        let dict = std::fs::read_to_string(dir.join("rec_dict.txt")).context("rec_dict.txt")?;
        // CTC classes: 0 = blank, then the dictionary, then the space PaddleOCR appends.
        let mut chars = vec![String::new()];
        chars.extend(
            dict.split('\n').map(|c| c.strip_suffix('\r').unwrap_or(c)).filter(|c| !c.is_empty()).map(str::to_string),
        );
        chars.push(" ".to_string());
        let options = Options { threads, device, low_memory: cfg.low_memory };
        let open = |d: &Path, file: &str| {
            Model::open(&d.join(file), options).with_context(|| format!("{file} in {}", d.display()))
        };
        let optional = |file: &str| -> Result<Option<Model>> {
            if file.is_empty() || !dir.join(file).exists() { Ok(None) } else { open(dir, file).map(Some) }
        };
        Ok(Self {
            det: open(det_dir, "det.onnx")?,
            rec: open(dir, "rec.onnx")?,
            rec2: optional(&cfg.rec2_file)?,
            judge9: optional(&cfg.judge9_file)?,
            chars,
            dir: dir.to_path_buf(),
            name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            credit,
            cfg,
        })
    }

    pub fn device(&self) -> Device {
        self.rec.device
    }

    /// Classes the recognizer's dictionary gives (blank and space included), to check against the model.
    pub fn classes(&self) -> usize {
        self.chars.len()
    }
}
