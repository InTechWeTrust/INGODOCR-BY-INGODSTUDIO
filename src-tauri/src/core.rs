// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The one core the window, GODO and the CLI share: the data folder, the settings and the reading queue.
//! One worker thread reads jobs one after another with one engine kept open, so a stack of scans flows through
//! without reopening models. Pictures arrive on disk first (inbox, hot folder), so nothing waits on the OCR.

use crate::settings::Settings;
use crate::store::{DocMeta, Store};
use anyhow::{Result, bail};
use ingod_engine::{Device, Lang, OpenThai};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock, mpsc};
use std::time::{Duration, Instant};

/// Sends an event to the window ("queue", "docs", "notice").
pub type Notify = Arc<dyn Fn(&str, Value) + Send + Sync>;

const KEEP_JOBS: usize = 200;

#[derive(Clone, Debug, Serialize)]
pub struct JobView {
    pub id: u64,
    pub name: String,
    /// open, drop, paste, folder, phone, godo, cli
    pub origin: String,
    /// waiting, reading, done, failed, cancelled
    pub state: String,
    pub page: usize,
    pub pages: usize,
    pub docs: Vec<String>,
    pub outputs: Vec<String>,
    pub error: Option<String>,
    pub device: String,
    /// Document language the job is read in.
    pub lang: String,
}

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub files: Vec<PathBuf>,
    pub origin: String,
    /// One document of all files (pages in order).
    pub merge: bool,
    /// Formats to write when done (None: the settings' formats if auto export is on).
    pub formats: Option<Vec<ingod_export::Format>>,
    /// Move each file here when read (hot folders); `remove` deletes it instead (inbox copies).
    pub move_to: Option<PathBuf>,
    pub remove: bool,
    /// Document language (None: the settings').
    pub lang: Option<Lang>,
}

pub struct Core {
    pub store: Store,
    settings: RwLock<Settings>,
    jobs: Mutex<Vec<JobView>>,
    changed: Condvar,
    cancels: Mutex<HashMap<u64, Arc<AtomicBool>>>,
    tx: Mutex<Option<mpsc::Sender<(u64, Request)>>>,
    next: AtomicU64,
    notify: OnceLock<Notify>,
}

impl Core {
    pub fn open() -> Result<Arc<Self>> {
        let store = Store::open(crate::store::data_dir())?;
        let settings = Settings::load(store.root());
        ingod_brain::set_home(store.root().join("chatgpt"));
        Ok(Arc::new(Self {
            store,
            settings: RwLock::new(settings),
            jobs: Mutex::new(Vec::new()),
            changed: Condvar::new(),
            cancels: Mutex::new(HashMap::new()),
            tx: Mutex::new(None),
            next: AtomicU64::new(1),
            notify: OnceLock::new(),
        }))
    }

    pub fn set_notify(&self, n: Notify) {
        let _ = self.notify.set(n);
    }

