// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Plain text and Markdown.

use ingod_contracts::{DocumentResult, PageResult};

/// Lines of one reading-order row joined by a space, rows by newlines, pages by a form feed (as the engine joins).
pub fn txt(doc: &DocumentResult) -> String {
    let mut s = doc.text();
    s.push('\n');
    s
}

/// The rows of a page, each row's lines (cells) apart.
pub(crate) fn rows(page: &PageResult) -> Vec<Vec<&str>> {
    let mut rows: Vec<Vec<&str>> = Vec::new();
    let mut last = None;
    for l in &page.lines {
        if last != Some(l.row) {
            rows.push(Vec::new());
            last = Some(l.row);
        }
        if let Some(r) = rows.last_mut() {
            r.push(l.text.as_str());
        }
    }
    rows
}

fn md_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, c) in s.chars().enumerate() {
        if matches!(c, '\\' | '`' | '*' | '_' | '|' | '<' | '>') || (i == 0 && matches!(c, '#' | '-' | '+')) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Markdown: one section per page; runs of rows with the same number (2+) of cells become a table.
pub fn markdown(doc: &DocumentResult) -> String {
    let mut out = String::new();
    let many = doc.pages.len() > 1;
    for (n, page) in doc.pages.iter().enumerate() {
        if many {
            if n > 0 {
                out.push_str("\n---\n\n");
            }
            out.push_str(&format!("<!-- page {} -->\n\n", n + 1));
        }
        let rows = rows(page);
        let mut i = 0;
        while i < rows.len() {
            let cells = rows[i].len();
            let mut j = i;
            while j < rows.len() && cells >= 2 && rows[j].len() == cells {
                j += 1;
            }
            if j - i >= 2 {
                for (k, r) in rows[i..j].iter().enumerate() {
                    out.push_str("| ");
                    out.push_str(&r.iter().map(|c| md_escape(c)).collect::<Vec<_>>().join(" | "));
                    out.push_str(" |\n");
                    if k == 0 {
                        out.push_str(&format!("|{}\n", " --- |".repeat(cells)));
                    }
                }
                out.push('\n');
                i = j;
            } else {
                out.push_str(&md_escape(&rows[i].join(" ")));
                out.push_str("\n\n");
                i += 1;
            }
        }
    }
    out
}
