// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Hot folders ("scan to folder"): an office copier or a scanner saves into a folder; INGODOCR reads each new
//! file once it stops growing, writes the exports and moves the file into `done` beside it. Also the inbox, where
//! pictures from the clipboard or the phone are written before they are queued.

use crate::core::{Core, Request};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const DONE: &str = "done";
const POLL: Duration = Duration::from_secs(2);

/// Starts the watcher thread (it ends with the app).
pub fn watch(core: Arc<Core>) {
    let _ = std::thread::Builder::new().name("hot-folders".into()).spawn(move || {
        let mut sizes: HashMap<PathBuf, u64> = HashMap::new();
        let mut queued: HashSet<PathBuf> = HashSet::new();
        loop {
            std::thread::sleep(POLL);
            let folders = core.settings().hot_folders;
            let mut seen = HashSet::new();
            for folder in folders.iter().map(PathBuf::from) {
                for file in new_files(&folder) {
                    seen.insert(file.clone());
                    if queued.contains(&file) {
                        continue;
                    }
                    let size = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
                    let stable = size > 0
                        && sizes.get(&file) == Some(&size)
                        && std::fs::OpenOptions::new().append(true).open(&file).is_ok();
                    sizes.insert(file.clone(), size);
                    if !stable {
                        continue;
                    }
                    let req = Request {
                        files: vec![file.clone()],
                        origin: "folder".into(),
                        move_to: Some(folder.join(DONE)),
                        ..Default::default()
                    };
                    if core.enqueue(req).is_ok() {
                        queued.insert(file);
                    }
                }
            }
            sizes.retain(|f, _| seen.contains(f));
            queued.retain(|f| seen.contains(f));
        }
    });
}

/// Readable files directly inside `folder` (not in `done`), oldest first.
fn new_files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| ingod_docio::kind(p).is_ok())
        .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
        .collect();
    files.sort();
    files.into_iter().map(|(_, p)| p).collect()
}

/// Saves picture bytes (clipboard, phone) into the inbox with a safe name; returns the file.
pub fn to_inbox(core: &Core, name: &str, bytes: &[u8]) -> Result<PathBuf> {
    anyhow::ensure!(!bytes.is_empty() && bytes.len() <= 200 * 1024 * 1024, "the picture is empty or over 200 MB");
    let ext = sniff(bytes).context("not a picture or PDF INGODOCR reads")?;
    let stem = crate::store::safe_stem(Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("picture"));
    let file = core.store.inbox().join(format!("{}-{stem}.{ext}", crate::store::new_id()));
    std::fs::write(&file, bytes)?;
    Ok(file)
}

/// The file type from its first bytes.
pub fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"%PDF") {
        Some("pdf")
    } else if b.starts_with(b"\x89PNG") {
        Some("png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if b.starts_with(b"BM") {
        Some("bmp")
    } else if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        Some("tif")
    } else if b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sniffs() {
        assert_eq!(super::sniff(b"%PDF-1.7"), Some("pdf"));
        assert_eq!(super::sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(super::sniff(b"hello"), None);
    }
}
