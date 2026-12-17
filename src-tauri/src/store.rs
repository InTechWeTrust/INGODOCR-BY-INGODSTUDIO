// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! INGODOCR's data folder: settings, read documents (their pages and results), the inbox for pictures from the
//! phone or the clipboard, GODO's chats and the ChatGPT sign-in. One folder, removed by the uninstaller when the
//! person ticks "delete app data".
//!
//! ```text
//! %LOCALAPPDATA%\com.ingodstudio.ingodocr\   (or INGODOCR_DATA)
//!   settings.json
//!   docs\<id>\meta.json  doc.json  p0001.png  p0001.jpg (preview) ...
//!   inbox\  godo\  chatgpt\
//! ```

use anyhow::{Context, Result, bail};
use ingod_contracts::{DocumentResult, PageResult, Source};
use ingod_export::Format;
use ingod_imaging::Image;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const IDENTIFIER: &str = "com.ingodstudio.ingodocr";
const PREVIEW_SIDE: usize = 1600;

static DATA: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Sets the data folder the system gave the app (Android); on Windows it comes from INGODOCR_DATA or LOCALAPPDATA.
#[cfg(mobile)]
pub fn set_data_dir(dir: PathBuf) {
    let _ = DATA.set(dir);
}

pub fn data_dir() -> PathBuf {
    if let Some(p) = DATA.get() {
        return p.clone();
    }
    if let Some(p) = std::env::var_os("INGODOCR_DATA") {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(IDENTIFIER)
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A short unique id: time, process and a counter.
pub fn new_id() -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("{ms:x}{:x}{:03x}", std::process::id() & 0xff, N.fetch_add(1, Ordering::Relaxed) & 0xfff)
}

/// What the lists show of a document, without its pages.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DocMeta {
    pub id: String,
    pub name: String,
    /// The file it came from (or "clipboard", "phone").
    pub source: String,
    pub created: u64,
    pub pages: usize,
    pub lines: usize,
    /// Lines the engine was not sure of.
    pub unsure: usize,
    pub device: String,
    pub seconds: f64,
    #[serde(default)]
    pub exports: Vec<String>,
    #[serde(default)]
    pub edited: bool,
}

#[derive(Clone)]
pub struct Store {
    root: PathBuf,
}

/// A document being read: pages are written as they come.
pub struct Draft {
    pub meta: DocMeta,
    dir: PathBuf,
    doc: DocumentResult,
}

