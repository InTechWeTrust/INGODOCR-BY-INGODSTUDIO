// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Parity with iApp's reference runtime: every page in tests/fixtures is read and compared with the golden JSON
//! the reference wrote (tests/golden/README.md). Needs the model folder (INGODOCR_OPENTHAI or the packs folder,
//! see `ingod_engine::find_openthai`). Skipped (with a note) when it is not there.

use ingod_engine::{Device, OpenThai};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn model_dir() -> Option<PathBuf> {
    ingod_engine::find_openthai()
}

/// Character edit distance.
fn edits(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

#[test]
fn matches_reference_runtime() {
    let Some(dir) = model_dir() else {
        eprintln!("parity skipped: OpenThai model folder not found (set INGODOCR_OPENTHAI)");
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let engine = OpenThai::open(&dir, ingod_onnx::threads(8), Device::Cpu).expect("open engine");
    let mut golden: Vec<PathBuf> = std::fs::read_dir(root.join("tests/golden"))
        .expect("tests/golden")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    golden.sort();
    let (mut total_edits, mut total_chars, mut det_same) = (0usize, 0usize, 0usize);
    for g in &golden {
        let want: Value = serde_json::from_str(&std::fs::read_to_string(g).unwrap()).unwrap();
        let img = ingod_imaging::load(&root.join("tests/fixtures").join(want["file"].as_str().unwrap())).unwrap();
        let det = engine.detect(&img).unwrap();
        let read = engine.read(&img).unwrap();
        let ref_text = want["read"]["text"].as_str().unwrap();
        let e = edits(&read.text, ref_text);
        total_edits += e;
        total_chars += ref_text.chars().count();
        let n_ref = want["det"].as_array().unwrap().len();
        det_same += usize::from(det.len() == n_ref);
        eprintln!(
            "{:<20} det {:>3}/{:<3} lines {:>3}/{:<3} edits {:>3} / {:>4}",
            want["file"].as_str().unwrap(),
            det.len(),
            n_ref,
            read.lines.len(),
            want["read"]["lines"].as_array().unwrap().len(),
            e,
            ref_text.chars().count()
        );
        if e > 0 {
            eprintln!("  rust: {:?}\n  ref : {:?}", read.text, ref_text);
        }
    }
    let cer = total_edits as f64 / total_chars.max(1) as f64;
    eprintln!(
        "parity: {} pages, detector line count equal on {det_same}, text CER vs reference {:.4}",
        golden.len(),
        cer
    );
    assert!(cer <= 0.01, "Rust output differs from the reference by {cer:.4} CER");
}
