// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The few settings INGODOCR has (plan §13.4), kept in settings.json in the data folder. Anything missing or
//! unreadable falls back to the defaults, so a damaged file never stops the app.

use anyhow::Result;
use ingod_export::Format;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Screen language: "th" or "en".
    pub ui_lang: String,
    /// "cpu" (normal) or "gpu" (fast mode; only offered in a GPU build).
    pub mode: String,
    /// Document language: "th" (Thai + English), "zh-ja" (Chinese + Japanese + English), "ko" (Korean + English).
    pub doc_lang: String,
    /// Formats written after each read, and the default of the export buttons.
    pub formats: Vec<String>,
    /// Write the formats as soon as a document is read.
    pub auto_export: bool,
    /// Where exports go.
    pub output: String,
    /// Days to keep read documents inside INGODOCR (0 = keep).
    pub keep_days: u32,
    /// Folders a scanner or copier saves into ("scan to folder"); new files are read and moved to `done`.
    pub hot_folders: Vec<String>,
    /// Pictures from several files become one document (rapid scanning of a stack).
    pub merge_drops: bool,
    pub brain: ingod_brain::Settings,
    /// GODO's own brain (the list under its header): "settings" (as Settings → GODO's brain), "off", "local" or
    /// "chatgpt" with a model and effort of its own.
    pub godo_brain: GodoBrain,
    /// The person closed the "GODO can use a brain" notice: do not show it again.
    pub brain_notice_closed: bool,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ui_lang: "th".into(),
            mode: "cpu".into(),
            doc_lang: "th".into(),
            formats: vec!["pdf".into(), "docx".into()],
            auto_export: true,
            output: default_output().display().to_string(),
            keep_days: 30,
            hot_folders: Vec::new(),
            merge_drops: false,
            brain: ingod_brain::Settings::default(),
            godo_brain: GodoBrain::default(),
            brain_notice_closed: false,
            theme: "light".into(),
        }
    }
}

/// Documents\INGODOCR (the person's own Documents folder).
#[cfg(not(target_os = "android"))]
pub fn default_output() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    home.join("Documents").join("INGODOCR")
}

/// Android: the phone's Documents/INGODOCR, which file managers show (Android 11 and newer let an app write its
/// own files there); on older Android, or if it cannot be made, a folder in the app's own data.
#[cfg(target_os = "android")]
pub fn default_output() -> PathBuf {
    let shared = PathBuf::from("/storage/emulated/0/Documents/INGODOCR");
    if std::fs::create_dir_all(&shared).is_ok() {
        return shared;
    }
    crate::store::data_dir().join("out")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GodoBrain {
    pub source: String,
    pub model: String,
    pub effort: String,
}

impl Default for GodoBrain {
    fn default() -> Self {
        Self { source: "settings".into(), model: String::new(), effort: String::new() }
    }
}

impl Settings {
    pub fn load(root: &Path) -> Self {
        std::fs::read(root.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Settings>(&b).ok())
            .unwrap_or_default()
            .fixed()
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        crate::store::write_atomic(&root.join("settings.json"), &serde_json::to_vec_pretty(&self.clone().fixed())?)
    }

    /// Values brought back into range.
    pub fn fixed(mut self) -> Self {
        if !matches!(self.ui_lang.as_str(), "th" | "en") {
            self.ui_lang = "th".into();
        }
        self.doc_lang = self.lang().id().to_string();
        if self.mode != "gpu" || !ingod_onnx::gpu_built() {
            self.mode = "cpu".into();
        }
        self.formats.retain(|f| Format::parse(f).is_ok());
        self.formats.dedup();
        if self.formats.is_empty() {
            self.formats = vec!["pdf".into(), "docx".into()];
        }
        if self.output.trim().is_empty() {
            self.output = default_output().display().to_string();
        }
        self.hot_folders.retain(|f| !f.trim().is_empty());
        self.hot_folders.dedup();
        if !matches!(self.godo_brain.source.as_str(), "settings" | "off" | "local" | "chatgpt") {
            self.godo_brain = GodoBrain::default();
        }
        if !matches!(self.brain.effort.as_str(), "low" | "medium" | "high") {
            self.brain.effort = "high".into();
        }
        if !matches!(self.theme.as_str(), "light" | "dark") {
            self.theme = "light".into();
        }
        self
    }

    pub fn formats(&self) -> Vec<Format> {
        self.formats.iter().filter_map(|f| Format::parse(f).ok()).collect()
    }

    pub fn lang(&self) -> ingod_engine::Lang {
        ingod_engine::Lang::parse(&self.doc_lang).unwrap_or(ingod_engine::Lang::Th)
    }

    pub fn device(&self) -> ingod_engine::Device {
        if self.mode == "gpu" { ingod_engine::Device::Gpu } else { ingod_engine::Device::Cpu }
    }

    pub fn output_dir(&self) -> PathBuf {
        PathBuf::from(&self.output)
    }
}
