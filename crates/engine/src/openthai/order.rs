// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Reading order of a page's line boxes: rows top to bottom, each left to right, block by block (prose columns are
//! read one after the other; tables, lists and number columns stay in row order). See `reading_order` in
//! OpenThai's line_engine.py for the measurements behind every threshold.
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

use super::config::Cols;
use crate::geom::{self, Quad, mean, median};
use crate::thai;

/// x0, x1, y0, y1 of a box.
type Ext = (f64, f64, f64, f64);

/// Typical text-line height: the median over line-shaped boxes (at least twice as wide as tall), or over all boxes
/// when fewer than 3 are line-shaped.
pub fn line_height(boxes: &[Quad]) -> f64 {
    if boxes.is_empty() {
        return 1.0;
    }
    let hs: Vec<f64> = boxes.iter().map(|b| geom::height(b).max(1.0)).collect();
    let lines: Vec<f64> = boxes.iter().zip(&hs).filter(|(b, h)| geom::width(b) >= 2.0 * **h).map(|(_, h)| *h).collect();
    median(if lines.len() >= 3 { &lines } else { &hs })
}

/// Median text-line angle in degrees, from boxes at least 3x wider than tall.
pub fn page_skew(boxes: &[Quad]) -> f64 {
    let angles: Vec<f64> = boxes
        .iter()
        .filter_map(|b| {
            let (dx, dy) = (b[1][0] - b[0][0], b[1][1] - b[0][1]);
            (dx.hypot(dy) >= 3.0 * geom::height(b).max(1.0)).then(|| dy.atan2(dx).to_degrees())
        })
        .collect();
    if angles.is_empty() { 0.0 } else { median(&angles) }
}

/// A page set in columns (Chinese, Japanese): at least two boxes, and more tall boxes than wide ones.
pub fn columns_page(boxes: &[Quad]) -> bool {
    let tall = boxes.iter().filter(|b| geom::height(b) >= 1.5 * geom::width(b).max(1.0)).count();
    let wide = boxes.iter().filter(|b| geom::width(b) >= 1.5 * geom::height(b).max(1.0)).count();
    tall >= 2 && tall > wide
}

/// Reading order of a page set in columns, one box a row: headings above the columns first (top to bottom), then the
/// columns right to left (a column's pieces top to bottom), then what lies below them.
pub fn column_order(boxes: &[Quad]) -> Vec<Vec<usize>> {
    let ext: Vec<Ext> = boxes.iter().map(|b| ext_of(b)).collect();
    let tall: Vec<usize> = (0..boxes.len()).filter(|&i| ext[i].3 - ext[i].2 >= ext[i].1 - ext[i].0).collect();
    let top = tall.iter().map(|&i| ext[i].2).fold(f64::INFINITY, f64::min);
    let bottom = tall.iter().map(|&i| ext[i].3).fold(f64::NEG_INFINITY, f64::max);
    let (mut above, mut below): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    let mut cols: Vec<usize> = tall.clone();
    for i in (0..boxes.len()).filter(|i| !tall.contains(i)) {
        let mid = (ext[i].2 + ext[i].3) / 2.0;
        if mid < top {
            above.push(i);
        } else if mid > bottom {
            below.push(i);
        } else {
            cols.push(i);
        }
    }
    let by_y =
        |v: &mut Vec<usize>| v.sort_by(|&a, &b| ext[a].2.total_cmp(&ext[b].2).then(ext[a].0.total_cmp(&ext[b].0)));
    by_y(&mut above);
    by_y(&mut below);
    // right to left by centre; two boxes sharing most of their width are one column, read top to bottom
    cols.sort_by(|&a, &b| {
        let (ea, eb) = (ext[a], ext[b]);
        let shared = ea.1.min(eb.1) - ea.0.max(eb.0);
        if shared > 0.5 * (ea.1 - ea.0).min(eb.1 - eb.0) {
            ea.2.total_cmp(&eb.2)
        } else {
            (eb.0 + eb.1).total_cmp(&(ea.0 + ea.1))
        }
    });
    above.into_iter().chain(cols).chain(below).map(|i| vec![i]).collect()
}

fn ext_of(points: &[[f64; 2]]) -> Ext {
    let mut e = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in points {
        e.0 = e.0.min(p[0]);
        e.1 = e.1.max(p[0]);
        e.2 = e.2.min(p[1]);
        e.3 = e.3.max(p[1]);
    }
    e
}

