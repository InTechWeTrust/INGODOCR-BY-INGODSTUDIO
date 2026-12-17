// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Searchable PDF: each page is its picture (JPEG) with every recognised word laid over it as invisible text
//! (render mode 3) in a glyph-less font, stretched to the word's box, so text can be searched, selected and copied
//! in place. The font is built here: one empty glyph, every character mapped to it, a ToUnicode map from character
//! code to Unicode (the approach Tesseract's PDF renderer uses). Thai, CJK and Latin need no real font file.

use anyhow::Result;
use flate2::{Compression, write::ZlibEncoder};
use ingod_contracts::{DocumentResult, PageResult, Quad};
use ingod_imaging::{Image, encode_jpeg};
use std::io::Write;

/// A minimal TrueType font: 2 empty glyphs (.notdef and the blank), 1000 units per em, advance 500.
fn glyphless_font() -> Vec<u8> {
    let be16 = |v: u16| v.to_be_bytes();
    let be32 = |v: u32| v.to_be_bytes();
    let mut head = Vec::new();
    head.extend(be32(0x0001_0000)); // version
    head.extend(be32(0x0001_0000)); // fontRevision
    head.extend(be32(0)); // checkSumAdjustment, set below
    head.extend(be32(0x5F0F_3CF5)); // magic
    head.extend(be16(0x000B)); // flags
    head.extend(be16(1000)); // unitsPerEm
    head.extend([0u8; 16]); // created, modified
    for v in [0i16, 0, 500, 1000] {
        head.extend(v.to_be_bytes()); // bbox
    }
    head.extend(be16(0)); // macStyle
    head.extend(be16(3)); // lowestRecPPEM
    head.extend(2i16.to_be_bytes()); // fontDirectionHint
    head.extend(be16(0)); // indexToLocFormat: short
    head.extend(be16(0)); // glyphDataFormat
    let mut hhea = Vec::new();
    hhea.extend(be32(0x0001_0000));
    for v in [1000i16, 0, 0] {
        hhea.extend(v.to_be_bytes()); // ascender, descender, lineGap
    }
    hhea.extend(be16(500)); // advanceWidthMax
    for v in [0i16, 0, 500, 1, 0, 0, 0, 0, 0, 0, 0] {
        hhea.extend(v.to_be_bytes()); // minLSB, minRSB, xMaxExtent, caretSlopeRise/Run, caretOffset, 4 reserved, metricDataFormat
    }
    hhea.extend(be16(2)); // numberOfHMetrics
    let mut maxp = Vec::new();
    maxp.extend(be32(0x0001_0000));
    maxp.extend(be16(2)); // numGlyphs
    for v in [0u16, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0] {
        maxp.extend(be16(v));
    }
    let mut hmtx = Vec::new();
    for _ in 0..2 {
        hmtx.extend(be16(500));
        hmtx.extend(be16(0));
    }
    let loca = vec![0u8; 6];
    let glyf = vec![0u8; 4];
    let tables: [(&[u8; 4], Vec<u8>); 6] =
        [(b"glyf", glyf), (b"head", head), (b"hhea", hhea), (b"hmtx", hmtx), (b"loca", loca), (b"maxp", maxp)];
    let checksum = |d: &[u8]| -> u32 {
        d.chunks(4).fold(0u32, |s, c| {
            let mut w = [0u8; 4];
            w[..c.len()].copy_from_slice(c);
            s.wrapping_add(u32::from_be_bytes(w))
        })
    };
    let mut out = Vec::new();
    out.extend(be32(0x0001_0000));
    out.extend(be16(tables.len() as u16));
    out.extend(be16(64)); // searchRange
    out.extend(be16(2)); // entrySelector
    out.extend(be16(32)); // rangeShift
    let mut offset = 12 + 16 * tables.len();
    let mut head_at = 0;
    for (tag, data) in &tables {
        out.extend(*tag);
        out.extend(be32(checksum(data)));
        out.extend(be32(offset as u32));
        out.extend(be32(data.len() as u32));
        if *tag == b"head" {
            head_at = offset;
        }
        offset += data.len().div_ceil(4) * 4;
    }
    for (_, data) in &tables {
        out.extend(data);
        out.resize(out.len().div_ceil(4) * 4, 0);
    }
    let adjust = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
    out[head_at + 8..head_at + 12].copy_from_slice(&adjust.to_be_bytes());
    out
}

