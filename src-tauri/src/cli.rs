// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! `ingodocr.exe --cli ...`: short commands, or one JSON request on stdin (as INGODVDO's CLI). Answers are JSON on
//! stdout; errors are JSON on stderr. Exit codes: 0 done, 1 failed, 2 wrong arguments. See docs/CLI.md.

use crate::core::Core;
use crate::godo;
use crate::ocr::{self, Job};
use anyhow::{Context, Result, bail};
use ingod_engine::{Device, Lang};
use ingod_export::Format;
use serde_json::{Value, json};
use std::io::{IsTerminal, Read};
use std::path::PathBuf;

pub const HELP: &str = "INGODOCR - OCR for Thai, English, Chinese, Japanese and Korean (CPU by default, --fast for the GPU)

Usage:
  ingodocr.exe --cli ocr <pdf or picture>... [--to pdf,md,docx,xlsx,txt|all] [--out <folder>] [--merge] [--text] [--fast]
                                              [--lang th|zh-ja|ko]
  ingodocr.exe --cli formats | doctor | version | board
  ingodocr.exe --cli models [scan|remove <th|zh-ja|ko>]  (models: INGODOCR ships and downloads none; put the
                                              files from each owner's page in the Models folder, then scan)
  ingodocr.exe --cli godo <message>           (GODO, with its brain: GPT-6 Luna high by default)
  ingodocr.exe --cli skills                   (GODO's installed skills)
  ingodocr.exe --cli login                    (connect ChatGPT: prints a link and a code, waits for Allow)
  ingodocr.exe --watch                        (read the hot folders without a window)
  ingodocr.exe [files...]                     (open the window and read the files)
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
        "godo" if args.len() > 1 => run_json(&json!({ "op": "godo", "message": args[1..].join(" ") })),
        "board" => run_json(&json!({ "op": "board" })),
        "skills" => run_json(&json!({ "op": "skills" })),
        "login" => run_json(&json!({ "op": "chatgpt_login" })),
        "models" | "packs" => match (args.get(1).map(String::as_str), args.get(2)) {
            (None, _) => run_json(&json!({ "op": "packs" })),
            (Some("scan"), _) => run_json(&json!({ "op": "scan_models" })),
            (Some("remove"), Some(lang)) => run_json(&json!({ "op": "remove_pack", "lang": lang })),
            _ => Err(usage("models | models scan | models remove <th|zh-ja|ko>")),
        },
        other => Err(usage(format!("Unknown command '{other}'."))),
    }
}