/// Rows of box indices in reading order (see the module docs).
pub fn reading_order(boxes: &[Quad], angle: f64, texts: Option<&[String]>, rules: &Cols) -> Vec<Vec<usize>> {
    if boxes.is_empty() {
        return Vec::new();
    }
    let a = (-angle).to_radians();
    let (c, s) = (a.cos() as f32, a.sin() as f32);
    let ext: Vec<Ext> = boxes
        .iter()
        .map(|b| {
            let pts: Vec<[f64; 2]> = b
                .iter()
                .map(|p| {
                    let (x, y) = (p[0] as f32, p[1] as f32);
                    [(x * c - y * s) as f64, (x * s + y * c) as f64]
                })
                .collect();
            ext_of(&pts)
        })
        .collect();
    let hmed = line_height(boxes);
    let idx: Vec<usize> = (0..boxes.len()).collect();
    let ctx = Ctx { hmed, texts, rules };
    let mut blocks = ctx.blocks(&idx, &ext, 0);
    if a != 0.0 {
        let flat: Vec<Ext> = boxes.iter().map(|b| ext_of(b)).collect();
        let alt = ctx.blocks(&idx, &flat, 0);
        if alt.len() > blocks.len() {
            blocks = alt;
        }
    }
    let cy: Vec<f64> = ext.iter().map(|e| (e.2 + e.3) / 2.0).collect();
    let rx: Vec<f64> = ext.iter().map(|e| (e.0 + e.1) / 2.0).collect();
    let hs: Vec<f64> = boxes.iter().map(|b| geom::height(b).max(1.0)).collect();
    let tol = 0.5 * hmed;
    let mut rows = Vec::new();
    for blk in blocks {
        let mut full: Vec<usize> = blk.iter().copied().filter(|&i| hs[i] >= 0.6 * hmed).collect();
        if full.is_empty() {
            full = blk.clone();
        }
        let small: Vec<usize> = blk.iter().copied().filter(|i| !full.contains(i)).collect();
        full.sort_by(|&p, &q| cy[p].total_cmp(&cy[q]));
        let mut brows: Vec<Vec<usize>> = Vec::new();
        for i in full {
            let joins = brows
                .last()
                .is_some_and(|r| (cy[i] - mean(&r.iter().map(|&j| cy[j]).collect::<Vec<_>>())).abs() <= tol);
            match brows.last_mut() {
                Some(r) if joins => r.push(i),
                _ => brows.push(vec![i]),
            }
        }
        let mut centre: Vec<f64> = brows.iter().map(|r| mean(&r.iter().map(|&j| cy[j]).collect::<Vec<_>>())).collect();
        for i in small {
            let near = centre.iter().enumerate().map(|(k, c)| (k, (cy[i] - c).abs())).fold(
                None,
                |best: Option<(usize, f64)>, (k, d)| match best {
                    Some((_, bd)) if bd <= d => best,
                    _ => Some((k, d)),
                },
            );
            match near {
                Some((k, d)) if d <= tol + 0.5 * hs[i] => brows[k].push(i),
                _ => {
                    brows.push(vec![i]);
                    centre.push(cy[i]);
                }
            }
        }
        let mut order: Vec<usize> = (0..brows.len()).collect();
        order.sort_by(|&p, &q| centre[p].total_cmp(&centre[q]));
        for r in order {
            let mut row = brows[r].clone();
            row.sort_by(|&p, &q| rx[p].total_cmp(&rx[q]));
            rows.push(row);
        }
    }
    rows
}

/// Empty bands between intervals, at least `min_gap` wide.
fn gaps(mut iv: Vec<(f64, f64)>, min_gap: f64) -> Vec<(f64, f64)> {
    iv.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut out = Vec::new();
    let Some(&(_, first)) = iv.first() else { return out };
    let mut reach = first;
    for &(lo, hi) in &iv[1..] {
        if lo - reach >= min_gap {
            out.push((reach, lo));
        }
        reach = reach.max(hi);
    }
    out
}

/// The first of the widest (Python's max keeps the first).
fn widest(g: &[(f64, f64)]) -> Option<(f64, f64)> {
    g.iter().copied().fold(None, |best, x| match best {
        Some(b) if (b.1 - b.0) >= (x.1 - x.0) => Some(b),
        _ => Some(x),
    })
}

