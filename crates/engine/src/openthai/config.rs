// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! OpenThai's settings: line_engine.DEFAULTS, then det.yml's PostProcess thresholds, then config.json.
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

use anyhow::{Context, Result};
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Det {
    pub limit: f64,
    pub thresh: f64,
    pub box_thresh: f64,
    pub unclip: f64,
    pub min_size: f64,
    pub max_candidates: usize,
    pub v_pad: f64,
    pub short_pad: f64,
    pub rescan_below: f64,
    pub rescan_target: f64,
    pub rescan_max: f64,
    pub split_gap: f64,
}

#[derive(Clone, Debug)]
pub struct Rec {
    pub height: usize,
    pub max_w: usize,
    pub batch: usize,
    pub drop_below: f64,
    pub min_chars: usize,
    pub min_chars_digits: Option<usize>,
    pub min_chars_digits_height: f64,
    pub min_chars_latin: bool,
    pub junk_below: f64,
    pub junk_invalid: f64,
    /// Standard PaddleOCR input (colour, no clean-up) for a stock PP-OCR recognizer; OpenThai's own reads grey,
    /// flattened crops.
    pub plain: bool,
    /// Adds a space between two characters when the space class reached this probability in the frames between
    /// them (0 = off; for recognizers that rarely output the space themselves).
    pub space_hint: f64,
}

#[derive(Clone, Debug)]
pub struct Ori {
    pub enabled: bool,
    pub sample: usize,
    pub flip_below: f64,
    pub flip_margin: f64,
    pub deskew_above: f64,
}

#[derive(Clone, Debug)]
pub struct Marks {
    pub enabled: bool,
    pub max_gap: f64,
    pub max_ext: f64,
    pub max_height: f64,
    pub margin: f64,
    pub page_share: f64,
    pub page_min: f64,
    pub keep_base: bool,
}

#[derive(Clone, Debug)]
pub struct Cols {
    pub list_rep: f64,
    pub list_facing: f64,
    pub list_max_w: f64,
    pub list_enum: f64,
}

#[derive(Clone, Debug)]
pub struct Join {
    pub thai_no_space: bool,
    pub decimal_comma: bool,
    pub paragraphs: bool,
    pub paragraph_gap: f64,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub det: Det,
    pub rec: Rec,
    pub ori: Ori,
    pub marks: Marks,
    pub cols: Cols,
    pub join: Join,
    pub rec2_file: String,
    pub rec2_min_mixed: usize,
    pub judge9_file: String,
    pub judge9_threshold: f64,
    pub low_memory: bool,
    /// Thai clean-up of every reading (canonical order, script fixes). Off for the CJK packs.
    pub thai_text: bool,
    /// Text may run in columns (Chinese, Japanese): tall boxes are columns read top to bottom, right to left, and
    /// the page is never turned for them.
    pub vertical_text: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            det: Det {
                limit: 1280.0,
                thresh: 0.3,
                box_thresh: 0.6,
                unclip: 1.5,
                min_size: 3.0,
                max_candidates: 3000,
                v_pad: 0.0,
                short_pad: 0.0,
                rescan_below: 0.0,
                rescan_target: 20.0,
                rescan_max: 3200.0,
                split_gap: 1.2,
            },
            rec: Rec {
                height: 48,
                max_w: 3200,
                batch: 16,
                drop_below: 0.0,
                min_chars: 1,
                min_chars_digits: None,
                min_chars_digits_height: 0.0,
                min_chars_latin: false,
                junk_below: 0.0,
                junk_invalid: 1.0,
                plain: false,
                space_hint: 0.0,
            },
            ori: Ori { enabled: true, sample: 8, flip_below: 0.8, flip_margin: 0.15, deskew_above: 2.5 },
            marks: Marks {
                enabled: true,
                max_gap: 0.35,
                max_ext: 0.9,
                max_height: 0.9,
                margin: 0.0,
                page_share: 0.25,
                page_min: 3.0,
                keep_base: true,
            },
            cols: Cols { list_rep: 0.6, list_facing: 0.0, list_max_w: 10.0, list_enum: 0.0 },
            join: Join { thai_no_space: false, decimal_comma: false, paragraphs: false, paragraph_gap: 1.0 },
            rec2_file: String::new(),
            rec2_min_mixed: 1,
            judge9_file: String::new(),
            judge9_threshold: 0.95,
            low_memory: false,
            thai_text: true,
            vertical_text: false,
        }
    }
}

/// The PostProcess block's flat `key: value` numbers of a PaddleX inference.yml.
fn yaml_postprocess(text: &str) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let mut inside = false;
    for raw in text.split('\n') {
        if raw.starts_with("PostProcess:") {
            inside = true;
            continue;
        }
        if inside && !raw.is_empty() && !raw.starts_with(' ') {
            break;
        }
        if !inside {
            continue;
        }
        if let Some((k, v)) = raw.trim().split_once(':')
            && let Ok(n) = v.trim().parse::<f64>()
        {
            out.push((k.trim().to_string(), n));
        }
    }
    out
}

fn num(v: &Value, key: &str, into: &mut f64) {
    if let Some(n) = v.get(key).and_then(Value::as_f64) {
        *into = n;
    }
}