fn deflate(data: &[u8]) -> Result<Vec<u8>> {
    let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
    z.write_all(data)?;
    Ok(z.finish()?)
}

struct Pdf {
    buf: Vec<u8>,
    offsets: Vec<usize>,
}

impl Pdf {
    fn new() -> Self {
        Self { buf: b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec(), offsets: Vec::new() }
    }

    /// Writes object `id` (ids are given out in order from 1).
    fn obj(&mut self, id: usize, dict: &str, stream: Option<&[u8]>) {
        if self.offsets.len() < id {
            self.offsets.resize(id, 0);
        }
        self.offsets[id - 1] = self.buf.len();
        self.buf.extend(format!("{id} 0 obj\n{dict}").as_bytes());
        if let Some(s) = stream {
            self.buf.extend(b"\nstream\n");
            self.buf.extend(s);
            self.buf.extend(b"\nendstream");
        }
        self.buf.extend(b"\nendobj\n");
    }

    fn finish(mut self) -> Vec<u8> {
        let xref = self.buf.len();
        self.buf.extend(format!("xref\n0 {}\n0000000000 65535 f \n", self.offsets.len() + 1).as_bytes());
        for o in &self.offsets {
            self.buf.extend(format!("{o:010} 00000 n \n").as_bytes());
        }
        self.buf.extend(
            format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", self.offsets.len() + 1)
                .as_bytes(),
        );
        self.buf
    }
}

/// Two-byte character codes (UTF-16 BMP; anything else as U+FFFD) in hex.
fn hex_codes(s: &str) -> (String, usize) {
    let mut out = String::new();
    let mut n = 0;
    for c in s.chars() {
        let u = if (c as u32) < 0x10000 && !(0xD800..0xE000).contains(&(c as u32)) { c as u32 } else { 0xFFFD };
        out.push_str(&format!("{u:04X}"));
        n += 1;
    }
    (out, n)
}

