// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! INGODOCR developer tasks, in Rust (the repository has no Python):
//!   cargo xtask check            code rules: files <= 1,500 lines, licence header, no .py files, other programs
//!                                started only through crates/process
//!   cargo xtask bench [--fast] [--lang zh-ja|ko]
//!                                seconds per page on tests/fixtures (CPU, or the GPU when built with --features gpu);
//!                                Thai pages for Thai, cjk_* pages for the language packs
//!   cargo xtask models <folder>  puts model files downloaded from their owners' pages in place (point INGODOCR_PACKS at it)
//! Parity with the reference runtime is a test: `cargo test -p ingod-engine --release --test parity`.

use anyhow::{Result, bail};
use std::path::{Path, PathBuf};
use std::time::Instant;

const MAX_LINES: usize = 1500;
const HEADER: &str = "// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1.";
const SKIP_DIRS: [&str; 6] = ["target", ".git", "node_modules", "gen", "dist", "fixtures"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("workspace root").to_path_buf()
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(&p, out);
            }
        } else {
            out.push(p);
        }
    }
}

/// `*` matches anything (folders too), case ignored: the rule `.quarantine` and its hooks use.
fn glob(pattern: &[u8], name: &[u8]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some((b'*', rest)) => (0..=name.len()).any(|i| glob(rest, &name[i..])),
        Some((c, rest)) => name.first().is_some_and(|n| n.eq_ignore_ascii_case(c)) && glob(rest, &name[1..]),
    }
}

/// Files git tracks that are on the quarantine list (they must never go into git or onto GitHub).
fn quarantined(root: &Path) -> Result<Vec<String>> {
    let Ok(list) = std::fs::read_to_string(root.join(".quarantine")) else { return Ok(Vec::new()) };
    let patterns: Vec<String> = list
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| if l.ends_with('/') { format!("{l}*") } else { l.to_string() })
        .collect();
    let out = std::process::Command::new("git").arg("ls-files").current_dir(root).output()?;
    let tracked = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(tracked
        .lines()
        .filter(|f| patterns.iter().any(|p| glob(p.as_bytes(), f.as_bytes())))
        .map(|f| format!("{f}: on the quarantine list (.quarantine): remove it from git (git rm --cached)"))
        .collect())
}

fn check() -> Result<()> {
    let root = root();
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut problems = quarantined(&root)?;
    let mut counted = 0;
    for f in &files {
        let rel = f.strip_prefix(&root).unwrap_or(f).to_string_lossy().replace('\\', "/");
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
        if matches!(ext, "py" | "pyw" | "ipynb") {
            problems.push(format!("{rel}: Python file (the repository has no Python; see docs/PLAN.md §18.4)"));
            continue;
        }
        if !matches!(ext, "rs" | "ps1" | "toml" | "md" | "nsh" | "html" | "css" | "js" | "json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        counted += 1;
        let lines = text.lines().count();
        if lines > MAX_LINES && !rel.starts_with("tests/golden/") {
            problems.push(format!("{rel}: {lines} lines (cap {MAX_LINES}): split it by concern"));
        }
        if ext == "rs" {
            if !text.starts_with(HEADER) {
                problems.push(format!("{rel}: missing the licence header line"));
            }
            let spawns = text.contains("Command::new") || text.contains("process::Command");
            if spawns && !rel.starts_with("crates/process/") && !rel.starts_with("xtask/") {
                problems.push(format!(
                    "{rel}: starts a program itself; use crates/process (no console window, ends with the app)"
                ));
            }
        }
    }
    if problems.is_empty() {
        println!(
            "check: {counted} files ok (<= {MAX_LINES} lines, headers, no Python, programs only via crates/process, nothing quarantined)"
        );
        return Ok(());
    }
    for p in &problems {
        eprintln!("check: {p}");
    }
    bail!("{} problem(s)", problems.len())
}

fn bench(fast: bool, lang: ingod_engine::Lang) -> Result<()> {
    let device = if fast { ingod_onnx::Device::Gpu } else { ingod_onnx::Device::Cpu };
    let threads = ingod_onnx::threads(8);
    let engine = ingod_engine::open(lang, threads, device)?;
    let mut pages = Vec::new();
    walk(&root().join("tests/fixtures"), &mut pages);
    // Thai pages for Thai; cjk_ko for Korean; the other cjk_ pages for Chinese + Japanese
    let wanted = |name: &str| match lang {
        ingod_engine::Lang::Th => !name.starts_with("cjk_"),
        ingod_engine::Lang::Ko => name.starts_with("cjk_ko"),
        ingod_engine::Lang::ZhJa => name.starts_with("cjk_") && !name.starts_with("cjk_ko"),
    };
    pages.retain(|p| {
        p.extension().is_some_and(|e| e == "png") && p.file_name().is_some_and(|n| wanted(&n.to_string_lossy()))
    });
    pages.sort();
    let imgs: Vec<_> = pages.iter().map(|p| ingod_imaging::load(p)).collect::<Result<_>>()?;
    // warm-up: one pass over every page (the first run of a shape builds its kernels; GPUs pay most)
    for img in &imgs {
        engine.read(img)?;
    }
    let mut total = 0.0;
    for (p, img) in pages.iter().zip(&imgs) {
        let t = Instant::now();
        let read = engine.read(img)?;
        let s = t.elapsed().as_secs_f64();
        total += s;
        println!(
            "{:<20} {:>4}x{:<4} {:>3} lines {:>7.3} s",
            p.file_name().unwrap().to_string_lossy(),
            img.width,
            img.height,
            read.lines.len(),
            s
        );
    }
    println!(
        "bench: {} on {}, {threads} threads: {:.3} s per page ({} pages)",
        engine.name,
        device.name(),
        total / pages.len().max(1) as f64,
        pages.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => check(),
        Some("bench") => {
            let lang = args
                .iter()
                .position(|a| a == "--lang")
                .and_then(|i| args.get(i + 1))
                .map(|l| ingod_engine::Lang::parse(l));
            let lang = match lang {
                None => ingod_engine::Lang::Th,
                Some(Some(l)) => l,
                Some(None) => bail!("--lang: th, zh-ja or ko"),
            };
            bench(args.iter().any(|a| a == "--fast" || a == "--gpu"), lang)
        }
        Some("models") => {
            // The models are not in this repository and INGODOCR downloads none: put the files from each owner's
            // page (links below) in a folder, and this puts them in place there, as the app's Rescan does.
            let Some(dir) = args.get(1) else { bail!("usage: cargo xtask models <folder>") };
            let s = ingod_packs::scan(Path::new(dir))?;
            for lang in &s.installed {
                println!("models: {} put in place", lang.id());
            }
            for (lang, missing) in &s.waiting {
                println!("models: {} still needs {}", lang.id(), missing.join(", "));
            }
            for m in &ingod_packs::MODELS {
                if !Path::new(dir).join(m.folder()).is_dir() {
                    println!("models: {} not there; download from {}", m.lang.id(), m.page());
                    for f in m.files {
                        println!("  {}", m.url(f));
                    }
                }
            }
            Ok(())
        }
        _ => bail!("usage: cargo xtask check | bench [--fast] [--lang zh-ja|ko] | models <folder>"),
    }
}
