// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! A whole page: orientation and deskew, recognition with gap splitting, reading order, fragments and floating
//! marks, the ๙ judge, the line filter, word boxes and the joined text (LineOCR.read in line_engine.py).
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

use super::OpenThai;
use super::lines::{CharRead, LineRead, crop_line, f32q, nine_window, pyround, split_one};
use super::order::{column_order, columns_page, line_height, page_skew, reading_order};
use crate::geom::{self, IDENTITY, Quad, median};
use crate::thai;
use anyhow::Result;
use ingod_imaging::{self as im, Image};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub confidence: f64,
    pub quad: Quad,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub confidence: f64,
    pub row: usize,
    pub quad: Quad,
    pub words: Vec<Word>,
}

/// A line the filter left out, and why ("empty", "low_confidence", "too_short", "invalid_thai").
#[derive(Clone, Debug, PartialEq)]
pub struct Dropped {
    pub text: String,
    pub confidence: f64,
    pub row: usize,
    pub quad: Quad,
    pub reason: &'static str,
}

/// What one page read gives: boxes are in the picture as given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub text: String,
    pub lines: Vec<Line>,
    pub dropped: Vec<Dropped>,
    pub text_angle: f64,
    /// Degrees the page was turned clockwise before reading: 0, 90, 180 or 270.
    pub rotation: u32,
}

/// The working state of one page: boxes, their readings, rows in reading order.
pub(super) struct Page {
    pub boxes: Vec<Quad>,
    pub rec: Vec<(String, f64)>,
    pub chars: Vec<Option<Vec<CharRead>>>,
    pub rows: Vec<Vec<usize>>,
    pub angle: f64,
}

/// +1 for a box at least `ratio` times taller than wide, -1 for one that much wider than tall, 0 otherwise.
fn vertical(b: &Quad, ratio: f64) -> i32 {
    let (w, h) = (geom::width(b), geom::height(b));
    if h >= ratio * w.max(1.0) {
        1
    } else if w >= ratio * h.max(1.0) {
        -1
    } else {
        0
    }
}

/// Rotate so lines leaning by `angle` degrees run level; the canvas grows to fit and is filled with the page's own
/// border colour. Returns the picture and the 3x3 map into it.
fn deskew(img: &Image, angle: f64) -> (Image, [[f64; 3]; 3]) {
    let (w, h) = (img.width as f64, img.height as f64);
    let mut m = im::rotation_matrix(w / 2.0, h / 2.0, angle, 1.0);
    let (c, s) = (m[0][0].abs(), m[0][1].abs());
    let nw = pyround(h * s + w * c) as usize;
    let nh = pyround(h * c + w * s) as usize;
    m[0][2] += nw as f64 / 2.0 - w / 2.0;
    m[1][2] += nh as f64 / 2.0 - h / 2.0;
    let mut fill = Vec::with_capacity(img.channels);
    for ch in 0..img.channels {
        let mut edge = Vec::with_capacity(2 * (img.width + img.height));
        for x in 0..img.width {
            edge.push(img.at(x, 0, ch) as f64);
        }
        for x in 0..img.width {
            edge.push(img.at(x, img.height - 1, ch) as f64);
        }
        for y in 0..img.height {
            edge.push(img.at(0, y, ch) as f64);
        }
        for y in 0..img.height {
            edge.push(img.at(img.width - 1, y, ch) as f64);
        }
        fill.push(median(&edge) as u8);
    }
    let out = im::warp_affine_cubic(img, &m, nw, nh, &fill);
    (out, [m[0], m[1], [0.0, 0.0, 1.0]])
}