fn run_ocr(args: &[String]) -> Result<()> {
    let mut job = Job {
        files: Vec::new(),
        formats: vec![Format::Pdf, Format::Docx],
        out: None,
        merge: false,
        lang: Lang::Th,
        device: Device::Cpu,
        threads: ingod_onnx::threads(8),
    };
    let mut text = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--to" => {
                job.formats = Format::parse_list(it.next().ok_or_else(|| usage("--to needs a list"))?)
                    .map_err(|e| usage(e.to_string()))?
            }
            "--out" => job.out = Some(PathBuf::from(it.next().ok_or_else(|| usage("--out needs a folder"))?)),
            "--merge" => job.merge = true,
            "--lang" => {
                job.lang = it.next().and_then(|l| Lang::parse(l)).ok_or_else(|| usage("--lang: th, zh-ja or ko"))?
            }
            "--text" => text = true,
            "--fast" | "--gpu" => job.device = Device::Gpu,
            "--threads" => {
                job.threads = it.next().and_then(|n| n.parse().ok()).ok_or_else(|| usage("--threads needs a number"))?
            }
            flag if flag.starts_with("--") => return Err(usage(format!("Unknown option {flag}."))),
            file => job.files.push(PathBuf::from(file)),
        }
    }
    if job.files.is_empty() {
        return Err(usage("ocr needs at least one PDF or picture."));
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
                Some(Value::Array(a)) => {
                    a.iter().filter_map(Value::as_str).map(Format::parse).collect::<Result<_>>()?
                }
                _ => vec![Format::Pdf, Format::Docx],
            };
            let job = Job {
                files,
                formats,
                out: req.get("out").and_then(Value::as_str).map(PathBuf::from),
                merge: req.get("merge").and_then(Value::as_bool).unwrap_or(false),
                lang: lang_of(req)?.unwrap_or(Lang::Th),
                device: if req.get("fast").and_then(Value::as_bool).unwrap_or(false) {
                    Device::Gpu
                } else {
                    Device::Cpu
                },
                threads: req.get("threads").and_then(Value::as_u64).map_or(ingod_onnx::threads(8), |n| n as usize),
            };
            emit(&ocr::run(&job, req.get("text").and_then(Value::as_bool).unwrap_or(false))?)
        }
        Some("formats") => run(&["formats".into()]),
        Some("version") => run(&["version".into()]),
        Some("doctor") => doctor(),
        Some("godo") => {
            let core = Core::open()?;
            let session = req.get("session").and_then(Value::as_str);
            let out = match (session, req.get("approve").and_then(Value::as_bool)) {
                (Some(s), Some(yes)) => godo::approve(&core, s, yes),
                _ => {
                    let msg =
                        req.get("message").and_then(Value::as_str).ok_or_else(|| usage("godo needs \"message\""))?;
                    godo::message(&core, session, msg, req.get("autopilot").and_then(Value::as_bool))
                }
            };
            emit(&json!({ "ok": out.outcome != "brain_trouble", "godo": out }))
        }
        Some("chatgpt_login") => {
            // Device sign-in, as Settings → GODO's brain → Connect: prints the link and code, waits up to 15 minutes.
            let _core = Core::open()?;
            ingod_brain::chatgpt::device_login(
                |code| {
                    let _ = emit(&json!({ "ok": true, "url": code.url, "code": code.code }));
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                },
                || false,
            )?;
            emit(&json!({ "ok": true, "signed_in": true, "identity": ingod_brain::chatgpt::identity() }))
        }
        Some("godo_sessions") => emit(&json!({ "ok": true, "sessions": godo::sessions(&*Core::open()?) })),
        Some("godo_open") => {
            let id = req.get("session").and_then(Value::as_str).ok_or_else(|| usage("godo_open needs \"session\""))?;
            emit(&json!({ "ok": true, "chat": godo::open(&*Core::open()?, id)? }))
        }
        Some("godo_delete") => {
            let id =
                req.get("session").and_then(Value::as_str).ok_or_else(|| usage("godo_delete needs \"session\""))?;
            godo::delete(&*Core::open()?, id)?;
            emit(&json!({ "ok": true, "deleted": id }))
        }
        Some("skills") => {
            emit(&json!({ "ok": true, "folder": crate::skills::folder()?, "skills": crate::skills::list()? }))
        }
        Some("install_skill") => {
            let path = req.get("path").and_then(Value::as_str).ok_or_else(|| usage("install_skill needs \"path\""))?;
            emit(&json!({ "ok": true, "installed": crate::skills::install_from(std::path::Path::new(path))? }))
        }
        Some("uninstall_skill") => {
            let name =
                req.get("name").and_then(Value::as_str).ok_or_else(|| usage("uninstall_skill needs \"name\""))?;
            crate::skills::uninstall(name)?;
            emit(&json!({ "ok": true, "uninstalled": name }))
        }
        Some("install_default_skills") => emit(&json!({ "ok": true, "installed": crate::skills::install_defaults()? })),
        Some("get_settings") => emit(&json!({ "ok": true, "settings": Core::open()?.settings() })),
        Some("save_settings") => {
            let core = Core::open()?;
            let mut merged = serde_json::to_value(core.settings())?;
            if let (Some(m), Some(new)) = (merged.as_object_mut(), req.get("settings").and_then(Value::as_object)) {
                m.extend(new.clone());
            }
            emit(&json!({ "ok": true, "settings": core.save_settings(serde_json::from_value(merged)?)? }))
        }
        Some("packs") => {
            emit(&json!({ "ok": true, "models_dir": crate::packs::root(), "packs": crate::packs::state() }))
        }
        Some("scan_models") => {
            let mut out = crate::packs::scan()?;
            out["ok"] = true.into();
            out["models_dir"] = json!(crate::packs::root());
            emit(&out)
        }
        Some("remove_pack") => {
            let lang = lang_of(req)?.ok_or_else(|| usage("remove_pack needs \"lang\""))?;
            let core = Core::open()?;
            crate::packs::remove(&core, lang)?;
            emit(&json!({ "ok": true, "lang": lang.id(), "removed": true }))
        }
        Some(
            op @ ("board" | "read_files" | "document" | "search" | "export" | "save_text" | "rename" | "cancel_job"
            | "delete_document" | "skill_read"),
        ) => {
            let core = Core::open()?;
            let _ = op;
            emit(&json!({ "ok": true, "result": godo::tool(&core, req)? }))
        }
        Some(other) => bail!(Usage(format!("Unknown op '{other}'."))),
        None => Err(usage("The request needs \"op\".")),
    }
}

/// The request's "lang", if any (an unknown one is a usage error).
fn lang_of(req: &Value) -> Result<Option<Lang>> {
    match req.get("lang").and_then(Value::as_str) {
        None => Ok(None),
        Some(l) => Lang::parse(l).map(Some).ok_or_else(|| usage(format!("Unknown language '{l}': th, zh-ja or ko."))),
    }
}

/// `ingodocr.exe --watch`: the hot folders of the settings, without a window, until the process is stopped
/// (for an office computer that receives a copier's scans). One line of JSON per finished job.
pub fn watch() -> Result<()> {
    let core = Core::open()?;
    let folders = core.settings().hot_folders;
    if folders.is_empty() {
        bail!(
            "No hot folders. Add one in the window (Settings), or: {{\"op\":\"save_settings\",\"settings\":{{\"hot_folders\":[\"D:\\\\Scans\"]}}}}"
        );
    }
    emit(&json!({ "ok": true, "watching": folders }))?;
    core.set_notify(std::sync::Arc::new(|event: &str, payload: Value| {
        if event == "job" && matches!(payload["state"].as_str(), Some("done" | "failed" | "cancelled")) {
            println!("{payload}");
        }
    }));
    crate::folders::watch(std::sync::Arc::clone(&core));
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}

/// What this install can do: model pack found, GPU build, threads.
fn doctor() -> Result<()> {
    let pack = ingod_engine::find_openthai();
    emit(&json!({
        "ok": pack.is_some() && ingod_docio::pdf_ready(),
        "version": env!("CARGO_PKG_VERSION"),
        "openthai_pack": pack.map(|p| p.display().to_string()),
        "packs": crate::packs::state(),
        "models_dir": crate::packs::root().display().to_string(),
        "pdf_ready": ingod_docio::pdf_ready(),
        "data": crate::store::data_dir().display().to_string(),
        "gpu_build": ingod_onnx::gpu_built(),
        "threads": ingod_onnx::threads(8),
        "formats": Format::ALL.map(|f| f.ext()),
    }))
}
