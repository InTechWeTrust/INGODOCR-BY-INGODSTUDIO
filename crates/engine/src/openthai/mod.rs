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
    pub dir: PathBuf,
    chars: Vec<String>,
    det: Model,
    rec: Model,
    rec2: Option<Model>,
    judge9: Option<Model>,
}

impl OpenThai {
    /// Opens the model folder (det.onnx, rec.onnx, rec_dict.txt, det.yml, config.json, rec2.onnx, judge9.onnx).
    pub fn open(dir: &Path, threads: usize, device: Device) -> Result<Self> {
        let cfg = Config::load(dir)?;
        let dict = std::fs::read_to_string(dir.join("rec_dict.txt")).context("rec_dict.txt")?;
        // CTC classes: 0 = blank, then the dictionary, then the space PaddleOCR appends.
        let mut chars = vec![String::new()];
        chars.extend(dict.split('\n').filter(|c| !c.is_empty()).map(str::to_string));
        chars.push(" ".to_string());
        let options = Options { threads, device, low_memory: cfg.low_memory };
        let open = |file: &str| Model::open(&dir.join(file), options).with_context(|| format!("{file} in {}", dir.display()));
        let optional = |file: &str| -> Result<Option<Model>> {
            if file.is_empty() || !dir.join(file).exists() { Ok(None) } else { open(file).map(Some) }
        };
        Ok(Self {
            det: open("det.onnx")?,
            rec: open("rec.onnx")?,
            rec2: optional(&cfg.rec2_file)?,
            judge9: optional(&cfg.judge9_file)?,
            chars,
            dir: dir.to_path_buf(),
            cfg,
        })
    }

    pub fn device(&self) -> Device {
        self.rec.device
    }
}