/// Median distance between consecutive spacing characters inside words, as a share of the line width.
fn advance(tokens: &[Vec<&CharRead>]) -> f64 {
    let mut steps = Vec::new();
    for tok in tokens {
        let xs: Vec<f64> =
            tok.iter().filter(|c| c.ch.chars().next().is_some_and(|ch| !thai::is_mark(ch))).map(|c| c.x0).collect();
        steps.extend(xs.windows(2).filter(|p| p[1] > p[0]).map(|p| p[1] - p[0]));
    }
    if !steps.is_empty() {
        return median(&steps);
    }
    let n: usize = tokens.iter().map(Vec::len).sum();
    match (tokens.first().and_then(|t| t.first()), tokens.last().and_then(|t| t.last())) {
        (Some(first), Some(last)) => (last.x1 - first.x0) / n.max(1) as f64,
        _ => 0.0,
    }
}

/// Words of one line with their boxes, cut from the recognizer's character positions.
fn words(chars: Option<&Vec<CharRead>>, b: &Quad, text: &str, conf: f64) -> Vec<Word> {
    let whole = vec![Word { text: text.to_string(), confidence: conf, quad: *b }];
    let Some(chars) = chars.filter(|c| !c.is_empty()) else { return whole };
    let (mut tokens, mut cur, mut gaps): (Vec<Vec<&CharRead>>, Vec<&CharRead>, Vec<f64>) =
        (Vec::new(), Vec::new(), Vec::new());
    for c in chars {
        if c.ch.is_empty() || c.ch.chars().next().is_some_and(char::is_whitespace) {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
                gaps.push((c.x0 + c.x1) / 2.0);
            } else if let Some(g) = gaps.last_mut() {
                *g = (*g + (c.x0 + c.x1) / 2.0) / 2.0;
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    let adv = advance(&tokens);
    let mut out = Vec::new();
    for (n, tok) in tokens.iter().enumerate() {
        let t = thai::fix_scripts(&thai::canonical(&tok.iter().map(|c| c.ch.as_str()).collect::<String>()));
        if t.is_empty() {
            continue;
        }
        let (first, last) = (tok[0].x0, tok[tok.len() - 1].x1);
        let x0 =
            if n > 0 { first.min((gaps[n - 1] + 0.2 * adv).max(first - 0.5 * adv)) } else { (first - adv).max(0.0) };
        let x1 = if n < gaps.len() && n < tokens.len() - 1 {
            last.max((gaps[n] - 0.2 * adv).min(last + 0.5 * adv))
        } else {
            (last + 0.5 * adv).min(1.0)
        };
        let along = |t: f64, a: usize, z: usize| geom::add(b[a], geom::scale(geom::sub(b[z], b[a]), t));
        let quad = [along(x0, 0, 1), along(x1, 0, 1), along(x1, 3, 2), along(x0, 3, 2)];
        let confidence = tok.iter().map(|c| c.prob).sum::<f64>() / tok.len() as f64;
        out.push(Word { text: t, confidence, quad });
    }
    if out.is_empty() { whole } else { out }
}

impl OpenThai {
    /// Reads one page picture (BGR or grey).
    pub fn read(&self, image: &Image) -> Result<Read> {
        let mut img = image.to_bgr();
        let mut boxes = self.detect(&img)?;
        let (h, w) = (img.height, img.width);
        if boxes.is_empty() && h <= 200 && w as f64 >= 1.5 * h as f64 {
            // a single line or field crop: read the whole picture as one line
            let (wf, hf) = (w as f64 - 1.0, h as f64 - 1.0);
            boxes = vec![[[0.0, 0.0], [wf, 0.0], [wf, hf], [0.0, hf]]];
        }
        let oc = self.cfg.ori.clone();
        let (mut rotation, mut skew, mut tf) = (0u32, 0.0, IDENTITY);
        if oc.enabled {
            let k = if self.cfg.vertical_text { 0 } else { self.sideways(&img, &boxes)? };
            if k != 0 {
                tf = geom::matmul(&geom::rot90_matrix(k, img.width, img.height), &tf);
                img = img.rot90(k);
                boxes = self.detect(&img)?;
                rotation = if k == -1 { 90 } else { 270 };
            }
            skew = page_skew(&boxes);
            if skew.abs() >= oc.deskew_above {
                let (turned, m) = deskew(&img, skew);
                img = turned;
                tf = geom::matmul(&m, &tf);
                boxes = self.detect(&img)?;
            }
        }
        let mut page = self.page(&img, &boxes)?;
        if oc.enabled && rotation == 0 && self.upside_down(&img, &page)? {
            tf = geom::matmul(&geom::rot90_matrix(2, img.width, img.height), &tf);
            img = img.flip_both();
            boxes = self.detect(&img)?;
            rotation = 180;
            page = self.page(&img, &boxes)?;
        }
        let mut frag = fragments(&page.boxes, &page.rec);
        if self.cfg.marks.enabled {
            let more = self.attach_marks(&img, &mut page, &frag)?;
            frag.extend(more);
        }
        let nine = if self.judge9.is_some() { self.nine_pass(&img, &page, &frag)? } else { BTreeMap::new() };
        let back = geom::invert(&tf);
        let boxes = &page.boxes;
        let hmed = line_height(boxes);
        let (mut lines, mut dropped, mut row_texts, mut row_geom) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (ri, r) in page.rows.iter().enumerate() {
            let mut parts = Vec::new();
            for &i in r {
                let (raw, conf) = &page.rec[i];
                let mut text = self.clean(raw);
                if frag.contains(&i) {
                    continue;
                }
                let quad = geom::apply(&back, &boxes[i]);
                if let Some(reason) = self.drop_reason(&text, *conf, Some(geom::height(&boxes[i]) / hmed)) {
                    dropped.push(Dropped { text, confidence: *conf, row: ri, quad, reason });
                    continue;
                }
                let mut chars = page.chars[i].as_ref();
                if let Some((raw9, chars9)) = nine.get(&i) {
                    let new = self.clean(raw9);
                    if only_nines(&text, &new) {
                        text = new;
                        chars = Some(chars9);
                    }
                }
                parts.push(text.clone());
                // a column of Chinese or Japanese runs top to bottom: its word box starts at the top right corner,
                // so a PDF's invisible text follows the column
                let b = &boxes[i];
                let column = self.cfg.vertical_text && chars.is_none() && vertical(b, 1.5) == 1;
                let word_box = if column { [b[1], b[2], b[3], b[0]] } else { *b };
                let words = words(chars, &word_box, &text, *conf)
                    .into_iter()
                    .map(|wd| Word { quad: geom::apply(&back, &wd.quad), ..wd })
                    .collect();
                lines.push(Line { text, confidence: *conf, row: ri, quad, words });
            }
            if !parts.is_empty() {
                row_texts.push(parts.join(" "));
                let ys: Vec<f64> =
                    r.iter().filter(|j| !frag.contains(j)).flat_map(|&j| boxes[j].iter().map(|p| p[1])).collect();
                row_geom.push((!ys.is_empty()).then(|| {
                    (
                        ys.iter().copied().fold(f64::INFINITY, f64::min),
                        ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                    )
                }));
            }
        }
        let straightened = if skew.abs() >= oc.deskew_above { skew } else { 0.0 };
        Ok(Read {
            text: self.join(&row_texts, &row_geom, hmed),
            lines,
            dropped,
            text_angle: ((page.angle + straightened) * 100.0).round() / 100.0,
            rotation,
        })
    }

    /// canonical + script fixes (+ decimal commas when the model asks for them).
    pub(super) fn clean(&self, raw: &str) -> String {
        if !self.cfg.thai_text {
            return raw.trim().to_string();
        }
        let t = thai::fix_scripts(&thai::canonical(raw));
        if self.cfg.join.decimal_comma { thai::decimal_comma(&t) } else { t }
    }

    /// Recognition, then reading order. A line cut at wide blank stretches keeps its pieces only when every piece
    /// passes the confidence floor and together they read at least 90 % of the whole line's characters.
    pub(super) fn page(&self, img: &Image, boxes: &[Quad]) -> Result<Page> {
        let groups: Vec<(Vec<Quad>, bool)> = boxes.iter().map(|b| split_one(img, b, self.cfg.det.split_gap)).collect();
        let mut todo: Vec<Quad> = groups.iter().flat_map(|g| g.0.iter().copied()).collect();
        let n_pieces = todo.len();
        todo.extend(boxes.iter().zip(&groups).filter(|(_, g)| g.1).map(|(b, _)| *b));
        let res = self.read_boxes(img, &todo)?;
        let (mut fin, mut out) = (Vec::new(), Vec::new());
        let (mut k, mut e) = (0, n_pieces);
        let bare = |s: &str| s.chars().filter(|&c| c != ' ').count();
        for (b, (g, changed)) in boxes.iter().zip(&groups) {
            let r = &res[k..k + g.len()];
            k += g.len();
            if *changed {
                let alt = &res[e];
                e += 1;
                let lowest = r.iter().map(|x| x.conf).fold(f64::INFINITY, f64::min);
                let got: usize = r.iter().map(|x| bare(&x.text)).sum();
                if lowest < self.cfg.rec.drop_below || (got as f64) < 0.9 * bare(&alt.text) as f64 {
                    fin.push(*b);
                    out.push(alt.clone());
                    continue;
                }
            }
            fin.extend(g.iter().copied());
            out.extend(r.iter().cloned());
        }
        let angle = page_skew(&fin);
        let texts: Vec<String> = out.iter().map(|x| x.text.clone()).collect();
        let rows = if self.cfg.vertical_text && columns_page(&fin) {
            column_order(&fin)
        } else {
            reading_order(&fin, angle, Some(&texts), &self.cfg.cols)
        };
        Ok(Page {
            rows,
            angle,
            rec: out.iter().map(|x| (x.text.clone(), x.conf)).collect(),
            chars: out.into_iter().map(|x| x.chars).collect(),
            boxes: fin,
        })
    }

    /// Recognises every box; a box taller than wide is read as cut and turned both ways, the most confident kept.
    /// Lines with Latin letters inside Thai words are read again with rec2 when the model has one.
    pub(super) fn read_boxes(&self, img: &Image, boxes: &[Quad]) -> Result<Vec<LineRead>> {
        let raw: Vec<Image> = boxes.iter().map(|b| crop_line(img, b, 0)).collect();
        let tall: Vec<usize> = (0..raw.len()).filter(|&n| raw[n].height as f64 >= 1.5 * raw[n].width as f64).collect();
        let mut all = raw.clone();
        for k in [1, -1] {
            all.extend(tall.iter().map(|&n| raw[n].rot90(k)));
        }
        let res = self.recognize(&all, false)?;
        let mut out: Vec<LineRead> = res[..raw.len()].to_vec();
        for (j, &n) in tall.iter().enumerate() {
            for alt in [&res[raw.len() + j], &res[raw.len() + tall.len() + j]] {
                if alt.conf > out[n].conf {
                    out[n] = LineRead { text: alt.text.clone(), conf: alt.conf, chars: None };
                }
            }
        }
        if self.rec2.is_some() {
            let sus: Vec<usize> = (0..out.len())
                .filter(|&n| out[n].chars.is_some() && thai::mixed(&out[n].text) >= self.cfg.rec2_min_mixed)
                .collect();
            if !sus.is_empty() {
                let crops: Vec<Image> = sus.iter().map(|&n| raw[n].clone()).collect();
                for (&n, alt) in sus.iter().zip(self.recognize(&crops, true)?) {
                    if thai::mixed(&alt.text) < thai::mixed(&out[n].text) {
                        out[n] = alt;
                    }
                }
            }
        }
        Ok(out)
    }

    /// rot90 k that turns a sideways page upright, or 0: most lines run vertically, and the longest of them read
    /// with more confidence one way than the other.
    fn sideways(&self, img: &Image, boxes: &[Quad]) -> Result<i32> {
        let votes: Vec<i32> = boxes.iter().map(|b| vertical(b, 2.0)).collect();
        let mut vert: Vec<&Quad> = boxes.iter().zip(&votes).filter(|(_, v)| **v == 1).map(|(b, _)| b).collect();
        if vert.len() < 3 || vert.len() <= votes.iter().filter(|&&v| v == -1).count() {
            return Ok(0);
        }
        vert.sort_by(|a, b| geom::height(b).total_cmp(&geom::height(a)));
        let raw: Vec<Image> = vert.iter().take(self.cfg.ori.sample).map(|b| crop_line(img, b, 0)).collect();
        let mut turned: Vec<Image> = raw.iter().map(|c| c.rot90(1)).collect();
        turned.extend(raw.iter().map(|c| c.rot90(-1)));
        let res = self.recognize(&turned, false)?;
        let ccw: f64 = res[..raw.len()].iter().map(|r| r.conf).sum();
        let cw: f64 = res[raw.len()..].iter().map(|r| r.conf).sum();
        Ok(if ccw > cw { 1 } else { -1 })
    }

    /// Only for a page that reads badly: do its longest lines read better turned 180 degrees?
    fn upside_down(&self, img: &Image, page: &Page) -> Result<bool> {
        let oc = &self.cfg.ori;
        let confs: Vec<f64> = page.rec.iter().filter(|(t, _)| t.chars().count() >= 2).map(|(_, c)| *c).collect();
        if confs.len() < 3 || median(&confs) >= oc.flip_below {
            return Ok(false);
        }
        let mut idx: Vec<usize> = (0..page.rec.len()).filter(|&i| vertical(&page.boxes[i], 2.0) == -1).collect();
        idx.sort_by(|&a, &b| geom::width(&page.boxes[b]).total_cmp(&geom::width(&page.boxes[a])));
        idx.truncate(oc.sample);
        if idx.len() < 3 {
            return Ok(false);
        }
        let up = idx.iter().map(|&i| page.rec[i].1).sum::<f64>() / idx.len() as f64;
        let crops: Vec<Image> = idx.iter().map(|&i| crop_line(img, &page.boxes[i], 0).flip_both()).collect();
        let flipped = self.recognize(&crops, false)?;
        let down = flipped.iter().map(|r| r.conf).sum::<f64>() / flipped.len() as f64;
        Ok(down > up + oc.flip_margin)
    }

    /// Lines holding a ๕ that the judge takes for ๙: index -> (raw text, chars) with those characters changed.
    fn nine_pass(
        &self,
        img: &Image,
        page: &Page,
        frag: &BTreeSet<usize>,
    ) -> Result<BTreeMap<usize, (String, Vec<CharRead>)>> {
        let (mut at, mut wins) = (Vec::new(), Vec::new());
        for (i, (t, _)) in page.rec.iter().enumerate() {
            let Some(ch) = page.chars[i].as_ref() else { continue };
            if frag.contains(&i)
                || !t.contains('๕')
                || ch.is_empty()
                || ch.iter().map(|c| c.ch.as_str()).collect::<String>() != *t
            {
                continue;
            }
            let line = crop_line(img, &page.boxes[i], 0);
            if line.height as f64 >= 1.5 * line.width as f64 {
                continue;
            }
            for (k, c) in ch.iter().enumerate() {
                if c.ch == "๕" {
                    at.push((i, k));
                    wins.push(nine_window(&line, c.x0, c.x1));
                }
            }
        }
        let mut out: BTreeMap<usize, (String, Vec<CharRead>)> = BTreeMap::new();
        if at.is_empty() {
            return Ok(out);
        }
        let probs = self.judge_nines(&wins)?;
        for (&(i, k), &p) in at.iter().zip(&probs) {
            if p as f64 >= self.cfg.judge9_threshold {
                let mut ch =
                    out.get(&i).map(|o| o.1.clone()).unwrap_or_else(|| page.chars[i].clone().unwrap_or_default());
                ch[k].ch = "๙".to_string();
                out.insert(i, (ch.iter().map(|c| c.ch.as_str()).collect(), ch));
            }
        }
        Ok(out)
    }

    /// Why the line filter drops a (clean) reading, or None. `hratio`: the box's height over the page's line height.
    pub(super) fn drop_reason(&self, text: &str, conf: f64, hratio: Option<f64>) -> Option<&'static str> {
        let rc = &self.cfg.rec;
        if text.is_empty() {
            return Some("empty");
        }
        if conf < rc.drop_below {
            return Some("low_confidence");
        }
        let bare: Vec<char> = text.chars().filter(|&c| c != ' ').collect();
        let mut short = rc.min_chars;
        let in_class = |c: char| thai::is_digit(c) || (rc.min_chars_latin && thai::is_latin(c));
        if let Some(digits) = rc.min_chars_digits
            && !bare.is_empty()
            && bare.iter().all(|&c| in_class(c))
            && (rc.min_chars_digits_height <= 0.0 || hratio.is_some_and(|h| h >= rc.min_chars_digits_height))
        {
            short = digits;
        }
        if bare.len() < short {
            return Some("too_short");
        }
        if conf < rc.junk_below && thai::invalid_share(text) > rc.junk_invalid {
            return Some("invalid_thai");
        }
        None
    }

    fn join(&self, rows: &[String], geom: &[Option<(f64, f64)>], hline: f64) -> String {
        let jc = &self.cfg.join;
        if jc.paragraphs && geom.len() == rows.len() && !jc.thai_no_space {
            let (mut out, mut prev): (Vec<String>, Option<(f64, f64)>) = (Vec::new(), None);
            for (r, g) in rows.iter().zip(geom) {
                if let (false, Some(p), Some(g)) = (out.is_empty(), prev, g)
                    && (g.0 - p.1 > jc.paragraph_gap * hline || g.1 < p.0)
                {
                    out.push(String::new());
                }
                out.push(r.clone());
                prev = g.or(prev);
            }
            return out.join("\n");
        }
        if !jc.thai_no_space {
            return rows.join("\n");
        }
        let mut out = rows.first().cloned().unwrap_or_default();
        for r in rows.iter().skip(1) {
            let glue = out.chars().last().is_some_and(thai::is_thai) && r.chars().next().is_some_and(thai::is_thai);
            out.push_str(if glue { "" } else { "\n" });
            out.push_str(r);
        }
        out
    }
}

fn only_nines(old: &str, new: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x == y || (*x == '๕' && *y == '๙'))
}