fn int(v: &Value, key: &str, into: &mut usize) {
    if let Some(n) = v.get(key).and_then(Value::as_f64) {
        *into = n as usize;
    }
}

fn flag(v: &Value, key: &str, into: &mut bool) {
    if let Some(b) = v.get(key).and_then(Value::as_bool) {
        *into = b;
    }
}

fn text(v: &Value, key: &str, into: &mut String) {
    if let Some(s) = v.get(key).and_then(Value::as_str) {
        *into = s.to_string();
    }
}

impl Config {
    pub fn load(dir: &Path) -> Result<Self> {
        let mut c = Self::default();
        if let Ok(yml) = std::fs::read_to_string(dir.join("det.yml")) {
            for (k, v) in yaml_postprocess(&yml) {
                match k.as_str() {
                    "thresh" => c.det.thresh = v,
                    "box_thresh" => c.det.box_thresh = v,
                    "unclip_ratio" => c.det.unclip = v,
                    _ => {}
                }
            }
        }
        if let Ok(json) = std::fs::read_to_string(dir.join("config.json")) {
            let v: Value = serde_json::from_str(&json).context("config.json")?;
            c.apply(&v);
        }
        Ok(c)
    }

    /// Overrides in config.json's shape ({"det": {...}, "rec": {...}, ...}).
    pub fn apply(&mut self, v: &Value) {
        if let Some(d) = v.get("det") {
            let t = &mut self.det;
            for (k, f) in [
                ("limit", &mut t.limit),
                ("thresh", &mut t.thresh),
                ("box_thresh", &mut t.box_thresh),
                ("unclip", &mut t.unclip),
                ("min_size", &mut t.min_size),
                ("v_pad", &mut t.v_pad),
                ("short_pad", &mut t.short_pad),
                ("rescan_below", &mut t.rescan_below),
                ("rescan_target", &mut t.rescan_target),
                ("rescan_max", &mut t.rescan_max),
                ("split_gap", &mut t.split_gap),
            ] {
                num(d, k, f);
            }
            int(d, "max_candidates", &mut t.max_candidates);
        }
        if let Some(r) = v.get("rec") {
            let t = &mut self.rec;
            int(r, "height", &mut t.height);
            int(r, "max_w", &mut t.max_w);
            int(r, "batch", &mut t.batch);
            int(r, "min_chars", &mut t.min_chars);
            for (k, f) in [
                ("drop_below", &mut t.drop_below),
                ("min_chars_digits_height", &mut t.min_chars_digits_height),
                ("junk_below", &mut t.junk_below),
                ("junk_invalid", &mut t.junk_invalid),
                ("space_hint", &mut t.space_hint),
            ] {
                num(r, k, f);
            }
            if let Some(n) = r.get("min_chars_digits") {
                t.min_chars_digits = n.as_f64().map(|n| n as usize);
            }
            flag(r, "min_chars_latin", &mut t.min_chars_latin);
            flag(r, "plain", &mut t.plain);
        }
        if let Some(o) = v.get("ori") {
            flag(o, "enabled", &mut self.ori.enabled);
            int(o, "sample", &mut self.ori.sample);
            num(o, "flip_below", &mut self.ori.flip_below);
            num(o, "flip_margin", &mut self.ori.flip_margin);
            num(o, "deskew_above", &mut self.ori.deskew_above);
        }
        if let Some(m) = v.get("marks") {
            let t = &mut self.marks;
            flag(m, "enabled", &mut t.enabled);
            flag(m, "keep_base", &mut t.keep_base);
            for (k, f) in [
                ("max_gap", &mut t.max_gap),
                ("max_ext", &mut t.max_ext),
                ("max_height", &mut t.max_height),
                ("margin", &mut t.margin),
                ("page_share", &mut t.page_share),
                ("page_min", &mut t.page_min),
            ] {
                num(m, k, f);
            }
        }
        if let Some(cl) = v.get("cols") {
            num(cl, "list_rep", &mut self.cols.list_rep);
            num(cl, "list_facing", &mut self.cols.list_facing);
            num(cl, "list_max_w", &mut self.cols.list_max_w);
            num(cl, "list_enum", &mut self.cols.list_enum);
        }
        if let Some(j) = v.get("join") {
            flag(j, "thai_no_space", &mut self.join.thai_no_space);
            flag(j, "decimal_comma", &mut self.join.decimal_comma);
            flag(j, "paragraphs", &mut self.join.paragraphs);
            num(j, "paragraph_gap", &mut self.join.paragraph_gap);
        }
        if let Some(r2) = v.get("rec2") {
            text(r2, "file", &mut self.rec2_file);
            int(r2, "min_mixed", &mut self.rec2_min_mixed);
        }
        if let Some(j9) = v.get("judge9") {
            text(j9, "file", &mut self.judge9_file);
            num(j9, "threshold", &mut self.judge9_threshold);
        }
        flag(v, "thai_text", &mut self.thai_text);
        flag(v, "vertical_text", &mut self.vertical_text);
        if let Some(rt) = v.get("runtime") {
            flag(rt, "ort_low_memory", &mut self.low_memory);
        }
    }
}