struct Ctx<'a> {
    hmed: f64,
    texts: Option<&'a [String]>,
    rules: &'a Cols,
}

impl Ctx<'_> {
    /// Recursive XY-cut: a vertical cut only between two prose columns, else the widest horizontal gap.
    fn blocks(&self, idx: &[usize], ext: &[Ext], depth: usize) -> Vec<Vec<usize>> {
        if idx.len() < 6 || depth > 12 {
            return vec![idx.to_vec()];
        }
        let hmed = self.hmed;
        let mut best: Option<(f64, Vec<usize>, Vec<usize>)> = None;
        for (g0, g1) in gaps(idx.iter().map(|&i| (ext[i].0, ext[i].1)).collect(), 0.8 * hmed) {
            let left: Vec<usize> = idx.iter().copied().filter(|&i| ext[i].1 <= g0).collect();
            let right: Vec<usize> = idx.iter().copied().filter(|&i| ext[i].0 >= g1).collect();
            let (lcol, rcol) = (self.next_to(&left, ext, true), self.next_to(&right, ext, false));
            if self.columns(&lcol, &rcol, ext) && best.as_ref().is_none_or(|b| g1 - g0 > b.0) {
                best = Some((g1 - g0, left, right));
            }
        }
        if let Some((_, left, right)) = best {
            let mut out = self.blocks(&left, ext, depth + 1);
            out.extend(self.blocks(&right, ext, depth + 1));
            return out;
        }
        let hg = gaps(idx.iter().map(|&i| (ext[i].2, ext[i].3)).collect(), 0.8 * hmed);
        let Some((g0, g1)) = widest(&hg) else {
            return self.banded_columns(idx, ext, depth).unwrap_or_else(|| vec![idx.to_vec()]);
        };
        let top: Vec<usize> = idx.iter().copied().filter(|&i| ext[i].3 <= g0).collect();
        let bottom: Vec<usize> = idx.iter().copied().filter(|&i| ext[i].2 >= g1).collect();
        let mut out = self.blocks(&top, ext, depth + 1);
        out.extend(self.blocks(&bottom, ext, depth + 1));
        out
    }

    /// Two sides of a gutter that are prose columns, not a list read across or a list's columns.
    fn columns(&self, lcol: &[usize], rcol: &[usize], ext: &[Ext]) -> bool {
        self.prose(lcol, ext)
            && self.prose(rcol, ext)
            && !self.numbered_across(lcol, rcol, ext)
            && !self.list_pair(lcol, rcol, ext)
    }

    /// Prose columns that a few full-width lines (a title, a footer, a caption) cross.
    fn banded_columns(&self, idx: &[usize], ext: &[Ext], depth: usize) -> Option<Vec<Vec<usize>>> {
        let hmed = self.hmed;
        let x0 = idx.iter().map(|&i| ext[i].0).fold(f64::INFINITY, f64::min);
        let x1 = idx.iter().map(|&i| ext[i].1).fold(f64::NEG_INFINITY, f64::max);
        let wide: Vec<usize> = idx.iter().copied().filter(|&i| ext[i].1 - ext[i].0 >= 0.55 * (x1 - x0)).collect();
        if wide.len() as f64 > 0.15 * idx.len() as f64 {
            return None;
        }
        let rest: Vec<usize> = idx.iter().copied().filter(|i| !wide.contains(i)).collect();
        if rest.len() < 24 {
            return None;
        }
        let lo = (x0 + 0.15 * (x1 - x0)) as i64;
        let n = (0.7 * (x1 - x0)) as i64 + 1;
        let mut cover = vec![0i32; n.max(0) as usize];
        for &i in &rest {
            let a = (ext[i].0 as i64 - lo).max(0);
            let b = (ext[i].1.ceil() as i64 - lo).min(n);
            for c in a.max(0)..b.max(a) {
                cover[c as usize] += 1;
            }
        }
        let limit = 1.max((0.03 * rest.len() as f64) as i32);
        let mut runs: Vec<(f64, f64)> = Vec::new();
        let mut start: Option<i64> = None;
        for x in 0..=n {
            let free = x < n && cover[x as usize] <= limit;
            if free && start.is_none() {
                start = Some(x);
            } else if !free && let Some(s) = start {
                if (x - s) as f64 >= 0.4 * hmed {
                    runs.push(((lo + s) as f64, (lo + x) as f64));
                }
                start = None;
            }
        }
        let mut best: Option<(f64, f64, f64)> = None;
        for (k, &(g0, g1)) in runs.iter().enumerate() {
            let left: Vec<usize> = rest.iter().copied().filter(|&i| ext[i].1 <= g0).collect();
            let right: Vec<usize> = rest.iter().copied().filter(|&i| ext[i].0 >= g1).collect();
            let lcol: Vec<usize> = left.into_iter().filter(|&i| k == 0 || ext[i].0 >= runs[k - 1].1).collect();
            let rcol: Vec<usize> =
                right.into_iter().filter(|&i| k == runs.len() - 1 || ext[i].1 <= runs[k + 1].0).collect();
            if self.columns(&lcol, &rcol, ext) && best.is_none_or(|b| g1 - g0 > b.0) {
                best = Some((g1 - g0, g0, g1));
            }
        }
        let (_, g0, g1) = best?;
        let mid: Vec<usize> = rest.iter().copied().filter(|&i| ext[i].0 < g0 && ext[i].1 > g1).collect();
        let cy = |i: usize| (ext[i].2 + ext[i].3) / 2.0;
        let cx = |i: usize| (ext[i].0 + ext[i].1) / 2.0;
        let mut seps: Vec<usize> = wide.iter().chain(&mid).copied().collect();
        seps.sort_by(|&p, &q| cy(p).total_cmp(&cy(q)));
        let mut out = Vec::new();
        for b in 0..=seps.len() {
            let blo = if b > 0 { cy(seps[b - 1]) } else { f64::NEG_INFINITY };
            let bhi = if b < seps.len() { cy(seps[b]) } else { f64::INFINITY };
            let band: Vec<usize> =
                rest.iter().copied().filter(|&i| !mid.contains(&i) && blo < cy(i) && cy(i) <= bhi).collect();
            let half = (g0 + g1) / 2.0;
            let sides = [
                band.iter().copied().filter(|&i| cx(i) < half).collect::<Vec<_>>(),
                band.iter().copied().filter(|&i| cx(i) >= half).collect::<Vec<_>>(),
            ];
            for side in sides {
                if !side.is_empty() {
                    out.extend(self.blocks(&side, ext, depth + 1));
                }
            }
            if b < seps.len() {
                out.push(vec![seps[b]]);
            }
        }
        Some(out)
    }

    /// The column of `side` that touches the gutter (a side can hold several).
    fn next_to(&self, side: &[usize], ext: &[Ext], gutter_on_right: bool) -> Vec<usize> {
        if side.is_empty() {
            return Vec::new();
        }
        let g = gaps(side.iter().map(|&i| (ext[i].0, ext[i].1)).collect(), 0.8 * self.hmed);
        match (g.first(), g.last()) {
            (Some(first), Some(last)) => {
                if gutter_on_right {
                    side.iter().copied().filter(|&i| ext[i].0 >= last.1).collect()
                } else {
                    side.iter().copied().filter(|&i| ext[i].1 <= first.0).collect()
                }
            }
            _ => side.to_vec(),
        }
    }

    /// Most facing lines numbered n (left) and n+1 (right): a list that reads across.
    fn numbered_across(&self, lcol: &[usize], rcol: &[usize], ext: &[Ext]) -> bool {
        let Some(texts) = self.texts else { return false };
        let mut pairs = 0;
        for &i in lcol {
            let Some(a) = thai::enumeration(&texts[i]) else { continue };
            let cy = (ext[i].2 + ext[i].3) / 2.0;
            if rcol.iter().any(|&j| {
                thai::enumeration(&texts[j]) == Some(a + 1)
                    && ((ext[j].2 + ext[j].3) / 2.0 - cy).abs() <= 0.5 * self.hmed
            }) {
                pairs += 1;
            }
        }
        pairs as f64 >= 0.5 * lcol.len().min(rcol.len()) as f64
    }

    /// Two sides of a gap that are the columns of a list, read row by row (a name and a position, a label and its
    /// value).
    fn list_pair(&self, lcol: &[usize], rcol: &[usize], ext: &[Ext]) -> bool {
        let r = self.rules;
        if (r.list_rep == 0.0 && r.list_facing == 0.0 && r.list_enum == 0.0) || lcol.is_empty() || rcol.is_empty() {
            return false;
        }
        if r.list_rep != 0.0
            && let Some(texts) = self.texts
        {
            let rep = |col: &[usize]| thai::start_rep(&col.iter().map(|&i| texts[i].as_str()).collect::<Vec<_>>());
            if (rep(lcol) + rep(rcol)) / 2.0 >= r.list_rep {
                return true;
            }
        }
        let (small, other) = if lcol.len() <= rcol.len() { (lcol, rcol) } else { (rcol, lcol) };
        let cy: Vec<f64> = other.iter().map(|&j| (ext[j].2 + ext[j].3) / 2.0).collect();
        let facing = small
            .iter()
            .filter(|&&i| cy.iter().any(|c| ((ext[i].2 + ext[i].3) / 2.0 - c).abs() <= 0.5 * self.hmed))
            .count();
        let face = facing as f64 / small.len() as f64;
        let med_w = |col: &[usize]| median(&col.iter().map(|&i| ext[i].1 - ext[i].0).collect::<Vec<_>>());
        let wide = med_w(lcol).max(med_w(rcol)) / self.hmed;
        if r.list_facing != 0.0 && face >= r.list_facing && wide < r.list_max_w {
            return true;
        }
        if r.list_enum != 0.0
            && let Some(texts) = self.texts
            && face >= 0.6
        {
            let numbered = lcol.iter().filter(|&&i| thai::enumeration(&texts[i]).is_some()).count();
            return numbered as f64 / lcol.len() as f64 >= r.list_enum;
        }
        false
    }

    /// A column of prose: 12+ lines, long for their height, mostly filling the column, few digits, no repeats.
    fn prose(&self, col: &[usize], ext: &[Ext]) -> bool {
        if col.len() < 12 {
            return false;
        }
        let widths: Vec<f64> = col.iter().map(|&i| ext[i].1 - ext[i].0).collect();
        let span = col.iter().map(|&i| ext[i].1).fold(f64::NEG_INFINITY, f64::max)
            - col.iter().map(|&i| ext[i].0).fold(f64::INFINITY, f64::min);
        let filling = widths.iter().filter(|&&w| w >= 0.75 * span).count() as f64 / widths.len() as f64;
        if median(&widths) < 7.0 * self.hmed || filling < 0.35 {
            return false;
        }
        if let Some(texts) = self.texts {
            let chars: Vec<char> = col.iter().flat_map(|&i| texts[i].chars()).filter(|c| !c.is_whitespace()).collect();
            if !chars.is_empty()
                && chars.iter().filter(|&&c| thai::is_digit(c)).count() as f64 > 0.3 * chars.len() as f64
            {
                return false;
            }
            let mut distinct: Vec<&str> = col.iter().map(|&i| texts[i].trim()).collect();
            distinct.sort_unstable();
            distinct.dedup();
            if (distinct.len() as f64) < 0.8 * col.len() as f64 {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(x0: f64, y0: f64, x1: f64, y1: f64) -> Quad {
        [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
    }

    #[test]
    fn rows_top_to_bottom_left_to_right() {
        let boxes =
            vec![quad(300.0, 100.0, 500.0, 130.0), quad(10.0, 102.0, 200.0, 131.0), quad(10.0, 10.0, 500.0, 40.0)];
        let rows = reading_order(&boxes, 0.0, None, &super::super::config::Config::default().cols);
        assert_eq!(rows, vec![vec![2], vec![1, 0]]);
    }

    #[test]
    fn two_prose_columns_read_one_after_the_other() {
        let mut boxes = Vec::new();
        for r in 0..14 {
            let y = 100.0 + r as f64 * 40.0;
            boxes.push(quad(10.0, y, 600.0, y + 28.0));
            boxes.push(quad(700.0, y, 1290.0, y + 28.0));
        }
        let starts = ["กา", "ขอ", "คน", "งู", "จา", "ฉัน", "ชา", "ซอ", "ดี", "ตา", "ทะ", "นา", "บา", "ปู"];
        let texts: Vec<String> = (0..28).map(|i| format!("{}บรรทัดที่ไม่ซ้ำกัน {i} ข้อความ", starts[i / 2])).collect();
        let rows = reading_order(&boxes, 0.0, Some(&texts), &super::super::config::Config::default().cols);
        assert_eq!(rows.len(), 28);
        assert_eq!(rows[0], vec![0]);
        assert_eq!(rows[13], vec![26]);
        assert_eq!(rows[14], vec![1]);
    }
}
