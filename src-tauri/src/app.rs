// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The window: Tauri 2 with a plain HTML/CSS/JS screen (ui/, no build step). Commands here are thin: the work is
//! in core (queue), store (documents), godo, phone and folders. Closing the window ends the app and everything it
//! started (all of it runs inside this one process).

use crate::core::{Core, Request};
use crate::settings::Settings;
use base64::Engine;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

type Core_<'a> = State<'a, Arc<Core>>;
type Res<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn anyerr(e: anyhow::Error) -> String {
    format!("{e:#}")
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(err)?.map_err(anyerr)
}

static LOGIN_CANCEL: AtomicBool = AtomicBool::new(false);

fn open_core() -> anyhow::Result<Arc<Core>> {
    let core = Core::open()?;
    let kept_days = core.settings().keep_days;
    let _ = core.store.prune(kept_days);
    Ok(core)
}

pub fn run(files: Vec<PathBuf>) {
    // Windows: the data folder is known before the window opens, so a problem shows as a message box.
    #[cfg(desktop)]
    let core = match open_core() {
        Ok(c) => c,
        Err(e) => {
            crate::console::notice("INGODOCR", &format!("INGODOCR cannot open its data folder:\n{e:#}"));
            return;
        }
    };
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            let files: Vec<PathBuf> = args.iter().skip(1).map(PathBuf::from).filter(|p| p.is_file()).collect();
            if !files.is_empty() {
                let core = app.state::<Arc<Core>>();
                let _ = queue_files(&core, files, "open");
            }
        }))
        .manage(Arc::clone(&core));
    let result = builder
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            // Android: the data folder is the one the system gives the app, known only now.
            #[cfg(mobile)]
            let core = {
                crate::mobile::prepare(&app.path().app_data_dir()?)?;
                let core = open_core()?;
                app.manage(Arc::clone(&core));
                core
            };
            let started = core;
            let handle = app.handle().clone();
            started.set_notify(Arc::new(move |event: &str, payload: Value| {
                let _ = handle.emit(event, payload);
            }));
            #[cfg(desktop)]
            crate::folders::watch(Arc::clone(&started));
            if !files.is_empty() {
                let _ = queue_files(&started, files.clone(), "open");
            }
            Ok(())
        })
        .on_page_load(|webview, payload| {
            // The window is created hidden and shown once its page is ready (no white flash). Windows applies a
            // launcher's "start minimized" to a program's first show, so it is brought back to normal right after.
            static FIRST: AtomicBool = AtomicBool::new(true);
            if payload.event() == tauri::webview::PageLoadEvent::Finished && FIRST.swap(false, Ordering::Relaxed) {
                let w = webview.window();
                let _ = w.show();
                #[cfg(desktop)]
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                let core = window.state::<Arc<Core>>();
                if let Err(e) = queue_files(&core, paths.clone(), "drop") {
                    let _ = window.emit("notice", json!({ "kind": "error", "detail": e }));
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_state,
            add_files,
            pick_files,
            pick_folder,
            paste_picture,
            cancel_job,
            list_docs,
            get_doc,
            page_preview,
            edit_line,
            rename_doc,
            delete_doc,
            export_doc,
            copy_doc,
            open_path,
            show_in_folder,
            save_settings,
            search_docs,
            godo_send,
            godo_approve,
            godo_stop,
            godo_sessions,
            godo_open,
            godo_delete,
            skills_list,
            skill_pick,
            skill_install_bytes,
            skill_uninstall,
            skills_defaults,
            brain_models,
            brain_probe,
            chatgpt_login,
            chatgpt_cancel,
            chatgpt_logout,
            phone_start,
            phone_stop,
            packs_state,
            models_scan,
            models_add,
            models_import,
            open_model_page,
            pack_remove
        ])
        .build(tauri::generate_context!());
    match result {
        Ok(app) => app.run(|_, event| {
            if let tauri::RunEvent::Exit = event {
                crate::phone::stop();
                LOGIN_CANCEL.store(true, Ordering::Relaxed);
            }
        }),
        Err(e) => crate::console::notice("INGODOCR", &format!("INGODOCR could not open its window:\n{e}")),
    }
}

/// Files and folders (their readable files, sorted) into the queue: one document each, or one for all.
fn queue_files(core: &Arc<Core>, paths: Vec<PathBuf>, origin: &str) -> Res<Vec<u64>> {
    let mut files = Vec::new();
    for p in paths {
        if p.is_dir() {
            let mut inside: Vec<PathBuf> = walk(&p);
            inside.sort();
            files.extend(inside);
        } else if ingod_docio::kind(&p).is_ok() {
            files.push(p);
        }
    }
    if files.is_empty() {
        return Err("ไม่มีไฟล์ที่อ่านได้ (PDF หรือรูป) · No PDF or picture files".into());
    }
    if core.settings().merge_drops && files.len() > 1 {
        let r = Request { files, origin: origin.into(), merge: true, ..Default::default() };
        return Ok(vec![core.enqueue(r).map_err(anyerr)?]);
    }
    files
        .into_iter()
        .map(|f| core.enqueue(Request { files: vec![f], origin: origin.into(), ..Default::default() }).map_err(anyerr))
        .collect()
}

fn walk(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != crate::folders::DONE) {
                out.extend(walk(&p));
            }
        } else if ingod_docio::kind(&p).is_ok() {
            out.push(p);
        }
    }
    out
}

