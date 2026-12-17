// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
use super::*;
use ingod_contracts::{Line, PageResult, Word};

fn sample() -> DocumentResult {
    let q = |x0: f64, y0: f64, x1: f64, y1: f64| [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let line = |t: &str, row: usize, quad| Line {
        text: t.into(),
        confidence: Some(0.98),
        row,
        quad,
        words: Vec::new(),
        flags: Vec::new(),
    };
    let mut first = line("ราคาสินค้า 1,250.75 บาท", 0, q(10.0, 10.0, 400.0, 40.0));
    first.words = vec![
        Word { text: "ราคาสินค้า".into(), confidence: 0.99, quad: q(10.0, 10.0, 200.0, 40.0) },
        Word { text: "1,250.75".into(), confidence: 0.97, quad: q(210.0, 10.0, 330.0, 40.0) },
        Word { text: "บาท".into(), confidence: 0.98, quad: q(340.0, 10.0, 400.0, 40.0) },
    ];
    let page = PageResult {
        width: 500,
        height: 300,
        text: "ราคาสินค้า 1,250.75 บาท\nกระดาษ A4 2\nหมึก <ดำ> 1".into(),
        lines: vec![
            first,
            line("กระดาษ A4", 1, q(10.0, 60.0, 200.0, 90.0)),
            line("2", 1, q(300.0, 60.0, 320.0, 90.0)),
            line("หมึก <ดำ>", 2, q(10.0, 110.0, 200.0, 140.0)),
            line("1", 2, q(300.0, 110.0, 320.0, 140.0)),
        ],
        ..Default::default()
    };
    DocumentResult::new("sample.png", vec![page])
}

#[test]
fn formats_parse() {
    assert_eq!(Format::parse_list("pdf, DOCX,txt").unwrap(), vec![Format::Pdf, Format::Docx, Format::Txt]);
    assert_eq!(Format::parse_list("all").unwrap().len(), 5);
    assert!(Format::parse("odt").is_err());
}

#[test]
fn text_and_markdown() {
    let doc = sample();
    assert!(String::from_utf8(render(&doc, &[], Format::Txt).unwrap()).unwrap().starts_with("ราคาสินค้า"));
    let md = String::from_utf8(render(&doc, &[], Format::Md).unwrap()).unwrap();
    assert!(md.contains("| กระดาษ A4 | 2 |"), "{md}");
    assert!(md.contains("| --- | --- |"));
    assert!(md.contains("\\<ดำ\\>"));
}

#[test]
fn office_files_are_zip_packages() {
    let doc = sample();
    for f in [Format::Docx, Format::Xlsx] {
        let bytes = render(&doc, &[], f).unwrap();
        assert_eq!(&bytes[..2], b"PK");
    }
}

#[test]
fn pdf_has_pages_text_and_image() {
    let doc = sample();
    let img = Image::filled(500, 300, &[255, 255, 255]);
    let pdf = render(&doc, &[img], Format::Pdf).unwrap();
    let s = String::from_utf8_lossy(&pdf);
    assert!(s.starts_with("%PDF-1.7"));
    assert!(s.contains("/Count 1"));
    assert!(s.contains("/DCTDecode"));
    assert!(s.trim_end().ends_with("%%EOF"));
}

#[test]
fn never_overwrites_the_source() {
    use ingod_contracts::DocumentResult;
    let dir = std::env::temp_dir().join(format!("ingodocr-src-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("scan.txt");
    std::fs::write(&src, b"original").unwrap();
    let doc = DocumentResult::new(src.display().to_string(), Vec::new());
    let files = crate::write_all(&doc, &[], &[crate::Format::Txt, crate::Format::Md], &dir, "scan").unwrap();
    assert_eq!(std::fs::read(&src).unwrap(), b"original");
    assert!(files.iter().all(|f| f.file_name().unwrap().to_string_lossy().starts_with("scan (OCR).")), "{files:?}");
    let _ = std::fs::remove_dir_all(dir);
}
