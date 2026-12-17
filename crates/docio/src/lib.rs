// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! What INGODOCR can open: pictures, and PDF files as page pictures rendered by PDFium (bblanchon/pdfium-binaries,
//! BSD-3-Clause / Apache-2.0, loaded from pdfium.dll beside the program). Pages are handed over one at a time, so
//! a 500-page PDF never sits in memory at once.

use anyhow::{Context, Result, bail};
use ingod_imaging::Image;
use pdfium_render::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Picture files INGODOCR reads.
pub const PICTURES: [&str; 8] = ["png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp", "jfif"];

/// Resolution PDF pages are rendered at for OCR.
pub const PDF_DPI: f32 = 300.0;
/// Longest side of a rendered page, in pixels (an A3 page at 300 DPI is about 4,960).
pub const MAX_SIDE: u32 = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Picture,
    Pdf,
}

pub fn kind(path: &Path) -> Result<Kind> {
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    if ext == "pdf" {
        return Ok(Kind::Pdf);
    }
    if PICTURES.contains(&ext.as_str()) {
        return Ok(Kind::Picture);
    }
    bail!("{}: INGODOCR reads PDF files and pictures ({})", path.display(), PICTURES.join(", "))
}

/// Where pdfium.dll is: INGODOCR_PDFIUM, beside the program, `third-party\pdfium` beside it (the installer's
/// place, with its licences), or the source tree's `resources\pdfium` when run from `target\<profile>[\deps]`.
fn pdfium_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(p) = std::env::var_os("INGODOCR_PDFIUM") {
        dirs.push(PathBuf::from(p));
    }
    if let Some(exe) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        dirs.push(exe.clone());
        dirs.push(exe.join("third-party").join("pdfium"));
        dirs.push(exe.join("../../resources/pdfium"));
        dirs.push(exe.join("../../../resources/pdfium"));
    }
    dirs
}

/// PDFium behind one lock. With the `thread_safe` feature every call already goes through pdfium-render's own lock;
/// the bindings trait object just does not say so, hence the wrapper.
struct Shared(Pdfium);
// SAFETY: only used through the Mutex below, one thread at a time.
unsafe impl Send for Shared {}

static PDFIUM: OnceLock<std::result::Result<Mutex<Shared>, String>> = OnceLock::new();

fn with_pdfium<T>(f: impl FnOnce(&Pdfium) -> Result<T>) -> Result<T> {
    let bound = PDFIUM.get_or_init(|| {
        // Android: libpdfium.so is one of the app's own native libraries
        #[cfg(target_os = "android")]
        if let Ok(bindings) = Pdfium::bind_to_system_library() {
            return Ok(Mutex::new(Shared(Pdfium::new(bindings))));
        }
        for dir in pdfium_dirs() {
            let lib = Pdfium::pdfium_platform_library_name_at_path(&dir);
            if lib.is_file()
                && let Ok(bindings) = Pdfium::bind_to_library(&lib)
            {
                return Ok(Mutex::new(Shared(Pdfium::new(bindings))));
            }
        }
        Err("PDFium (pdfium.dll) was not found beside the program; reinstall INGODOCR".to_string())
    });
    match bound {
        Ok(m) => f(&m.lock().map_err(|_| anyhow::anyhow!("PDFium busy"))?.0),
        Err(e) => bail!("{e}"),
    }
}

/// Whether PDF files can be opened (PDFium found).
pub fn pdf_ready() -> bool {
    with_pdfium(|_| Ok(())).is_ok()
}

/// Number of pages of a file (1 for a picture).
pub fn page_count(path: &Path) -> Result<usize> {
    match kind(path)? {
        Kind::Picture => Ok(1),
        Kind::Pdf => with_pdfium(|p| {
            let doc = p.load_pdf_from_file(path, None).map_err(|e| open_error(path, e))?;
            Ok(doc.pages().len() as usize)
        }),
    }
}

fn open_error(path: &Path, e: PdfiumError) -> anyhow::Error {
    let msg = format!("{e:?}");
    if msg.contains("Password") {
        anyhow::anyhow!("{}: the PDF is password-protected", path.display())
    } else {
        anyhow::anyhow!("{}: cannot open the PDF ({msg})", path.display())
    }
}

/// Every page of a file as a BGR picture, one at a time: `each(index, total, picture)`.
pub fn for_each_page(path: &Path, mut each: impl FnMut(usize, usize, Image) -> Result<()>) -> Result<usize> {
    match kind(path)? {
        Kind::Picture => {
            let img = ingod_imaging::load(path)?;
            each(0, 1, img)?;
            Ok(1)
        }
        Kind::Pdf => with_pdfium(|p| {
            let doc = p.load_pdf_from_file(path, None).map_err(|e| open_error(path, e))?;
            let pages = doc.pages();
            let total = pages.len() as usize;
            for i in 0..total {
                let page = pages.get(i as PdfPageIndex).with_context(|| format!("page {}", i + 1))?;
                let img = render(&page)?;
                drop(page);
                each(i, total, img)?;
            }
            Ok(total)
        }),
    }
}

/// One PDF page at PDF_DPI (white background, form fields drawn), longest side at most MAX_SIDE.
fn render(page: &PdfPage) -> Result<Image> {
    let (wpt, hpt) = (page.width().value, page.height().value);
    let mut w = (wpt / 72.0 * PDF_DPI).round().max(1.0) as u32;
    let mut h = (hpt / 72.0 * PDF_DPI).round().max(1.0) as u32;
    let long = w.max(h);
    if long > MAX_SIDE {
        w = (w as u64 * MAX_SIDE as u64 / long as u64).max(1) as u32;
        h = (h as u64 * MAX_SIDE as u64 / long as u64).max(1) as u32;
    }
    let config = PdfRenderConfig::new().set_target_size(w as Pixels, h as Pixels).render_form_data(true);
    let bitmap = page.render_with_config(&config).context("PDFium could not draw the page")?;
    let (bw, bh) = (bitmap.width() as usize, bitmap.height() as usize);
    let rgba = bitmap.as_rgba_bytes();
    let mut out = Image::new(bw, bh, 3);
    for (o, p) in out.data.chunks_exact_mut(3).zip(rgba.chunks_exact(4)) {
        // over white, in case the page leaves pixels transparent
        let a = p[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        o[0] = mix(p[2]);
        o[1] = mix(p[1]);
        o[2] = mix(p[0]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(kind(Path::new("a.PDF")).unwrap(), Kind::Pdf);
        assert_eq!(kind(Path::new("a.jpeg")).unwrap(), Kind::Picture);
        assert!(kind(Path::new("a.docx")).is_err());
    }

    #[test]
    fn renders_a_pdf_made_by_the_exporter() {
        // A PDF from a picture: write one with a blank page and read it back through PDFium.
        let dir = std::env::temp_dir().join(format!("ingodocr-docio-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pdf = dir.join("blank.pdf");
        std::fs::write(&pdf, b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 72 144]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n").unwrap();
        if !pdf_ready() {
            eprintln!("PDFium not found: run tools\\fetch-pdfium.ps1");
            return;
        }
        let mut sizes = Vec::new();
        let n = for_each_page(&pdf, |_, _, img| {
            sizes.push((img.width, img.height, img.data[0]));
            Ok(())
        })
        .unwrap();
        assert_eq!(n, 1);
        assert_eq!(sizes, vec![(300, 600, 255)]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