#[tauri::command]
fn app_state(core: Core_) -> Value {
    let pack = ingod_engine::find_openthai();
    let signed = ingod_brain::chatgpt::signed_in();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "mobile": cfg!(mobile),
        "gpu_built": ingod_onnx::gpu_built(),
        "pdf_ready": ingod_docio::pdf_ready(),
        "pack": pack.map(|p| p.display().to_string()),
        "data": core.store.root().display().to_string(),
        "settings": core.settings(),
        "jobs": core.jobs(),
        "docs": core.store.list(),
        "chatgpt": { "signed_in": signed, "identity": ingod_brain::chatgpt::identity() },
        "phone": crate::phone::status(),
        "packs": crate::packs::state(),
        "models_dir": crate::packs::root().display().to_string(),
        "credit": ingod_engine::openthai::CREDIT,
    })
}

#[tauri::command]
fn add_files(core: Core_, paths: Vec<String>, origin: Option<String>) -> Res<Vec<u64>> {
    queue_files(&core, paths.into_iter().map(PathBuf::from).collect(), origin.as_deref().unwrap_or("open"))
}

#[tauri::command]
async fn pick_files(app: tauri::AppHandle) -> Res<Vec<u64>> {
    let picked = app
        .dialog()
        .file()
        .add_filter("PDF / pictures", &["pdf", "png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp", "jfif"])
        .blocking_pick_files()
        .unwrap_or_default();
    if picked.is_empty() {
        return Ok(Vec::new());
    }
    let core = app.state::<Arc<Core>>();
    queue_files(&core, picked.into_iter().filter_map(|f| f.into_path().ok()).collect(), "open")
}

/// A folder (Windows; Android has no folder picker here, its screen sends files as bytes through `paste_picture`).
#[tauri::command]
async fn pick_folder(app: tauri::AppHandle) -> Option<String> {
    #[cfg(desktop)]
    return app.dialog().file().blocking_pick_folder().map(|f| f.to_string());
    #[cfg(mobile)]
    {
        let _ = app;
        None
    }
}

/// A picture from the clipboard (base64 from the screen).
#[tauri::command]
fn paste_picture(core: Core_, name: String, data: String) -> Res<u64> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(err)?;
    let file = crate::folders::to_inbox(&core, &name, &bytes).map_err(anyerr)?;
    core.enqueue(Request { files: vec![file], origin: "paste".into(), remove: true, ..Default::default() })
        .map_err(anyerr)
}

