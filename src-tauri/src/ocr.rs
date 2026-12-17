// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! One OCR job: picture files in, a document and its exports out. The engine is opened once and reused for every
//! file (rapid scanning hands it one page after another).

use anyhow::{Context, Result, bail};
use ingod_contracts::DocumentResult;
use ingod_engine::{Device, OpenThai};
use ingod_export::Format;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub struct Job {
    pub files: Vec<PathBuf>,
    pub formats: Vec<Format>,
    /// Folder for the exports; default: beside each input.
    pub out: Option<PathBuf>,
    /// One document of all inputs (pages in the order given) instead of one per file.
    pub merge: bool,
    pub device: Device,
    pub threads: usize,
}

#[derive(Serialize)]
pub struct FileResult {
    pub input: String,
    pub pages: usize,
    pub lines: usize,
    pub seconds: f64,
    pub outputs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Serialize)]
pub struct Report {
    pub ok: bool,
    pub engine: String,
    pub device: String,
    pub credit: &'static str,
    pub results: Vec<FileResult>,
}

pub fn open_engine(device: Device, threads: usize) -> Result<OpenThai> {
    let Some(dir) = ingod_engine::find_openthai() else {
        bail!(
            "The Thai/English model pack ({}) is not installed. Put it in packs\\ beside ingodocr.exe or in %LOCALAPPDATA%\\INGODOCR\\packs, or set INGODOCR_OPENTHAI to its folder.",
            ingod_engine::OPENTHAI_PACK
        );
    };
    OpenThai::open(&dir, threads, device)
}

const PICTURES: [&str; 8] = ["png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp", "jfif"];

fn check_input(file: &Path) -> Result<()> {
    let ext = file.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    if ext == "pdf" {
        bail!("{}: reading PDF files comes in the next build (P1); scan or save the pages as pictures for now", file.display());
    }
    if !PICTURES.contains(&ext.as_str()) {
        bail!("{}: not a picture INGODOCR reads ({})", file.display(), PICTURES.join(", "));
    }
    Ok(())
}

pub fn run(job: &Job, with_text: bool) -> Result<Report> {
    if job.files.is_empty() {
        bail!("no input files");
    }
    for f in &job.files {
        check_input(f)?;
    }
    let engine = open_engine(job.device, job.threads)?;
    let device = engine.device();
    let mut results = Vec::new();
    let mut merged = (Vec::new(), Vec::new());
    for file in &job.files {
        let started = Instant::now();
        let img = ingod_imaging::load(file)?;
        let read = engine.read(&img).with_context(|| format!("reading {}", file.display()))?;
        let page = ingod_engine::to_page(&read, if job.merge { merged.0.len() } else { 0 }, img.width, img.height, device);
        let lines = page.lines.len();
        let text = with_text.then(|| page.text.clone());
        let mut outputs = Vec::new();
        if job.merge {
            merged.0.push(page);
            merged.1.push(img);
        } else {
            let doc = DocumentResult::new(file.display().to_string(), vec![page]);
            let dir = job.out.clone().unwrap_or_else(|| file.parent().map(Path::to_path_buf).unwrap_or_default());
            let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("page");
            outputs = ingod_export::write_all(&doc, &[img], &job.formats, &dir, stem)?.iter().map(|p| p.display().to_string()).collect();
        }
        results.push(FileResult { input: file.display().to_string(), pages: 1, lines, seconds: started.elapsed().as_secs_f64(), outputs, text });
    }
    if job.merge {
        let first = &job.files[0];
        let doc = DocumentResult::new(first.display().to_string(), merged.0);
        let dir = job.out.clone().unwrap_or_else(|| first.parent().map(Path::to_path_buf).unwrap_or_default());
        let stem = first.file_stem().and_then(|s| s.to_str()).unwrap_or("document");
        let outputs: Vec<String> = ingod_export::write_all(&doc, &merged.1, &job.formats, &dir, stem)?.iter().map(|p| p.display().to_string()).collect();
        if let Some(last) = results.last_mut() {
            last.outputs = outputs;
        }
    }
    Ok(Report {
        ok: true,
        engine: ingod_engine::OPENTHAI_PACK.to_string(),
        device: device.name().to_string(),
        credit: ingod_engine::openthai::CREDIT,
        results,
    })
}
