// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! A read page and a read document.

use serde::{Deserialize, Serialize};

/// A point in the page picture, in pixels of the picture as the user gave it.
pub type Point = [f64; 2];
/// Four corners: top-left, top-right, bottom-right, bottom-left.
pub type Quad = [Point; 4];

/// Where a page's text came from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    #[default]
    Ocr,
    /// The PDF's own text layer.
    Digital,
    /// Text layer for part of the page, OCR for the rest.
    Hybrid,
    /// Changed by the person after reading.
    Edited,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub text: String,
    pub confidence: f64,
    pub quad: Quad,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub text: String,
    /// The engine's own confidence, 0..1; `None` when the engine gives none (not zero).
    pub confidence: Option<f64>,
    /// Row index in reading order (lines of one row share it).
    pub row: usize,
    pub quad: Quad,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<Word>,
    /// Marks for review, such as "low_confidence", "number", "judge9".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EngineInfo {
    pub id: String,
    pub model: String,
    pub device: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PageResult {
    pub page_index: usize,
    pub source: Source,
    pub engine: EngineInfo,
    pub width: usize,
    pub height: usize,
    /// Degrees the page was turned clockwise before reading (0, 90, 180, 270).
    pub rotation: u32,
    /// Lines in reading order joined by newlines.
    pub text: String,
    pub lines: Vec<Line>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DocumentResult {
    pub schema_version: u32,
    /// The file that was read (as given).
    pub source_file: String,
    pub pages: Vec<PageResult>,
}

impl DocumentResult {
    pub fn new(source_file: impl Into<String>, pages: Vec<PageResult>) -> Self {
        Self { schema_version: crate::SCHEMA_VERSION, source_file: source_file.into(), pages }
    }

    /// Every page's text, pages apart by a form feed.
    pub fn text(&self) -> String {
        self.pages.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n\u{c}\n")
    }
}
