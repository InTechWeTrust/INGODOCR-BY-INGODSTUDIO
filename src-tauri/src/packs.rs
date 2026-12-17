// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Language packs in the app: which are installed, one download at a time in the background (progress as "pack"
//! events), cancel, remove. Packs live in the data folder's `packs` (INGODOCR_PACKS points the engine there), so
//! the uninstaller's "delete app data" removes them too.

use crate::core::Core;
use anyhow::{Context, Result, bail};
use ingod_engine::Lang;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

static BUSY: Mutex<Option<(Lang, u64, u64)>> = Mutex::new(None);
static STOP: AtomicBool = AtomicBool::new(false);

/// Where downloaded packs go.
pub fn root() -> PathBuf {
    crate::store::data_dir().join("packs")
}

/// Points the engine at the downloaded packs (once, at start, before any thread is running).
pub fn init() {
    if std::env::var_os("INGODOCR_PACKS").is_none() {
        // SAFETY: called first thing in main, while the program has one thread.
        unsafe { std::env::set_var("INGODOCR_PACKS", root()) };
    }
}

/// Every document language: installed or not, download size, a download in progress.
pub fn state() -> Value {
    let busy = BUSY.lock().ok().and_then(|b| *b);
    let list: Vec<Value> = Lang::ALL
        .iter()
        .map(|&lang| {
            let p = ingod_packs::pack(lang);
            let downloading = busy.filter(|b| b.0 == lang).map(|b| json!({ "done": b.1, "total": b.2 }));
            json!({
                "lang": lang.id(),
                "folder": lang.folder(),
                "builtin": lang == Lang::Th,
                "installed": ingod_engine::find_pack(lang).is_some(),
                "path": ingod_engine::find_pack(lang),
                "title_th": p.map(|p| p.title_th).unwrap_or("ไทย · อังกฤษ"),
                "title_en": p.map(|p| p.title_en).unwrap_or("Thai · English"),
                "size": p.map(ingod_packs::size).unwrap_or(0),
                "credit": p.map(|p| p.credit).unwrap_or(ingod_engine::openthai::CREDIT),
                "downloading": downloading,
            })
        })
        .collect();
    json!(list)
}

fn catalogue(lang: Lang) -> Result<&'static ingod_packs::Pack> {
    ingod_packs::pack(lang).with_context(|| format!("{} comes with INGODOCR and needs no download", lang.id()))
}

fn claim(lang: Lang, total: u64) -> Result<()> {
    let mut b = BUSY.lock().map_err(|_| anyhow::anyhow!("pack download busy"))?;
    if let Some((other, ..)) = *b {
        bail!("the {} pack is downloading; wait for it or cancel it", other.id());
    }
    *b = Some((lang, 0, total));
    STOP.store(false, Ordering::Relaxed);
    Ok(())
}

fn release() {
    if let Ok(mut b) = BUSY.lock() {
        *b = None;
    }
}

/// Downloads a pack now, reporting progress (the CLI).
pub fn install(lang: Lang, progress: &mut dyn FnMut(u64, u64)) -> Result<PathBuf> {
    let p = catalogue(lang)?;
    claim(lang, ingod_packs::size(p))?;
    std::fs::create_dir_all(root())?;
    let r = ingod_packs::install(p, &root(), progress, &|| STOP.load(Ordering::Relaxed));
    release();
    r
}

/// Starts a download in the background; "pack" events tell the window how it goes.
pub fn start(core: &Arc<Core>, lang: Lang) -> Result<()> {
    let p = catalogue(lang)?;
    claim(lang, ingod_packs::size(p))?;
    let core = Arc::clone(core);
    std::thread::Builder::new().name("pack-download".into()).spawn(move || {
        let id = lang.id();
        let mut last = 0u64;
        // a panic inside the download (a network library) is a failed download, not a stuck one
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::fs::create_dir_all(root()).map_err(anyhow::Error::from).and_then(|_| {
                ingod_packs::install(
                    p,
                    &root(),
                    &mut |done, total| {
                        if let Ok(mut b) = BUSY.lock() {
                            *b = Some((lang, done, total));
                        }
                        if done == total || done >= last + total / 50 {
                            last = done;
                            core.emit(
                                "pack",
                                json!({ "lang": id, "state": "downloading", "done": done, "total": total }),
                            );
                        }
                    },
                    &|| STOP.load(Ordering::Relaxed),
                )
            })
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("the download stopped unexpectedly")));
        release();
        let event = match result {
            Ok(_) => json!({ "lang": id, "state": "done" }),
            Err(_) if STOP.load(Ordering::Relaxed) => json!({ "lang": id, "state": "cancelled" }),
            Err(e) => json!({ "lang": id, "state": "failed", "error": format!("{e:#}") }),
        };
        core.emit("pack", event);
    })?;
    Ok(())
}

/// Stops the download in progress (its partial files are removed).
pub fn cancel() {
    STOP.store(true, Ordering::Relaxed);
}

/// Removes a downloaded pack; the settings go back to Thai if it was the document language.
pub fn remove(core: &Core, lang: Lang) -> Result<()> {
    if BUSY.lock().ok().and_then(|b| *b).is_some_and(|b| b.0 == lang) {
        bail!("the {} pack is downloading; cancel it first", lang.id());
    }
    ingod_packs::remove(lang, &root())?;
    let mut s = core.settings();
    if s.lang() == lang {
        s.doc_lang = Lang::Th.id().into();
        core.save_settings(s)?;
    }
    Ok(())
}