#[tauri::command]
fn cancel_job(core: Core_, id: u64) -> bool {
    core.cancel(id)
}

#[tauri::command]
fn list_docs(core: Core_) -> Value {
    json!({ "docs": core.store.list(), "jobs": core.jobs() })
}

#[tauri::command]
fn get_doc(core: Core_, id: String) -> Res<Value> {
    Ok(json!({ "meta": core.store.meta(&id).map_err(anyerr)?, "doc": core.store.load(&id).map_err(anyerr)? }))
}

#[tauri::command]
async fn page_preview(app: tauri::AppHandle, id: String, page: usize) -> Res<String> {
    let core = Arc::clone(&app.state::<Arc<Core>>());
    let bytes = blocking(move || core.store.preview(&id, page)).await?;
    Ok(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

#[tauri::command]
fn edit_line(core: Core_, id: String, page: usize, line: usize, text: String) -> Res<Value> {
    core.store.edit_line(&id, page, line, &text).map(|m| json!(m)).map_err(anyerr)
}

#[tauri::command]
fn rename_doc(core: Core_, id: String, name: String) -> Res<Value> {
    core.store.rename(&id, &name).map(|m| json!(m)).map_err(anyerr)
}

#[tauri::command]
fn delete_doc(core: Core_, id: String) -> Res<()> {
    core.store.delete(&id).map_err(anyerr)
}

#[tauri::command]
async fn export_doc(
    app: tauri::AppHandle,
    id: String,
    formats: Vec<String>,
    folder: Option<String>,
) -> Res<Vec<String>> {
    let core = Arc::clone(&app.state::<Arc<Core>>());
    blocking(move || {
        let formats = formats.iter().map(|f| ingod_export::Format::parse(f)).collect::<anyhow::Result<Vec<_>>>()?;
        let out =
            folder.filter(|f| !f.trim().is_empty()).map(PathBuf::from).unwrap_or_else(|| core.settings().output_dir());
        Ok(core.store.export(&id, &formats, &out)?.iter().map(|p| p.display().to_string()).collect())
    })
    .await
}

/// Text and HTML for the clipboard: paragraphs, and rows of several cells as a table (pastes into Word and Excel).
#[tauri::command]
fn copy_doc(core: Core_, id: String, page: Option<usize>) -> Res<Value> {
    let doc = core.store.load(&id).map_err(anyerr)?;
    let pages: Vec<_> = doc.pages.iter().filter(|p| page.is_none_or(|n| p.page_index == n)).collect();
    let text = pages.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n\n");
    let mut html = String::from("<meta charset=\"utf-8\">");
    for p in pages {
        let mut rows: Vec<Vec<&str>> = Vec::new();
        let mut last = None;
        for l in &p.lines {
            if last != Some(l.row) {
                rows.push(Vec::new());
                last = Some(l.row);
            }
            if let Some(r) = rows.last_mut() {
                r.push(&l.text);
            }
        }
        let mut table = false;
        for r in rows {
            let esc = |s: &str| ingod_export::xml_escape(s);
            if r.len() > 1 {
                if !table {
                    html.push_str("<table border=\"1\" style=\"border-collapse:collapse\">");
                    table = true;
                }
                html.push_str("<tr>");
                r.iter().for_each(|c| html.push_str(&format!("<td>{}</td>", esc(c))));
                html.push_str("</tr>");
            } else {
                if table {
                    html.push_str("</table>");
                    table = false;
                }
                html.push_str(&format!("<p>{}</p>", esc(r.first().copied().unwrap_or(""))));
            }
        }
        if table {
            html.push_str("</table>");
        }
    }
    Ok(json!({ "text": text, "html": html }))
}

#[tauri::command]
fn open_path(path: String) -> Res<()> {
    tauri_plugin_opener::open_path(&path, None::<&str>).map_err(err)
}

#[tauri::command]
fn show_in_folder(path: String) -> Res<()> {
    let p = PathBuf::from(&path);
    if p.is_dir() {
        std::fs::create_dir_all(&p).map_err(err)?;
        return tauri_plugin_opener::open_path(&path, None::<&str>).map_err(err);
    }
    tauri_plugin_opener::reveal_item_in_dir(&p).map_err(err)
}

#[tauri::command]
fn save_settings(core: Core_, settings: Settings) -> Res<Settings> {
    for f in &settings.hot_folders {
        if !PathBuf::from(f).is_dir() {
            return Err(format!("ไม่พบโฟลเดอร์ · Folder not found: {f}"));
        }
    }
    core.save_settings(settings).map_err(anyerr)
}

#[tauri::command]
fn search_docs(core: Core_, query: String) -> Value {
    json!(
        core.store
            .search(&query, 100)
            .into_iter()
            .map(|(id, name, page, line)| json!({"id": id, "name": name, "page": page, "line": line}))
            .collect::<Vec<_>>()
    )
}

#[tauri::command]
async fn godo_send(
    app: tauri::AppHandle,
    session: Option<String>,
    text: String,
    autopilot: Option<bool>,
) -> Res<Value> {
    let core = Arc::clone(&app.state::<Arc<Core>>());
    blocking(move || Ok(json!(crate::godo::message(&core, session.as_deref(), &text, autopilot)))).await
}

#[tauri::command]
async fn godo_approve(app: tauri::AppHandle, session: String, yes: bool) -> Res<Value> {
    let core = Arc::clone(&app.state::<Arc<Core>>());
    blocking(move || Ok(json!(crate::godo::approve(&core, &session, yes)))).await
}

/// Stop: GODO ends its turn after the current step.
#[tauri::command]
fn godo_stop() {
    crate::godo::stop();
}

#[tauri::command]
fn godo_sessions(core: Core_) -> Value {
    crate::godo::sessions(&core)
}

#[tauri::command]
fn godo_open(core: Core_, id: String) -> Res<Value> {
    crate::godo::open(&core, &id).map_err(anyerr)
}

#[tauri::command]
fn godo_delete(core: Core_, id: String) -> Res<Value> {
    crate::godo::delete(&core, &id).map_err(anyerr)?;
    Ok(crate::godo::sessions(&core))
}

#[tauri::command]
fn skills_list() -> Res<Value> {
    crate::skills::list().map(|l| json!(l)).map_err(anyerr)
}

/// Windows: a `.skill` / `.zip` file, or a skill folder (`folder: true`), picked with the system's dialog.
#[tauri::command]
async fn skill_pick(app: tauri::AppHandle, folder: bool) -> Res<Option<String>> {
    #[cfg(desktop)]
    {
        let d = app.dialog().file();
        let picked = if folder {
            d.blocking_pick_folder()
        } else {
            d.add_filter("Skill", &["skill", "zip"]).blocking_pick_file()
        };
        let Some(path) = picked.and_then(|p| p.into_path().ok()) else { return Ok(None) };
        blocking(move || crate::skills::install_from(&path)).await.map(Some)
    }
    #[cfg(mobile)]
    {
        let _ = (app, folder);
        Ok(None)
    }
}

/// Android: a `.skill` / `.zip` archive picked on the phone (bytes).
#[tauri::command]
fn skill_install_bytes(data: String) -> Res<String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(err)?;
    crate::skills::install_bytes(&bytes).map_err(anyerr)
}

#[tauri::command]
fn skill_uninstall(name: String) -> Res<()> {
    crate::skills::uninstall(&name).map_err(anyerr)
}

#[tauri::command]
fn skills_defaults() -> Res<Vec<String>> {
    crate::skills::install_defaults().map_err(anyerr)
}

#[tauri::command]
async fn brain_models(app: tauri::AppHandle, brain: ingod_brain::Settings) -> Res<Vec<String>> {
    let _ = app;
    blocking(move || {
        let mut list = ingod_brain::models(&brain)?;
        if brain.provider == ingod_brain::Provider::Local {
            list.retain(|m| ingod_brain::local::chat_model(m));
        }
        Ok(list)
    })
    .await
}

/// Is a local OpenAI-compatible server answering? (For the one-time notice.)
#[tauri::command]
async fn brain_probe(url: String) -> bool {
    tauri::async_runtime::spawn_blocking(move || ingod_brain::local_available(&url)).await.unwrap_or(false)
}

#[tauri::command]
async fn chatgpt_login(app: tauri::AppHandle) -> Res<Value> {
    LOGIN_CANCEL.store(false, Ordering::Relaxed);
    let handle = app.clone();
    blocking(move || {
        ingod_brain::chatgpt::device_login(
            |code| {
                let _ = handle.emit("chatgpt_code", json!(code));
                let _ = tauri_plugin_opener::open_url(&code.url, None::<&str>);
            },
            || LOGIN_CANCEL.load(Ordering::Relaxed),
        )?;
        Ok(json!({ "signed_in": true, "identity": ingod_brain::chatgpt::identity() }))
    })
    .await
}

#[tauri::command]
fn chatgpt_cancel() {
    LOGIN_CANCEL.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn chatgpt_logout() -> Res<()> {
    ingod_brain::chatgpt::logout().map_err(anyerr)
}

#[tauri::command]
fn phone_start(core: Core_) -> Res<Value> {
    crate::phone::start(Arc::clone(&core)).map(|p| json!(p)).map_err(anyerr)
}

#[tauri::command]
fn phone_stop() {
    crate::phone::stop();
}

fn lang(id: &str) -> Res<ingod_engine::Lang> {
    ingod_engine::Lang::parse(id).ok_or_else(|| format!("unknown language '{id}'"))
}

#[tauri::command]
fn packs_state() -> Value {
    crate::packs::state()
}

/// Rescan: puts the model files lying in the Models folder in place.
#[tauri::command]
fn models_scan() -> Res<Value> {
    crate::packs::scan().map_err(anyerr)
}

/// Windows: model files picked with the system's dialog, copied into the Models folder, then a rescan.
#[tauri::command]
async fn models_add(app: tauri::AppHandle) -> Res<Option<Value>> {
    #[cfg(desktop)]
    {
        let picked = app.dialog().file().blocking_pick_files().unwrap_or_default();
        if picked.is_empty() {
            return Ok(None);
        }
        for f in picked {
            let path = f.into_path().map_err(err)?;
            crate::packs::import_path(&path).map_err(anyerr)?;
        }
        crate::packs::scan().map(Some).map_err(anyerr)
    }
    #[cfg(mobile)]
    {
        let _ = app;
        Ok(None)
    }
}

/// Android: one model file the person picked (the picker gives bytes), copied into the Models folder; the screen
/// rescans once every picked file is in.
#[tauri::command]
fn models_import(name: String, data: String) -> Res<()> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.trim()).map_err(err)?;
    crate::packs::import_bytes(&name, &bytes).map(|_| ()).map_err(anyerr)
}

/// Opens a model's page or file link (only the catalogue's own Hugging Face links) in the person's browser.
#[tauri::command]
fn open_model_page(url: String) -> Res<()> {
    let known = ingod_packs::MODELS.iter().any(|m| url == m.page() || m.files.iter().any(|f| url == m.url(f)));
    if !known {
        return Err("not a model page INGODOCR knows".into());
    }
    tauri_plugin_opener::open_url(&url, None::<&str>).map_err(err)
}

#[tauri::command]
fn pack_remove(core: Core_, id: String) -> Res<Value> {
    crate::packs::remove(&core, lang(&id)?).map_err(anyerr)?;
    Ok(json!({ "packs": crate::packs::state(), "settings": core.settings() }))
}
