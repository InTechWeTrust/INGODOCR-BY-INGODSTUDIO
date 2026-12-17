// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! DOCX and XLSX as minimal Office Open XML packages (ECMA-376), written as zip files.

use crate::{text::rows, xml_escape};
use anyhow::Result;
use ingod_contracts::DocumentResult;
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn package(parts: &[(&str, String)]) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, body) in parts {
        zip.start_file(*name, opts)?;
        zip.write_all(body.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}

const XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

/// A Word document: one paragraph per reading-order row (cells apart by a tab), a page break between pages.
/// Thai, Chinese, Japanese and Korean get fonts every Windows and Office install has.
pub fn docx(doc: &DocumentResult) -> Result<Vec<u8>> {
    let run_props = r#"<w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Microsoft YaHei" w:cs="Leelawadee UI"/><w:sz w:val="22"/><w:szCs w:val="24"/><w:lang w:val="en-US" w:bidi="th-TH"/></w:rPr>"#;
    let mut body = String::new();
    for (n, page) in doc.pages.iter().enumerate() {
        if n > 0 {
            body.push_str(r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#);
        }
        for row in rows(page) {
            body.push_str("<w:p>");
            for (k, cell) in row.iter().enumerate() {
                if k > 0 {
                    body.push_str(&format!("<w:r>{run_props}<w:tab/></w:r>"));
                }
                body.push_str(&format!(
                    r#"<w:r>{run_props}<w:t xml:space="preserve">{}</w:t></w:r>"#,
                    xml_escape(cell)
                ));
            }
            body.push_str("</w:p>");
        }
    }
    let document = format!(
        r#"{XML}<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1134" w:right="1134" w:bottom="1134" w:left="1134" w:header="567" w:footer="567" w:gutter="0"/></w:sectPr></w:body></w:document>"#
    );
    package(&[
        (
            "[Content_Types].xml",
            format!(
                r#"{XML}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"{XML}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#
            ),
        ),
        ("word/document.xml", document),
    ])
}

/// "A", "B", ... "Z", "AA" for a 0-based column.
fn column(mut c: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (c % 26) as u8);
        if c < 26 {
            break;
        }
        c = c / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

fn cell(r: usize, c: usize, v: &str) -> String {
    format!(r#"<c r="{}{}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#, column(c), r, xml_escape(v))
}

fn num_cell(r: usize, c: usize, v: f64) -> String {
    format!(r#"<c r="{}{}"><v>{v}</v></c>"#, column(c), r)
}

fn sheet(rows: &[String]) -> String {
    format!(
        r#"{XML}<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{}</sheetData></worksheet>"#,
        rows.concat()
    )
}

/// An Excel workbook. Sheet "Pages": each reading-order row is a spreadsheet row and each of its lines (a table's
/// cells) a column, so a scanned table lands in cells. Sheet "Lines": page, row, text and confidence of every line.
pub fn xlsx(doc: &DocumentResult) -> Result<Vec<u8>> {
    let mut grid = Vec::new();
    let mut r = 1;
    for (n, page) in doc.pages.iter().enumerate() {
        if doc.pages.len() > 1 {
            grid.push(format!(r#"<row r="{r}">{}</row>"#, cell(r, 0, &format!("— page {} —", n + 1))));
            r += 1;
        }
        for row in rows(page) {
            let cells: String = row.iter().enumerate().map(|(c, v)| cell(r, c, v)).collect();
            grid.push(format!(r#"<row r="{r}">{cells}</row>"#));
            r += 1;
        }
    }
    let mut lines = vec![format!(
        r#"<row r="1">{}{}{}{}</row>"#,
        cell(1, 0, "page"),
        cell(1, 1, "row"),
        cell(1, 2, "text"),
        cell(1, 3, "confidence")
    )];
    let mut r = 2;
    for (n, page) in doc.pages.iter().enumerate() {
        for l in &page.lines {
            let conf = l.confidence.map(|c| num_cell(r, 3, (c * 10_000.0).round() / 10_000.0)).unwrap_or_default();
            lines.push(format!(
                r#"<row r="{r}">{}{}{}{conf}</row>"#,
                num_cell(r, 0, (n + 1) as f64),
                num_cell(r, 1, (l.row + 1) as f64),
                cell(r, 2, &l.text)
            ));
            r += 1;
        }
    }
    let rel = |id: usize, kind: &str, target: &str| {
        format!(
            r#"<Relationship Id="rId{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}" Target="{target}"/>"#
        )
    };
    let ws = "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml";
    package(&[
        (
            "[Content_Types].xml",
            format!(
                r#"{XML}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{ws}"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="{ws}"/></Types>"#
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"{XML}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{}</Relationships>"#,
                rel(1, "officeDocument", "xl/workbook.xml")
            ),
        ),
        (
            "xl/workbook.xml",
            format!(
                r#"{XML}<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Pages" sheetId="1" r:id="rId1"/><sheet name="Lines" sheetId="2" r:id="rId2"/></sheets></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            format!(
                r#"{XML}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{}{}</Relationships>"#,
                rel(1, "worksheet", "worksheets/sheet1.xml"),
                rel(2, "worksheet", "worksheets/sheet2.xml")
            ),
        ),
        ("xl/worksheets/sheet1.xml", sheet(&grid)),
        ("xl/worksheets/sheet2.xml", sheet(&lines)),
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    fn column_names() {
        assert_eq!(super::column(0), "A");
        assert_eq!(super::column(25), "Z");
        assert_eq!(super::column(26), "AA");
        assert_eq!(super::column(701), "ZZ");
    }
}
