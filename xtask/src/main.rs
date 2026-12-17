// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! INGODOCR developer tasks, in Rust (the repository has no Python):
//!   cargo xtask check            code rules: files <= 1,500 lines, licence header, no .py files, other programs
//!                                started only through crates/process
//!   cargo xtask bench [--fast]   seconds per page on tests/fixtures (CPU, or the GPU when built with --features gpu)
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

fn check() -> Result<()> {
    let root = root();
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut problems = Vec::new();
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
        if lines > MAX_LINES && !rel.starts_with("docs/research/") && !rel.starts_with("tests/golden/") {
            problems.push(format!("{rel}: {lines} lines (cap {MAX_LINES}): split it by concern"));
        }
        if ext == "rs" {
            if !text.starts_with(HEADER) {
                problems.push(format!("{rel}: missing the licence header line"));
            }
            let spawns = text.contains("Command::new") || text.contains("process::Command");
            if spawns && !rel.starts_with("crates/process/") && !rel.starts_with("xtask/") {
                problems.push(format!("{rel}: starts a program itself; use crates/process (no console window, ends with the app)"));
            }
        }
    }
    if problems.is_empty() {
        println!("check: {counted} files ok (<= {MAX_LINES} lines, headers, no Python, programs only via crates/process)");
        return Ok(());
    }
    for p in &problems {
        eprintln!("check: {p}");
    }
    bail!("{} problem(s)", problems.len())
}

fn bench(fast: bool) -> Result<()> {
    let Some(dir) = ingod_engine::find_openthai() else { bail!("OpenThai pack not found (set INGODOCR_OPENTHAI)") };
    let device = if fast { ingod_onnx::Device::Gpu } else { ingod_onnx::Device::Cpu };
    let threads = ingod_onnx::threads(8);
    let engine = ingod_engine::OpenThai::open(&dir, threads, device)?;
    let mut pages = Vec::new();
    walk(&root().join("tests/fixtures"), &mut pages);
    pages.retain(|p| p.extension().is_some_and(|e| e == "png"));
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
        println!("{:<20} {:>4}x{:<4} {:>3} lines {:>7.3} s", p.file_name().unwrap().to_string_lossy(), img.width, img.height, read.lines.len(), s);
    }
    println!("bench: {} on {}, {threads} threads: {:.3} s per page ({} pages)", ingod_engine::OPENTHAI_PACK, device.name(), total / pages.len() as f64, pages.len());
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => check(),
        Some("bench") => bench(args.iter().any(|a| a == "--fast" || a == "--gpu")),
        _ => bail!("usage: cargo xtask check | bench [--fast]"),
    }
}