    pub fn emit(&self, event: &str, payload: Value) {
        if let Some(n) = self.notify.get() {
            n(event, payload);
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.read().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn save_settings(&self, s: Settings) -> Result<Settings> {
        let s = s.fixed();
        // Windows paths compared without case, separators or a \\?\ prefix.
        let norm = |p: &str| {
            let p = std::fs::canonicalize(p).map(|c| c.display().to_string()).unwrap_or_else(|_| p.to_string());
            let p = p.trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase();
            format!("{}\\", p.trim_end_matches('\\'))
        };
        let out = norm(&s.output);
        for f in &s.hot_folders {
            if out.starts_with(&norm(f)) {
                bail!(
                    "โฟลเดอร์ผลลัพธ์ต้องไม่อยู่ในโฟลเดอร์รับสแกน (ไม่งั้นไฟล์ที่ส่งออกจะถูกอ่านซ้ำ) · The output folder cannot be inside a scan folder: {f}"
                );
            }
        }
        s.save(self.store.root())?;
        if let Ok(mut w) = self.settings.write() {
            *w = s.clone();
        }
        Ok(s)
    }

    pub fn jobs(&self) -> Vec<JobView> {
        self.jobs.lock().map(|j| j.clone()).unwrap_or_default()
    }

    fn update(&self, id: u64, f: impl FnOnce(&mut JobView)) {
        let view = {
            let Ok(mut jobs) = self.jobs.lock() else {
                return;
            };
            let Some(j) = jobs.iter_mut().find(|j| j.id == id) else {
                return;
            };
            f(j);
            j.clone()
        };
        self.changed.notify_all();
        self.emit("job", json!(view));
    }

    /// Puts files in the queue; returns the job id at once.
    pub fn enqueue(self: &Arc<Self>, req: Request) -> Result<u64> {
        if req.files.is_empty() {
            bail!("no files to read");
        }
        for f in &req.files {
            ingod_docio::kind(f)?;
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let name = match (req.files.len(), req.files[0].file_name()) {
            (1, Some(n)) => n.to_string_lossy().into_owned(),
            (n, Some(first)) => format!("{} (+{})", first.to_string_lossy(), n - 1),
            _ => "document".into(),
        };
        let view = JobView {
            id,
            name,
            origin: req.origin.clone(),
            state: "waiting".into(),
            page: 0,
            pages: 0,
            docs: Vec::new(),
            outputs: Vec::new(),
            error: None,
            device: String::new(),
            lang: req.lang.unwrap_or_else(|| self.settings().lang()).id().to_string(),
        };
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.push(view.clone());
            let extra = jobs.len().saturating_sub(KEEP_JOBS);
            jobs.drain(..extra);
        }
        self.cancels.lock().map_err(|_| anyhow::anyhow!("queue busy"))?.insert(id, Arc::new(AtomicBool::new(false)));
        self.emit("job", json!(view));
        let mut tx = self.tx.lock().map_err(|_| anyhow::anyhow!("queue busy"))?;
        if tx.is_none() {
            let (s, r) = mpsc::channel();
            let me = Arc::clone(self);
            std::thread::Builder::new().name("ocr-worker".into()).spawn(move || me.worker(r))?;
            *tx = Some(s);
        }
        tx.as_ref().map(|s| s.send((id, req))).transpose().map_err(|_| anyhow::anyhow!("the reading queue stopped"))?;
        Ok(id)
    }

    pub fn cancel(&self, id: u64) -> bool {
        let found = self.cancels.lock().ok().and_then(|c| c.get(&id).cloned());
        match found {
            Some(flag) => {
                flag.store(true, Ordering::Relaxed);
                self.update(id, |j| {
                    if j.state == "waiting" {
                        j.state = "cancelled".into();
                    }
                });
                true
            }
            None => false,
        }
    }

    /// Waits until the job ends or `max` passes; returns its view.
    pub fn wait(&self, id: u64, max: Duration) -> Option<JobView> {
        let until = Instant::now() + max;
        let mut jobs = self.jobs.lock().ok()?;
        loop {
            let view = jobs.iter().find(|j| j.id == id)?.clone();
            let left = until.saturating_duration_since(Instant::now());
            if !matches!(view.state.as_str(), "waiting" | "reading") || left.is_zero() {
                return Some(view);
            }
            jobs = self.changed.wait_timeout(jobs, left).ok()?.0;
        }
    }

    fn worker(self: Arc<Self>, rx: mpsc::Receiver<(u64, Request)>) {
        let mut engine: Option<(Device, Lang, OpenThai)> = None;
        while let Ok((id, req)) = rx.recv() {
            let cancel = self.cancels.lock().ok().and_then(|c| c.get(&id).cloned()).unwrap_or_default();
            if !cancel.load(Ordering::Relaxed) {
                let result = self.run_job(id, &req, &cancel, &mut engine);
                self.update(id, |j| match result {
                    Ok(()) if cancel.load(Ordering::Relaxed) => j.state = "cancelled".into(),
                    Ok(()) => j.state = "done".into(),
                    Err(e) => {
                        j.state = if cancel.load(Ordering::Relaxed) { "cancelled".into() } else { "failed".into() };
                        j.error = Some(format!("{e:#}"));
                    }
                });
            }
            if let Ok(mut c) = self.cancels.lock() {
                c.remove(&id);
            }
            self.emit("docs", json!(null));
        }
    }

    fn engine<'a>(
        &self,
        slot: &'a mut Option<(Device, Lang, OpenThai)>,
        want: Device,
        lang: Lang,
    ) -> Result<&'a OpenThai> {
        if slot.as_ref().is_none_or(|(d, l, _)| *d != want || *l != lang) {
            *slot = None;
            let threads = ingod_onnx::threads(8);
            let opened = match crate::ocr::open_engine(lang, want, threads) {
                Ok(e) => (want, lang, e),
                Err(e) if want == Device::Gpu && ingod_engine::find_pack(lang).is_some() => {
                    self.emit("notice", json!({ "kind": "gpu_fallback", "detail": format!("{e:#}") }));
                    (want, lang, crate::ocr::open_engine(lang, Device::Cpu, threads)?)
                }
                Err(e) => return Err(e),
            };
            *slot = Some(opened);
        }
        Ok(&slot.as_ref().expect("engine just opened").2)
    }

