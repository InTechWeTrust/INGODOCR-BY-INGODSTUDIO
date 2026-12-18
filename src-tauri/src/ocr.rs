// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Reading files with the engine, shared by the window's queue and the CLI. The engine is opened once and reused
//! for every page (rapid scanning hands it one page after another).

use anyhow::{Context, Result, bail};
use ingod_contracts::{DocumentResult, PageResult};
use ingod_engine::{Device, Lang, OpenThai};
use ingod_export::Format;
use ingod_imaging::Image;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub fn open_engine(lang: Lang, device: Device, threads: usize) -> Result<OpenThai> {
    if ingod_engine::find_openthai().is_none() {
        bail!(
            "The Thai/English model ({}) is not in the Models folder. INGODOCR does not ship or download models: download its files from https://huggingface.co/iapp/OpenThai2.2-OCR-Text-20261127 into the Models folder, then Settings → Models → Rescan (or ingodocr.exe --cli, {{\"op\":\"scan_models\"}}).",
            ingod_engine::OPENTHAI_PACK
        );
    }
    if ingod_engine::find_pack(lang).is_none() {
        bail!(
            "The {} model is not in the Models folder: download its files from {} into the Models folder, then Settings → Models → Rescan.",
            lang.id(),
            ingod_packs::model(lang).page()
        );
    }
    ingod_engine::open(lang, threads, device)
}

/// Reads every page of a picture or PDF: `each(index, total, picture, page)`; page indexes start at `first`.
pub fn read_file(
    engine: &OpenThai,
    path: &Path,
    first: usize,
    mut each: impl FnMut(usize, usize, Image, PageResult) -> Result<()>,
) -> Result<usize> {
    let device = engine.device();
    ingod_docio::for_each_page(path, |i, total, img| {
        let read = engine.read(&img).with_context(|| format!("reading page {} of {}", i + 1, path.display()))?;
        let page = ingod_engine::to_page(engine, &read, first + i, img.width, img.height, device);
        each(i, total, img, page)
    })
}

/// A CLI job: files in, exports out.
pub struct Job {
    pub files: Vec<PathBuf>,
    pub formats: Vec<Format>,
    /// Folder for the exports; default: beside each input.
    pub out: Option<PathBuf>,
    /// One document of all inputs (pages in the order given) instead of one per file.
    pub merge: bool,
    pub lang: Lang,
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
    pub credit: String,
    pub results: Vec<FileResult>,
}

fn stem(file: &Path, fallback: &str) -> String {
    file.file_stem().and_then(|s| s.to_str()).unwrap_or(fallback).to_string()
}

fn folder(out: &Option<PathBuf>, file: &Path) -> PathBuf {
    out.clone().unwrap_or_else(|| file.parent().map(Path::to_path_buf).unwrap_or_default())
}

fn paths(list: Vec<PathBuf>) -> Vec<String> {
    list.iter().map(|p| p.display().to_string()).collect()
}

pub fn run(job: &Job, with_text: bool) -> Result<Report> {
    if job.files.is_empty() {
        bail!("no input files");
    }
    for f in &job.files {
        ingod_docio::kind(f)?;
        if !f.is_file() {
            bail!("{}: file not found", f.display());
        }
    }
    let engine = open_engine(job.lang, job.device, job.threads)?;
    let mut results = Vec::new();
    let (mut all_pages, mut all_images) = (Vec::new(), Vec::new());
    for file in &job.files {
        let started = Instant::now();
        let (mut pages, mut images) = (Vec::new(), Vec::new());
        let first = if job.merge { all_pages.len() } else { 0 };
        read_file(&engine, file, first, |_, _, img, page| {
            images.push(img);
            pages.push(page);
            Ok(())
        })?;
        let lines = pages.iter().map(|p| p.lines.len()).sum();
        let text = with_text.then(|| pages.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n\u{c}\n"));
        let n = pages.len();
        let mut outputs = Vec::new();
        if job.merge {
            all_pages.extend(pages);
            all_images.extend(images);
        } else {
            let doc = DocumentResult::new(file.display().to_string(), pages);
            outputs = paths(ingod_export::write_all(
                &doc,
                &images,
                &job.formats,
                &folder(&job.out, file),
                &stem(file, "page"),
            )?);
        }
        results.push(FileResult {
            input: file.display().to_string(),
            pages: n,
            lines,
            seconds: started.elapsed().as_secs_f64(),
            outputs,
            text,
        });
    }
    if job.merge {
        let first = &job.files[0];
        let doc = DocumentResult::new(first.display().to_string(), all_pages);
        let outputs = paths(ingod_export::write_all(
            &doc,
            &all_images,
            &job.formats,
            &folder(&job.out, first),
            &stem(first, "document"),
        )?);
        if let Some(last) = results.last_mut() {
            last.outputs = outputs;
        }
    }
    Ok(Report {
        ok: true,
        engine: engine.name.clone(),
        device: engine.device().name().to_string(),
        credit: engine.credit.clone(),
        results,
    })
}
