// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! `ingodocr.exe --cli ...`: short commands, or one JSON request on stdin (as INGODVDO's CLI). Answers are JSON on
//! stdout; errors are JSON on stderr. Exit codes: 0 done, 1 failed, 2 wrong arguments. See docs/CLI.md.

use crate::ocr::{self, Job};
use anyhow::{Context, Result, bail};
use ingod_engine::Device;
use ingod_export::Format;
use serde_json::{Value, json};
use std::io::{IsTerminal, Read};
use std::path::PathBuf;

pub const HELP: &str = "INGODOCR - OCR for Thai and English (CPU by default, --fast for the GPU)

Usage:
  ingodocr.exe --cli ocr <picture>... [--to pdf,md,docx,xlsx,txt|all] [--out <folder>] [--merge] [--text] [--fast]
  ingodocr.exe --cli formats | doctor | version
  ingodocr.exe --cli            (one JSON request on stdin, e.g. {\"op\":\"ocr\",\"files\":[\"a.png\"],\"to\":\"pdf\"})
  ingodocr.exe --version | --help

Default exports: pdf,docx (beside each picture). --merge makes one document of all pictures.
Docs: docs/CLI.md";

/// Wrong arguments (exit code 2).
#[derive(Debug)]
pub struct Usage(pub String);

impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n\n{HELP}", self.0)
    }
}

impl std::error::Error for Usage {}

fn usage(msg: impl Into<String>) -> anyhow::Error {
    Usage(msg.into()).into()
}

pub fn print_error(error: &anyhow::Error) {
    eprintln!("{}", json!({ "ok": false, "error": format!("{error:#}") }));
}

fn emit(v: &impl serde::Serialize) -> Result<()> {
    println!("{}", serde_json::to_string(v)?);
    Ok(())
}

pub fn run(args: &[String]) -> Result<()> {
    if args.is_empty() {
        if std::io::stdin().is_terminal() {
            return Err(usage("Give a command, or pipe one JSON request into --cli."));
        }
        let mut input = Vec::new();
        std::io::stdin().take(1 << 20).read_to_end(&mut input)?;
        let request: Value = serde_json::from_slice(&input).context("Expected one JSON request on stdin")?;
        return run_json(&request);
    }
    match args[0].as_str() {
        "ocr" => run_ocr(&args[1..]),
        "formats" => emit(&json!({ "ok": true, "formats": Format::ALL.map(|f| f.ext()) })),
        "version" => emit(&json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") })),
        "doctor" => doctor(),
        other => Err(usage(format!("Unknown command '{other}'."))),
    }
}

fn run_ocr(args: &[String]) -> Result<()> {
    let mut job = Job { files: Vec::new(), formats: vec![Format::Pdf, Format::Docx], out: None, merge: false, device: Device::Cpu, threads: ingod_onnx::threads(8) };
    let mut text = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--to" => job.formats = Format::parse_list(it.next().ok_or_else(|| usage("--to needs a list"))?).map_err(|e| usage(e.to_string()))?,
            "--out" => job.out = Some(PathBuf::from(it.next().ok_or_else(|| usage("--out needs a folder"))?)),
            "--merge" => job.merge = true,
            "--text" => text = true,
            "--fast" | "--gpu" => job.device = Device::Gpu,
            "--threads" => job.threads = it.next().and_then(|n| n.parse().ok()).ok_or_else(|| usage("--threads needs a number"))?,
            flag if flag.starts_with("--") => return Err(usage(format!("Unknown option {flag}."))),
            file => job.files.push(PathBuf::from(file)),
        }
    }
    if job.files.is_empty() {
        return Err(usage("ocr needs at least one picture."));
    }
    emit(&ocr::run(&job, text)?)
}

fn run_json(req: &Value) -> Result<()> {
    match req.get("op").and_then(Value::as_str) {
        Some("ocr") => {
            let files: Vec<PathBuf> = req
                .get("files")
                .and_then(Value::as_array)
                .ok_or_else(|| usage("ocr needs \"files\": [...]"))?
                .iter()
                .filter_map(|v| v.as_str().map(PathBuf::from))
                .collect();
            let formats = match req.get("to") {
                Some(Value::String(s)) => Format::parse_list(s)?,
                Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(Format::parse).collect::<Result<_>>()?,
                _ => vec![Format::Pdf, Format::Docx],
            };
            let job = Job {
                files,
                formats,
                out: req.get("out").and_then(Value::as_str).map(PathBuf::from),
                merge: req.get("merge").and_then(Value::as_bool).unwrap_or(false),
                device: if req.get("fast").and_then(Value::as_bool).unwrap_or(false) { Device::Gpu } else { Device::Cpu },
                threads: req.get("threads").and_then(Value::as_u64).map_or(ingod_onnx::threads(8), |n| n as usize),
            };
            emit(&ocr::run(&job, req.get("text").and_then(Value::as_bool).unwrap_or(false))?)
        }
        Some("formats") => run(&["formats".into()]),
        Some("version") => run(&["version".into()]),
        Some("doctor") => doctor(),
        Some(other) => bail!(Usage(format!("Unknown op '{other}'."))),
        None => Err(usage("The request needs \"op\".")),
    }
}

/// What this install can do: model pack found, GPU build, threads.
fn doctor() -> Result<()> {
    let pack = ingod_engine::find_openthai();
    emit(&json!({
        "ok": pack.is_some(),
        "version": env!("CARGO_PKG_VERSION"),
        "openthai_pack": pack.map(|p| p.display().to_string()),
        "gpu_build": ingod_onnx::gpu_built(),
        "threads": ingod_onnx::threads(8),
        "formats": Format::ALL.map(|f| f.ext()),
    }))
}