fn num(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The invisible words of one page, in a content stream fragment; `k` = points per pixel, `h` = page height in pt.
fn text_layer(page: &PageResult, k: f64, h: f64) -> String {
    let mut s = String::from("BT\n3 Tr\n");
    for line in &page.lines {
        let words: Vec<(&str, &Quad)> = if line.words.is_empty() {
            vec![(line.text.as_str(), &line.quad)]
        } else {
            line.words.iter().map(|w| (w.text.as_str(), &w.quad)).collect()
        };
        let last = words.len().saturating_sub(1);
        for (i, (text, q)) in words.into_iter().enumerate() {
            let p = |pt: [f64; 2]| [pt[0] * k, h - pt[1] * k];
            let (p0, p1, p3) = (p(q[0]), p(q[1]), p(q[3]));
            let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
            let width = dx.hypot(dy);
            let height = (p3[0] - p0[0]).hypot(p3[1] - p0[1]);
            if width < 0.5 || height < 0.5 || text.is_empty() {
                continue;
            }
            let (cos, sin) = (dx / width, dy / width);
            let size = height;
            let (codes, n) = hex_codes(text);
            let tz = 100.0 * width / (n as f64 * 0.5 * size);
            let space = if i < last { "0020" } else { "" };
            s.push_str(&format!(
                "/F0 {} Tf {} Tz {} {} {} {} {} {} Tm <{codes}{space}> Tj\n",
                num(size),
                num(tz),
                num(cos),
                num(sin),
                num(-sin),
                num(cos),
                num(p3[0] + 0.15 * height * sin),
                num(p3[1] + 0.15 * height * cos)
            ));
        }
    }
    s.push_str("ET\n");
    s
}

/// The searchable PDF of a document; `pages` are its pictures (a page without one is blank with the text layer).
pub fn searchable(doc: &DocumentResult, pages: &[Image]) -> Result<Vec<u8>> {
    let mut pdf = Pdf::new();
    // 1 catalog, 2 pages, 3 font, 4 CID font, 5 ToUnicode, 6 descriptor, 7 CIDToGIDMap, 8 font file, 9.. pages
    let n = doc.pages.len();
    let page_id = |i: usize| 9 + 3 * i;
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", page_id(i))).collect();
    pdf.obj(1, "<< /Type /Catalog /Pages 2 0 R >>", None);
    pdf.obj(2, &format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")), None);
    pdf.obj(3, "<< /Type /Font /Subtype /Type0 /BaseFont /GlyphLessFont /Encoding /Identity-H /DescendantFonts [4 0 R] /ToUnicode 5 0 R >>", None);
    pdf.obj(
        4,
        "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /GlyphLessFont /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 6 0 R /DW 500 /CIDToGIDMap 7 0 R >>",
        None,
    );
    let mut cmap = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    for block in (0..256).collect::<Vec<u32>>().chunks(100) {
        cmap.push_str(&format!("{} beginbfrange\n", block.len()));
        for hi in block {
            cmap.push_str(&format!("<{hi:02X}00> <{hi:02X}FF> <{hi:02X}00>\n"));
        }
        cmap.push_str("endbfrange\n");
    }
    cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    let cmap = deflate(cmap.as_bytes())?;
    pdf.obj(5, &format!("<< /Length {} /Filter /FlateDecode >>", cmap.len()), Some(&cmap));
    pdf.obj(
        6,
        "<< /Type /FontDescriptor /FontName /GlyphLessFont /Flags 5 /FontBBox [0 0 500 1000] /ItalicAngle 0 /Ascent 1000 /Descent 0 /CapHeight 1000 /StemV 80 /FontFile2 8 0 R >>",
        None,
    );
    let mut map = Vec::with_capacity(65536 * 2);
    for _ in 0..65536 {
        map.extend([0u8, 1]);
    }
    let map = deflate(&map)?;
    pdf.obj(7, &format!("<< /Length {} /Filter /FlateDecode >>", map.len()), Some(&map));
    let font = glyphless_font();
    let packed = deflate(&font)?;
    pdf.obj(8, &format!("<< /Length {} /Length1 {} /Filter /FlateDecode >>", packed.len(), font.len()), Some(&packed));
    for (i, page) in doc.pages.iter().enumerate() {
        let img = pages.get(i);
        let (wpx, hpx) = img.map_or((page.width.max(1), page.height.max(1)), |m| (m.width, m.height));
        // As wide as A4 (portrait) or as tall (landscape): prints at a sensible size whatever the scan's DPI.
        let k = if wpx <= hpx { 595.276 / wpx as f64 } else { 595.276 / hpx as f64 };
        let (wpt, hpt) = (wpx as f64 * k, hpx as f64 * k);
        // the words' boxes are in the page's own pixels
        let kx = if page.width > 0 { wpt / page.width as f64 } else { k };
        let mut content = String::new();
        let mut resources = String::from("/Font << /F0 3 0 R >>");
        if let Some(img) = img {
            let jpeg = encode_jpeg(img, 85)?;
            let cs = if img.channels == 1 { "/DeviceGray" } else { "/DeviceRGB" };
            pdf.obj(
                page_id(i) + 2,
                &format!(
                    "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace {cs} /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>",
                    img.width,
                    img.height,
                    jpeg.len()
                ),
                Some(&jpeg),
            );
            content.push_str(&format!("q {} 0 0 {} 0 0 cm /Im0 Do Q\n", num(wpt), num(hpt)));
            resources.push_str(&format!(" /XObject << /Im0 {} 0 R >>", page_id(i) + 2));
        } else {
            pdf.obj(page_id(i) + 2, "null", None);
        }
        content.push_str(&text_layer(page, kx, hpt));
        let packed = deflate(content.as_bytes())?;
        pdf.obj(page_id(i) + 1, &format!("<< /Length {} /Filter /FlateDecode >>", packed.len()), Some(&packed));
        pdf.obj(
            page_id(i),
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << {resources} >> /Contents {} 0 R >>",
                num(wpt),
                num(hpt),
                page_id(i) + 1
            ),
            None,
        );
    }
    Ok(pdf.finish())
}
