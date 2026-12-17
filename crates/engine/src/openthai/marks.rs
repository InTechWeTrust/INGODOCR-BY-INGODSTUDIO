// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Floating Thai marks (old letterpress books, some display fonts): tone marks and upper vowels the detector boxed
//! apart from their line are put back into it and the line read again (LineOCR._attach_marks).
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

use super::OpenThai;
use super::order::line_height;
use super::page::{Page, grown};
use crate::geom::{self, Pt, Quad, median};
use crate::thai;
use anyhow::Result;
use ingod_imaging::Image;
use std::collections::{BTreeMap, BTreeSet};

/// A kept full-height line's frame: origin, unit vectors along and across it, width, height.
struct Frame {
    o: Pt,
    u: Pt,
    v: Pt,
    w: f64,
    h: f64,
}

impl Frame {
    fn proj(&self, q: &Quad) -> (f64, f64, f64, f64) {
        let (mut s0, mut s1, mut t0, mut t1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for p in q {
            let d = geom::sub(*p, self.o);
            let (s, t) = (d[0] * self.u[0] + d[1] * self.u[1], d[0] * self.v[0] + d[1] * self.v[1]);
            s0 = s0.min(s);
            s1 = s1.max(s);
            t0 = t0.min(t);
            t1 = t1.max(t);
        }
        (s0, s1, t0, t1)
    }
}

impl OpenThai {
    /// Returns the absorbed mark boxes of lines read again (skipped like fragments); updates those lines in `page`.
    pub(super) fn attach_marks(&self, img: &Image, page: &mut Page, frag: &BTreeSet<usize>) -> Result<BTreeSet<usize>> {
        let mc = self.cfg.marks.clone();
        let n = page.boxes.len();
        let hmed = line_height(&page.boxes);
        let junk: Vec<bool> = (0..n)
            .map(|i| {
                frag.contains(&i)
                    || self
                        .drop_reason(
                            &self.clean_no_comma(&page.rec[i].0),
                            page.rec[i].1,
                            Some(geom::height(&page.boxes[i]) / hmed),
                        )
                        .is_some()
            })
            .collect();
        if !junk.iter().any(|&j| j) || junk.iter().all(|&j| j) {
            return Ok(BTreeSet::new());
        }
        let kept: Vec<Quad> = (0..n).filter(|&i| !junk[i]).map(|i| page.boxes[i]).collect();
        let hmed = line_height(&kept);
        let mut frame: BTreeMap<usize, Frame> = BTreeMap::new();
        for a in (0..n).filter(|&a| !junk[a]) {
            let b = page.boxes[a];
            let (wa, ha) = (geom::dist(b[1], b[0]), geom::dist(b[3], b[0]));
            if wa >= 1.0 && ha >= 0.5 * hmed {
                frame.insert(
                    a,
                    Frame {
                        o: b[0],
                        u: geom::scale(geom::sub(b[1], b[0]), 1.0 / wa),
                        v: geom::scale(geom::sub(b[3], b[0]), 1.0 / ha),
                        w: wa,
                        h: ha,
                    },
                );
            }
        }
        if frame.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut reach: BTreeMap<usize, [f64; 2]> = frame.keys().map(|&a| (a, [0.0, 0.0])).collect();
        let mut owner: BTreeMap<usize, usize> = BTreeMap::new();
        for j in (0..n).filter(|&j| junk[j]) {
            let mut best: Option<((f64, usize), usize, usize, f64)> = None;
            for (&a, f) in &frame {
                let (s0, s1, t0, t1) = f.proj(&page.boxes[j]);
                if t1 - t0 > mc.max_height * f.h || s1.min(f.w) - s0.max(0.0) < 0.5 * (s1 - s0) {
                    continue;
                }
                let (gap, side, ext) = if t1 <= 0.5 * f.h {
                    ((-t1).max(0.0), 0, -t0)
                } else if t0 >= 0.5 * f.h {
                    ((t0 - f.h).max(0.0), 1, t1 - f.h)
                } else {
                    continue;
                };
                if gap > mc.max_gap * f.h || ext > mc.max_ext * f.h {
                    continue;
                }
                if best.as_ref().is_none_or(|b| (gap, side) < b.0) {
                    best = Some(((gap, side), a, side, ext));
                }
            }
            if let Some((_, a, side, ext)) = best {
                owner.insert(j, a);
                let r = reach.get_mut(&a).expect("frame line");
                r[side] = r[side].max(ext);
            }
        }
        if owner.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut floating = false;
        for side in 0..2 {
            let lifted: Vec<usize> = frame.keys().copied().filter(|a| reach[a][side] > 0.0).collect();
            if (lifted.len() as f64) < mc.page_min.max(mc.page_share * frame.len() as f64) {
                continue;
            }
            floating = true;
            let typ = median(&lifted.iter().map(|a| reach[a][side] / frame[a].h).collect::<Vec<_>>());
            for (&a, fa) in &frame {
                if reach[&a][side] > 0.0 {
                    continue;
                }
                let mut room = typ * fa.h;
                for &b in frame.keys() {
                    if b == a {
                        continue;
                    }
                    let (s0, s1, t0, t1) = fa.proj(&page.boxes[b]);
                    if s1.min(fa.w) - s0.max(0.0) <= 0.0 {
                        continue;
                    }
                    if side == 0 && t1 <= 0.5 * fa.h {
                        room = room.min((-t1 * 0.9).max(0.0));
                    } else if side == 1 && t0 >= 0.5 * fa.h {
                        room = room.min(((t0 - fa.h) * 0.9).max(0.0));
                    }
                }
                reach.get_mut(&a).expect("frame line")[side] = room;
            }
        }
        let (wmax, hmax) = (img.width as f64 - 1.0, img.height as f64 - 1.0);
        let (mut lines, mut new_boxes) = (Vec::new(), Vec::new());
        for (&a, f) in &frame {
            let [up, down] = reach[&a];
            if up <= 0.0 && down <= 0.0 {
                continue;
            }
            let mut b = page.boxes[a];
            if up > 0.0 {
                let d = geom::scale(f.v, up + mc.margin * f.h);
                b[0] = geom::sub(b[0], d);
                b[1] = geom::sub(b[1], d);
            }
            if down > 0.0 {
                let d = geom::scale(f.v, down + mc.margin * f.h);
                b[2] = geom::add(b[2], d);
                b[3] = geom::add(b[3], d);
            }
            lines.push(a);
            new_boxes.push(grown(b.map(|p| [p[0].clamp(0.0, wmax), p[1].clamp(0.0, hmax)])));
        }
        let mut done = BTreeSet::new();
        let reads = if new_boxes.is_empty() { Vec::new() } else { self.read_boxes(img, &new_boxes)? };
        for ((a, b), r) in lines.into_iter().zip(new_boxes).zip(reads) {
            let new = self.clean_no_comma(&r.text);
            if self.drop_reason(&new, r.conf, None).is_some() {
                continue;
            }
            // A speck taken for a mark must not change the line: on a page whose typeface floats its marks, letters
            // may change but never a digit; anywhere else only marks may.
            let old = self.clean_no_comma(&page.rec[a].0);
            if mc.keep_base
                && (if floating {
                    thai::digits(&new) != thai::digits(&old)
                } else {
                    thai::base(&new) != thai::base(&old)
                })
            {
                continue;
            }
            page.boxes[a] = b;
            page.rec[a] = (r.text, r.conf);
            page.chars[a] = r.chars;
            done.insert(a);
        }
        Ok(owner.into_iter().filter(|(_, a)| done.contains(a)).map(|(j, _)| j).collect())
    }

    /// canonical + script fixes, without the decimal-comma step (as the reference's mark logic does).
    fn clean_no_comma(&self, raw: &str) -> String {
        thai::fix_scripts(&thai::canonical(raw))
    }
}