impl Store {
    pub fn open(root: PathBuf) -> Result<Self> {
        for sub in ["docs", "inbox", "godo", "chatgpt"] {
            std::fs::create_dir_all(root.join(sub))
                .with_context(|| format!("cannot create {}", root.join(sub).display()))?;
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn inbox(&self) -> PathBuf {
        self.root.join("inbox")
    }

    fn doc_dir(&self, id: &str) -> Result<PathBuf> {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
            bail!("unknown document '{id}'");
        }
        Ok(self.root.join("docs").join(id))
    }

    pub fn draft(&self, name: &str, source: &str) -> Result<Draft> {
        let id = new_id();
        let dir = self.doc_dir(&id)?;
        std::fs::create_dir_all(&dir)?;
        let meta = DocMeta {
            id,
            name: name.to_string(),
            source: source.to_string(),
            created: now(),
            pages: 0,
            lines: 0,
            unsure: 0,
            device: String::new(),
            seconds: 0.0,
            exports: Vec::new(),
            edited: false,
        };
        Ok(Draft { meta, dir, doc: DocumentResult::new(source.to_string(), Vec::new()) })
    }

    pub fn list(&self) -> Vec<DocMeta> {
        let mut all: Vec<DocMeta> = std::fs::read_dir(self.root.join("docs"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| std::fs::read(e.path().join("meta.json")).ok())
            .filter_map(|b| serde_json::from_slice(&b).ok())
            .collect();
        all.sort_by(|a, b| b.created.cmp(&a.created).then(b.id.cmp(&a.id)));
        all
    }

    pub fn meta(&self, id: &str) -> Result<DocMeta> {
        let b =
            std::fs::read(self.doc_dir(id)?.join("meta.json")).with_context(|| format!("unknown document '{id}'"))?;
        Ok(serde_json::from_slice(&b)?)
    }

    pub fn load(&self, id: &str) -> Result<DocumentResult> {
        let b =
            std::fs::read(self.doc_dir(id)?.join("doc.json")).with_context(|| format!("unknown document '{id}'"))?;
        Ok(serde_json::from_slice(&b)?)
    }

    fn save(&self, meta: &DocMeta, doc: &DocumentResult) -> Result<()> {
        let dir = self.doc_dir(&meta.id)?;
        write_atomic(&dir.join("doc.json"), &serde_json::to_vec(doc)?)?;
        write_atomic(&dir.join("meta.json"), &serde_json::to_vec_pretty(meta)?)
    }

    /// Preview JPEG of one page (for the review screen).
    pub fn preview(&self, id: &str, page: usize) -> Result<Vec<u8>> {
        std::fs::read(self.doc_dir(id)?.join(format!("p{:04}.jpg", page + 1))).context("page preview not found")
    }

    pub fn page_images(&self, id: &str, pages: usize) -> Result<Vec<Image>> {
        let dir = self.doc_dir(id)?;
        (0..pages).map(|i| ingod_imaging::load(&dir.join(format!("p{:04}.png", i + 1)))).collect()
    }

    /// Replaces one line's text (a person's correction); the page's text is rebuilt from its lines.
    pub fn edit_line(&self, id: &str, page: usize, line: usize, text: &str) -> Result<DocMeta> {
        let mut meta = self.meta(id)?;
        let mut doc = self.load(id)?;
        let p = doc.pages.get_mut(page).context("no such page")?;
        let l = p.lines.get_mut(line).context("no such line")?;
        let text = text.replace(['\r', '\n'], " ").trim().to_string();
        if l.text == text {
            return Ok(meta);
        }
        l.words = vec![ingod_contracts::Word { text: text.clone(), confidence: 1.0, quad: l.quad }];
        l.text = text;
        l.confidence = Some(1.0);
        l.flags.retain(|f| f != "low_confidence");
        l.flags.push("edited".into());
        p.text = page_text(p);
        p.source = Source::Edited;
        meta.edited = true;
        meta.unsure = count_unsure(&doc);
        self.save(&meta, &doc)?;
        Ok(meta)
    }

    pub fn rename(&self, id: &str, name: &str) -> Result<DocMeta> {
        let name = name.trim();
        if name.is_empty() {
            bail!("the name is empty");
        }
        let mut meta = self.meta(id)?;
        meta.name = name.to_string();
        let doc = self.load(id)?;
        self.save(&meta, &doc)?;
        Ok(meta)
    }

    /// Writes the document in each format into `out`; returns the files.
    pub fn export(&self, id: &str, formats: &[Format], out: &Path) -> Result<Vec<PathBuf>> {
        let mut meta = self.meta(id)?;
        let doc = self.load(id)?;
        let images = if formats.contains(&Format::Pdf) { self.page_images(id, doc.pages.len())? } else { Vec::new() };
        let files = ingod_export::write_all(&doc, &images, formats, out, &safe_stem(&meta.name))?;
        for f in &files {
            let s = f.display().to_string();
            if !meta.exports.contains(&s) {
                meta.exports.push(s);
            }
        }
        self.save(&meta, &doc)?;
        Ok(files)
    }

    /// Removes a read document from INGODOCR (its exported files and the original stay where they are).
    pub fn delete(&self, id: &str) -> Result<()> {
        let dir = self.doc_dir(id)?;
        if dir.is_dir() {
            std::fs::remove_dir_all(&dir).with_context(|| format!("cannot remove {}", dir.display()))?;
        }
        Ok(())
    }

    /// Drops documents older than `days` (0 keeps everything); returns how many.
    pub fn prune(&self, days: u32) -> usize {
        if days == 0 {
            return 0;
        }
        let limit = now().saturating_sub(days as u64 * 86_400);
        self.list().into_iter().filter(|m| m.created < limit).filter(|m| self.delete(&m.id).is_ok()).count()
    }

    /// Text search over every document: (id, name, page, line text) of the first hits.
    pub fn search(&self, query: &str, most: usize) -> Vec<(String, String, usize, String)> {
        let q = query.trim().to_lowercase();
        let mut hits = Vec::new();
        if q.is_empty() {
            return hits;
        }
        for m in self.list() {
            let Ok(doc) = self.load(&m.id) else { continue };
            for p in &doc.pages {
                for l in p.lines.iter().filter(|l| l.text.to_lowercase().contains(&q)) {
                    hits.push((m.id.clone(), m.name.clone(), p.page_index, l.text.clone()));
                    if hits.len() >= most {
                        return hits;
                    }
                }
            }
        }
        hits
    }
}

impl Draft {
    pub fn add_page(&mut self, img: &Image, mut page: PageResult) -> Result<()> {
        let n = self.doc.pages.len();
        page.page_index = n;
        std::fs::write(self.dir.join(format!("p{:04}.png", n + 1)), ingod_imaging::encode_png(img)?)?;
        let long = img.width.max(img.height);
        let small = if long > PREVIEW_SIDE {
            let (w, h) = ((img.width * PREVIEW_SIDE / long).max(1), (img.height * PREVIEW_SIDE / long).max(1));
            ingod_imaging::resize_area(img, w, h)
        } else {
            img.clone()
        };
        std::fs::write(self.dir.join(format!("p{:04}.jpg", n + 1)), ingod_imaging::encode_jpeg(&small, 82)?)?;
        self.meta.device = page.engine.device.clone();
        self.doc.pages.push(page);
        Ok(())
    }

    pub fn finish(mut self, store: &Store, seconds: f64) -> Result<DocMeta> {
        self.meta.pages = self.doc.pages.len();
        self.meta.lines = self.doc.pages.iter().map(|p| p.lines.len()).sum();
        self.meta.unsure = count_unsure(&self.doc);
        self.meta.seconds = seconds;
        store.save(&self.meta, &self.doc)?;
        Ok(self.meta)
    }

    /// Drops an unfinished document (cancelled or failed).
    pub fn abandon(self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn count_unsure(doc: &DocumentResult) -> usize {
    doc.pages.iter().flat_map(|p| &p.lines).filter(|l| l.flags.iter().any(|f| f == "low_confidence")).count()
}

/// A page's text from its lines: cells of a row apart by a space, rows on their own line.
pub fn page_text(p: &PageResult) -> String {
    let mut out = String::new();
    let mut last = None;
    for l in &p.lines {
        if last.is_some() {
            out.push_str(if last == Some(l.row) { " " } else { "\n" });
        }
        out.push_str(&l.text);
        last = Some(l.row);
    }
    out
}

/// A file name without characters Windows refuses.
pub fn safe_stem(name: &str) -> String {
    let s: String = name.chars().map(|c| if r#"<>:"/\|?*"#.contains(c) || c.is_control() { '_' } else { c }).collect();
    let s = s.trim().trim_end_matches('.').to_string();
    if s.is_empty() { "document".into() } else { s.chars().take(120).collect() }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path).with_context(|| format!("cannot save {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems_and_ids() {
        assert_eq!(safe_stem("a/b:c?.pdf."), "a_b_c_.pdf");
        assert_eq!(safe_stem("  "), "document");
        assert_ne!(new_id(), new_id());
        assert!(new_id().chars().all(|c| c.is_ascii_alphanumeric()));
    }
}