    fn run_job(
        &self,
        id: u64,
        req: &Request,
        cancel: &AtomicBool,
        slot: &mut Option<(Device, Lang, OpenThai)>,
    ) -> Result<()> {
        let settings = self.settings();
        let total: usize = req.files.iter().map(|f| ingod_docio::page_count(f).unwrap_or(1)).sum();
        let engine = self.engine(slot, settings.device(), req.lang.unwrap_or_else(|| settings.lang()))?;
        let device = engine.device().name().to_string();
        self.update(id, |j| {
            j.state = "reading".into();
            j.pages = total;
            j.device = device.clone();
        });
        let formats =
            req.formats.clone().unwrap_or_else(|| if settings.auto_export { settings.formats() } else { Vec::new() });
        let groups: Vec<Vec<&PathBuf>> =
            if req.merge { vec![req.files.iter().collect()] } else { req.files.iter().map(|f| vec![f]).collect() };
        let mut done = 0usize;
        let mut errors = Vec::new();
        for group in groups {
            let started = Instant::now();
            let first = group[0];
            let mut name =
                first.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "document".into());
            // inbox copies are named `<id>-<original name>`: the document keeps the original name
            if req.remove
                && let Some((id, rest)) = name.split_once('-')
                && !rest.is_empty()
                && id.chars().all(|c| c.is_ascii_hexdigit())
            {
                name = rest.to_string();
            }
            let mut draft = self.store.draft(&name, &first.display().to_string())?;
            let mut failed = None;
            for file in &group {
                let r = crate::ocr::read_file(engine, file, 0, |_, _, img, page| {
                    if cancel.load(Ordering::Relaxed) {
                        bail!("cancelled");
                    }
                    draft.add_page(&img, page)?;
                    done += 1;
                    self.update(id, |j| j.page = done);
                    Ok(())
                });
                if let Err(e) = r {
                    failed = Some(e);
                    break;
                }
            }
            if let Some(e) = failed {
                draft.abandon();
                if cancel.load(Ordering::Relaxed) {
                    return Ok(());
                }
                errors.push(format!("{}: {e:#}", first.display()));
                continue;
            }
            let meta = draft.finish(&self.store, started.elapsed().as_secs_f64())?;
            let outputs = self.after_read(&meta, &formats, &settings.output_dir()).unwrap_or_else(|e| {
                errors.push(format!("{}: export: {e:#}", meta.name));
                Vec::new()
            });
            self.update(id, |j| {
                j.docs.push(meta.id.clone());
                j.outputs.extend(outputs);
            });
            self.emit("docs", json!(null));
            for file in &group {
                finish_file(file, req);
            }
        }
        if !errors.is_empty() {
            bail!("{}", errors.join("\n"));
        }
        Ok(())
    }

    fn after_read(&self, meta: &DocMeta, formats: &[ingod_export::Format], out: &Path) -> Result<Vec<String>> {
        if formats.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self.store.export(&meta.id, formats, out)?.iter().map(|p| p.display().to_string()).collect())
    }
}

/// A read file from a hot folder goes into its `done` folder; an inbox copy is removed.
fn finish_file(file: &Path, req: &Request) {
    if req.remove {
        let _ = std::fs::remove_file(file);
    } else if let Some(dir) = &req.move_to
        && std::fs::create_dir_all(dir).is_ok()
        && let Some(name) = file.file_name()
    {
        let mut target = dir.join(name);
        if target.exists() {
            target = dir.join(format!("{}-{}", crate::store::new_id(), name.to_string_lossy()));
        }
        let _ = std::fs::rename(file, target);
    }
}
