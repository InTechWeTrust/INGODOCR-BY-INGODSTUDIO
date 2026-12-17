// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Every file INGODOCR writes from a read document: searchable PDF (the page pictures with an invisible, selectable
//! text layer), Markdown, DOCX, XLSX and TXT. Written directly: no Office, no PDF library, no Python.

mod ooxml;
mod pdf;
mod text;

use anyhow::{Result, bail};
use ingod_contracts::DocumentResult;
use ingod_imaging::Image;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Md,
    Docx,
    Xlsx,
    Txt,
}

impl Format {
    pub const ALL: [Format; 5] = [Format::Pdf, Format::Md, Format::Docx, Format::Xlsx, Format::Txt];

    pub fn ext(self) -> &'static str {
        match self {
            Format::Pdf => "pdf",
            Format::Md => "md",
            Format::Docx => "docx",
            Format::Xlsx => "xlsx",
            Format::Txt => "txt",
        }
    }

    pub fn parse(name: &str) -> Result<Format> {
        Ok(match name.trim().trim_start_matches('.').to_ascii_lowercase().as_str() {
            "pdf" => Format::Pdf,
            "md" | "markdown" => Format::Md,
            "docx" | "word" => Format::Docx,
            "xlsx" | "excel" => Format::Xlsx,
            "txt" | "text" => Format::Txt,
            other => bail!("unknown export format '{other}' (pdf, md, docx, xlsx, txt)"),
        })
    }

    /// "pdf,docx" -> [Pdf, Docx]; "all" -> every format.
    pub fn parse_list(list: &str) -> Result<Vec<Format>> {
        if list.trim().eq_ignore_ascii_case("all") {
            return Ok(Self::ALL.to_vec());
        }
        let mut out = Vec::new();
        for f in list.split(',').filter(|s| !s.trim().is_empty()) {
            let f = Self::parse(f)?;
            if !out.contains(&f) {
                out.push(f);
            }
        }
        Ok(out)
    }
}

/// Bytes of one export. `pages` are the page pictures (only the PDF uses them; one per page of `doc`).
pub fn render(doc: &DocumentResult, pages: &[Image], format: Format) -> Result<Vec<u8>> {
    match format {
        Format::Txt => Ok(text::txt(doc).into_bytes()),
        Format::Md => Ok(text::markdown(doc).into_bytes()),
        Format::Docx => ooxml::docx(doc),
        Format::Xlsx => ooxml::xlsx(doc),
        Format::Pdf => pdf::searchable(doc, pages),
    }
}

/// Writes `stem.<ext>` for every format into `dir`, each through a temporary file and a rename (no half-written
/// files). Returns the paths written. The document's own source file is never overwritten: when `stem.<ext>` would
/// be that file (a.pdf read and exported as PDF into the same folder), the exports are named `stem (OCR).<ext>`.
pub fn write_all(
    doc: &DocumentResult,
    pages: &[Image],
    formats: &[Format],
    dir: &Path,
    stem: &str,
) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir)?;
    let source = std::fs::canonicalize(&doc.source_file).ok();
    let hits_source = |stem: &str| {
        formats.iter().any(|f| {
            let p = dir.join(format!("{stem}.{}", f.ext()));
            source.is_some() && std::fs::canonicalize(&p).ok() == source
        })
    };
    let owned;
    let stem = if hits_source(stem) {
        owned = format!("{stem} (OCR)");
        owned.as_str()
    } else {
        stem
    };
    let mut out = Vec::new();
    for &f in formats {
        let path = dir.join(format!("{stem}.{}", f.ext()));
        let tmp = dir.join(format!(".{stem}.{}.part", f.ext()));
        std::fs::write(&tmp, render(doc, pages, f)?)?;
        std::fs::rename(&tmp, &path)?;
        out.push(path);
    }
    Ok(out)
}

/// XML text and attribute escaping, without the characters XML 1.0 forbids.
pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests;
