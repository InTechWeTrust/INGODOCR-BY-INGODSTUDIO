// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Models in the app. INGODOCR ships no model and downloads none: the person downloads the files from each owner's
//! page into the Models folder (`<data>\models`; on Android they pick the files and the app copies them there),
//! and Rescan puts them in place (`ingod_packs::scan`). INGODOCR_PACKS points the engine at that folder, and the
//! uninstaller's "delete app data" removes it too.

use crate::core::Core;
use anyhow::Result;
use ingod_engine::Lang;
use serde_json::{Value, json};
use std::path::PathBuf;

/// The Models folder.
pub fn root() -> PathBuf {
    crate::store::data_dir().join("models")
}

/// Makes the Models folder and, on Windows, points the engine at it (once, at start, before any thread is running). Language packs an older
/// INGODOCR downloaded into `<data>\packs` move to the Models folder.
pub fn init() {
    let old = crate::store::data_dir().join("packs");
    if old.is_dir() && !root().exists() {
        let _ = std::fs::rename(&old, root());
    }
    let _ = std::fs::create_dir_all(root());
    // Android points the engine with `ingod_engine::set_pack_dir` instead (its threads are already running here).
    #[cfg(desktop)]
    if std::env::var_os("INGODOCR_PACKS").is_none() {
        // SAFETY: called first thing in main, while the program has one thread.
        unsafe { std::env::set_var("INGODOCR_PACKS", root()) };
    }
}

/// Every document language: whether its model is in place, and where to download it.
pub fn state() -> Value {
    let list: Vec<Value> = Lang::ALL
        .iter()
        .map(|&lang| {
            let m = ingod_packs::model(lang);
            json!({
                "lang": lang.id(),
                "folder": lang.folder(),
                "installed": ingod_engine::find_pack(lang).is_some(),
                "path": ingod_engine::find_pack(lang),
                "title_th": m.title_th,
                "title_en": m.title_en,
                "size": m.size(),
                "credit": m.credit,
                "page": m.page(),
                "files": m.files.iter().map(|f| json!({ "name": f.name, "size": f.size, "url": m.url(f) })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!(list)
}

/// Puts the files lying in the Models folder in place; says what was installed, what is still missing, and which
/// files are not models INGODOCR knows.
pub fn scan() -> Result<Value> {
    let s = ingod_packs::scan(&root())?;
    Ok(json!({
        "installed": s.installed.iter().map(|l| l.id()).collect::<Vec<_>>(),
        "waiting": s.waiting.iter().map(|(l, missing)| json!({ "lang": l.id(), "missing": missing })).collect::<Vec<_>>(),
        "unknown": s.unknown,
        "packs": state(),
    }))
}

/// Copies picked files into the Models folder (Android's picker gives bytes; the desktop gives paths).
pub fn import_bytes(name: &str, bytes: &[u8]) -> Result<PathBuf> {
    ingod_packs::import(&root(), name, bytes)
}

pub fn import_path(path: &std::path::Path) -> Result<PathBuf> {
    let bytes = std::fs::read(path)?;
    import_bytes(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), &bytes)
}

/// Removes a model; the settings go back to Thai if it was the document language.
pub fn remove(core: &Core, lang: Lang) -> Result<()> {
    ingod_packs::remove(lang, &root())?;
    let mut s = core.settings();
    if s.lang() == lang && lang != Lang::Th {
        s.doc_lang = Lang::Th.id().into();
        core.save_settings(s)?;
    }
    Ok(())
}