/// Boxes that are pieces of a neighbouring line (a stacked mark or a tail detected on its own): at most 3
/// characters, under 35 % of the line height, touching a full-height line above or below.
fn fragments(boxes: &[Quad], rec: &[(String, f64)]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    if boxes.len() < 3 {
        return out;
    }
    let hs: Vec<f64> = boxes.iter().map(geom::height).collect();
    let hmed = line_height(boxes);
    for (i, b) in boxes.iter().enumerate() {
        if hs[i] >= 0.35 * hmed || rec.get(i).is_some_and(|r| r.0.chars().filter(|&c| c != ' ').count() > 3) {
            continue;
        }
        let ((x0, x1), (y0, y1)) = (geom::x_range(b), geom::y_range(b));
        for (j, c) in boxes.iter().enumerate() {
            if j == i || hs[j] < 0.6 * hmed {
                continue;
            }
            let ((cx0, cx1), (cy0, cy1)) = (geom::x_range(c), geom::y_range(c));
            if cx0 <= x1 && x0 <= cx1 && (y0 - cy1).abs().min((cy0 - y1).abs()) <= 0.5 * hmed {
                out.insert(i);
                break;
            }
        }
    }
    out
}

/// Boxes as the reference stores them after growing (float32).
pub(super) fn grown(b: Quad) -> Quad {
    f32q(b)
}
