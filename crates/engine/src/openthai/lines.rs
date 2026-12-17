// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The two networks' sides of OpenThai: DB detection (probability map -> line quads), cutting a line out of the
//! page, the "flatten" crop clean-up, CTC recognition with per-character positions, and the ๙ judge.
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

use super::{OpenThai, order::line_height};
use crate::geom::{self, Pt, Quad};
use anyhow::Result;
use ingod_imaging::{self as im, Image};

/// One recognised character: text, start and end as shares of the crop's width, probability.
#[derive(Clone, Debug, PartialEq)]
pub struct CharRead {
    pub ch: String,
    pub x0: f64,
    pub x1: f64,
    pub prob: f64,
}

/// One recognised line: text, mean probability, characters (None when it was read turned).
#[derive(Clone, Debug, PartialEq)]
pub struct LineRead {
    pub text: String,
    pub conf: f64,
    pub chars: Option<Vec<CharRead>>,
}

const DET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const DET_STD: [f32; 3] = [0.229, 0.224, 0.225];

/// Coordinates as the reference keeps them (numpy float32 boxes).
pub fn f32q(q: Quad) -> Quad {
    q.map(|p| [p[0] as f32 as f64, p[1] as f32 as f64])
}

/// Perspective-rectify one quad into a line picture; a vertical run (h >= 1.5 w) is turned by rot90(turn) when
/// `turn` is not 0.
pub fn crop_line(img: &Image, b: &Quad, turn: i32) -> Image {
    let w = (geom::dist(b[0], b[1]).max(geom::dist(b[2], b[3])) as i64).max(1) as usize;
    let h = (geom::dist(b[0], b[3]).max(geom::dist(b[1], b[2])) as i64).max(1) as usize;
    let src = f32q(*b);
    let dst = [[0.0, 0.0], [w as f64, 0.0], [w as f64, h as f64], [0.0, h as f64]];
    let m = im::perspective_transform(&src, &dst);
    let out = im::warp_perspective_cubic(img, &m, w, h);
    if turn != 0 && h as f64 / w as f64 >= 1.5 { out.rot90(turn) } else { out }
}

/// 1-D median filter with replicated ends (what cv2.medianBlur does to a picture whose rows are all alike).
fn median_1d(v: &[u8], win: usize) -> Vec<u8> {
    let r = win / 2;
    let n = v.len();
    let mut hist = [0u32; 256];
    let at = |i: i64| v[i.clamp(0, n as i64 - 1) as usize];
    for i in -(r as i64)..=(r as i64) {
        hist[at(i) as usize] += 1;
    }
    let mut out = Vec::with_capacity(n);
    let half = (win / 2) as u32;
    for x in 0..n as i64 {
        let mut acc = 0;
        let mut m = 0;
        for (value, &count) in hist.iter().enumerate() {
            acc += count;
            if acc > half {
                m = value as u8;
                break;
            }
        }
        out.push(m);
        hist[at(x - r as i64) as usize] -= 1;
        hist[at(x + r as i64 + 1) as usize] += 1;
    }
    out
}

/// Dark text on white from any grey line crop: each column's background is the median of the crop's top and
/// bottom margin rows, smoothed along the line; text is whatever differs from it, light or dark.
pub fn flatten(g: &Image) -> Image {
    let (h, w) = (g.height, g.width);
    let k = (h / 6).max(2);
    let mut col = Vec::with_capacity(2 * k);
    let mut bg = Vec::with_capacity(w);
    for x in 0..w {
        col.clear();
        // g[:k] then g[-k:] (rows may repeat when the crop is short)
        for y in 0..k.min(h) {
            col.push(g.at(x, y, 0) as f64);
        }
        for y in h.saturating_sub(k)..h {
            col.push(g.at(x, y, 0) as f64);
        }
        bg.push(geom::median(&col) as u8);
    }
    let win = 3.max((h | 1).min(255));
    let bg = median_1d(&bg, win);
    let mut d = vec![0f32; w * h];
    let mut hist = [0u64; 256];
    for y in 0..h {
        for x in 0..w {
            let v = (g.at(x, y, 0) as f32 - bg[x] as f32).abs();
            d[y * w + x] = v;
            hist[v as u8 as usize] += 1;
        }
    }
    let total: u64 = hist.iter().sum();
    let target = 0.98 * total as f64;
    let mut acc = 0u64;
    let mut idx = 256usize;
    for (i, &c) in hist.iter().enumerate() {
        acc += c;
        if acc as f64 >= target {
            idx = i;
            break;
        }
    }
    let hi = (idx as f64).max(24.0);
    let s = (255.0 / hi) as f32;
    let mut out = Image::new(w, h, 1);
    for (o, v) in out.data.iter_mut().zip(&d) {
        *o = (255.0f32 - (v * s).clamp(0.0, 255.0)) as u8;
    }
    out
}

/// One line box -> its pieces between blank stretches at least `ratio` x its height, and whether it changed.
pub fn split_one(img: &Image, b: &Quad, ratio: f64) -> (Vec<Quad>, bool) {
    if ratio == 0.0 {
        return (vec![*b], false);
    }
    let c = crop_line(img, b, 0);
    let (h, w) = (c.height, c.width);
    if w < 4 * h || h < 4 {
        return (vec![*b], false);
    }
    let f = flatten(&c.to_gray());
    let ink: Vec<bool> = (0..w).map(|x| (0..h).any(|y| f.at(x, y, 0) < 128)).collect();
    let limit = ratio * h as f64;
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let (mut start, mut blank) = (None, 0usize);
    for (x, &on) in ink.iter().enumerate() {
        if on {
            match start {
                None => start = Some(x),
                Some(s) if blank as f64 >= limit => {
                    segs.push((s, x - blank));
                    start = Some(x);
                }
                _ => {}
            }
            blank = 0;
        } else if start.is_some() {
            blank += 1;
        }
    }
    if let Some(s) = start {
        segs.push((s, w - blank));
    }
    if segs.is_empty() || (segs.len() == 1 && (segs[0].0 as f64) < limit && ((w - segs[0].1) as f64) < limit) {
        return (vec![*b], false);
    }
    let b32 = f32q(*b);
    let top = geom::sub(b32[1], b32[0]);
    let bot = geom::sub(b32[2], b32[3]);
    let pad = 0.15 * h as f64;
    let pieces = segs
        .iter()
        .map(|&(x0, x1)| {
            let t0 = ((x0 as f64 - pad) / w as f64).max(0.0);
            let t1 = ((x1 as f64 + pad) / w as f64).min(1.0);
            f32q([
                geom::add(b32[0], geom::scale(top, t0)),
                geom::add(b32[0], geom::scale(top, t1)),
                geom::add(b32[3], geom::scale(bot, t1)),
                geom::add(b32[3], geom::scale(bot, t0)),
            ])
        })
        .collect();
    (pieces, true)
}

/// Python's round(): half to even.
pub fn pyround(v: f64) -> f64 {
    v.round_ties_even()
}

impl OpenThai {
    /// Line quads of a page (BGR), in page pixels.
    pub fn detect(&self, img: &Image) -> Result<Vec<Quad>> {
        let c = &self.cfg.det;
        let mut boxes = self.detect_at(img, c.limit)?;
        if c.rescan_below > 0.0 && c.limit > 0.0 && !boxes.is_empty() {
            let pad = 8.max((0.05 * img.width.min(img.height) as f64) as usize) as f64;
            let s = (c.limit / (img.height as f64 + 2.0 * pad).max(img.width as f64 + 2.0 * pad)).min(4.0);
            let hdet = line_height(&boxes) * s;
            if s < 1.0 && hdet < c.rescan_below {
                let limit = c.rescan_max.min(c.limit * c.rescan_target / hdet.max(1.0));
                if limit > c.limit * 1.15 {
                    boxes = self.detect_at(img, limit)?;
                }
            }
        }
        Ok(boxes)
    }

    fn detect_at(&self, img: &Image, limit: f64) -> Result<Vec<Quad>> {
        let c = &self.cfg.det;
        let (h0, w0) = (img.height, img.width);
        let pad = 8.max((0.05 * h0.min(w0) as f64) as usize);
        let padded = img.to_bgr().pad_constant(pad, &[255, 255, 255]);
        let (h, w) = (padded.height, padded.width);
        let s = if limit > 0.0 { (limit / h.max(w) as f64).min(4.0) } else { 1.0 };
        let rh = 32.max(pyround(h as f64 * s / 32.0) as usize * 32);
        let rw = 32.max(pyround(w as f64 * s / 32.0) as usize * 32);
        let x = im::resize_linear(&padded, rw, rh);
        let plane = rw * rh;
        let mut input = vec![0f32; 3 * plane];
        for (i, p) in x.data.chunks_exact(3).enumerate() {
            for ch in 0..3 {
                input[ch * plane + i] = (p[ch] as f32 / 255.0 - DET_MEAN[ch]) / DET_STD[ch];
            }
        }
        let (shape, prob) = self.det.run(&[1, 3, rh, rw], input)?;
        let (ph, pw) = (shape[shape.len() - 2], shape[shape.len() - 1]);
        let thresh = c.thresh as f32;
        let bitmap: Vec<bool> = prob.iter().map(|&p| p > thresh).collect();
        let (sx, sy) = (w as f64 / pw as f64, h as f64 / ph as f64);
        let mut boxes = Vec::new();
        for region in geom::regions(&bitmap, pw, ph).into_iter().take(c.max_candidates) {
            let (bx, side) = geom::min_area_rect(&region);
            if side < c.min_size || geom::mean_in_quad(&prob, pw, ph, &bx) < c.box_thresh {
                continue;
            }
            let core = side;
            let (area, length) = geom::area_and_perimeter(&bx);
            if length == 0.0 {
                continue;
            }
            let big = geom::offset_round(&bx, area * c.unclip / length);
            if big.is_empty() {
                continue;
            }
            let (mut bx, side) = geom::min_area_rect(&big);
            if side < c.min_size + 2.0 {
                continue;
            }
            let mut grow = 0.0;
            if c.short_pad > 0.0 && geom::width(&bx) >= geom::height(&bx) {
                grow = (c.short_pad * (1.0 + c.unclip) * core - side).max(0.0) / 2.0;
            }
            let clip = |p: Pt| -> Pt {
                [
                    (p[0] * sx - pad as f64).clamp(0.0, w0 as f64 - 1.0),
                    (p[1] * sy - pad as f64).clamp(0.0, h0 as f64 - 1.0),
                ]
            };
            bx = f32q(bx.map(clip));
            if grow > 0.0 {
                let v = geom::sub(bx[3], bx[0]);
                let n = geom::dist(bx[3], bx[0]).max(1e-6);
                let v = geom::scale(v, grow * sy / n);
                bx = [geom::sub(bx[0], v), geom::sub(bx[1], v), geom::add(bx[2], v), geom::add(bx[3], v)]
                    .map(|p| [p[0].clamp(0.0, w0 as f64 - 1.0), p[1].clamp(0.0, h0 as f64 - 1.0)]);
                bx = f32q(bx);
            }
            if c.v_pad > 0.0 {
                let hh = geom::height(&bx).max(1.0) * c.v_pad / 2.0;
                for i in 0..2 {
                    bx[i][1] = (bx[i][1] - hh).clamp(0.0, h0 as f64 - 1.0);
                    bx[i + 2][1] = (bx[i + 2][1] + hh).clamp(0.0, h0 as f64 - 1.0);
                }
                bx = f32q(bx);
            }
            let (xl, xh) = geom::x_range(&bx);
            let (yl, yh) = geom::y_range(&bx);
            if xh - xl >= 2.0 && yh - yl >= 2.0 {
                boxes.push(bx);
            }
        }
        Ok(boxes)
    }

    /// Text, confidence and characters of each crop, read with `rec2` when asked.
    pub fn recognize(&self, crops: &[Image], second: bool) -> Result<Vec<LineRead>> {
        let rc = &self.cfg.rec;
        let hgt = rc.height;
        let prepared: Vec<Image> = crops
            .iter()
            .map(|cr| {
                let nw = 1.max((hgt as f64 * cr.width as f64 / cr.height.max(1) as f64).ceil() as usize);
                let line = im::resize_linear(cr, nw, hgt);
                if rc.plain { line.to_bgr() } else { flatten(&line.to_gray()) }
            })
            .collect();
        let ratios: Vec<f64> = prepared.iter().map(|c| c.width as f64 / c.height.max(1) as f64).collect();
        let mut out = vec![LineRead { text: String::new(), conf: 0.0, chars: Some(Vec::new()) }; crops.len()];
        let mut order: Vec<usize> = (0..crops.len()).collect();
        order.sort_by(|&a, &b| ratios[a].total_cmp(&ratios[b]));
        let model = if second { self.rec2.as_ref().unwrap_or(&self.rec) } else { &self.rec };
        for idx in order.chunks(rc.batch.max(1)) {
            let maxr = idx.iter().map(|&i| ratios[i]).fold(0.0, f64::max);
            let wb = rc.max_w.min(16.max((hgt as f64 * maxr).ceil() as usize));
            let plane = hgt * wb;
            let mut batch = vec![0f32; idx.len() * 3 * plane];
            let mut widths = Vec::with_capacity(idx.len());
            for (n, &i) in idx.iter().enumerate() {
                let rw = wb.min(1.max((hgt as f64 * ratios[i]).ceil() as usize));
                widths.push(rw);
                let img = im::resize_linear(&prepared[i], rw, hgt);
                let colour = img.channels >= 3;
                for y in 0..hgt {
                    for x in 0..rw {
                        for ch in 0..3 {
                            let v = img.at(x, y, if colour { ch } else { 0 });
                            batch[n * 3 * plane + ch * plane + y * wb + x] = (v as f32 / 255.0 - 0.5) / 0.5;
                        }
                    }
                }
            }
            let (shape, probs) = model.run(&[idx.len(), 3, hgt, wb], batch)?;
            let (t, classes) = (shape[1], shape[2]);
            for (n, &i) in idx.iter().enumerate() {
                let p = &probs[n * t * classes..(n + 1) * t * classes];
                out[i] = self.ctc(p, t, classes, wb as f64 / t as f64, widths[n]);
            }
        }
        Ok(out)
    }

    /// Greedy CTC decode with each character's frames as shares of the crop width.
    fn ctc(&self, p: &[f32], t: usize, classes: usize, stride: f64, width: usize) -> LineRead {
        let mut ids = Vec::with_capacity(t);
        let mut conf = Vec::with_capacity(t);
        for f in 0..t {
            let row = &p[f * classes..(f + 1) * classes];
            let (mut best, mut bv) = (0usize, f32::NEG_INFINITY);
            for (k, &v) in row.iter().enumerate() {
                if v > bv {
                    best = k;
                    bv = v;
                }
            }
            ids.push(best);
            conf.push(bv as f64);
        }
        let space = classes - 1;
        let hint = self.cfg.rec.space_hint;
        let mut chars: Vec<CharRead> = Vec::new();
        let mut s = 0;
        while s < t {
            let mut end = s + 1;
            while end < t && ids[end] == ids[s] {
                end += 1;
            }
            if ids[s] != 0 {
                // a recognizer that seldom wins with the space class still rates it highly over a real gap
                if hint > 0.0 && ids[s] != space && chars.last().is_some_and(|c| c.ch != " ") {
                    let gap_from =
                        ((chars.last().map_or(0.0, |c| c.x1) * width as f64 / stride).round() as usize).min(s);
                    let best = (gap_from..s).map(|f| p[f * classes + space]).fold(0.0f32, f32::max);
                    if best as f64 >= hint {
                        let x = (s as f64 * stride / width as f64).min(1.0);
                        chars.push(CharRead { ch: " ".into(), x0: x, x1: x, prob: conf[s] });
                    }
                }
                let ch = self.chars.get(ids[s]).cloned().unwrap_or_default();
                chars.push(CharRead {
                    ch,
                    x0: (s as f64 * stride / width as f64).min(1.0),
                    x1: (end as f64 * stride / width as f64).min(1.0),
                    prob: conf[s],
                });
            }
            s = end;
        }
        let text: String = chars.iter().map(|c| c.ch.as_str()).collect();
        let conf = if chars.is_empty() { 0.0 } else { chars.iter().map(|c| c.prob).sum::<f64>() / chars.len() as f64 };
        LineRead { text, conf, chars: Some(chars) }
    }

    /// Probability that each 48x80 window shows a ๙ (the judge9 classifier).
    pub fn judge_nines(&self, windows: &[Image]) -> Result<Vec<f32>> {
        let Some(judge) = &self.judge9 else { return Ok(vec![0.0; windows.len()]) };
        let mut out = Vec::with_capacity(windows.len());
        for chunk in windows.chunks(64) {
            let mut x = Vec::with_capacity(chunk.len() * 48 * 80);
            for w in chunk {
                x.extend(w.data.iter().map(|&v| v as f32 / 127.5 - 1.0));
            }
            let (_, p) = judge.run(&[chunk.len(), 1, 48, 80], x)?;
            out.extend(p);
        }
        Ok(out)
    }
}

/// 48x80 grey window of a line picture centred on the character read from x0..x1 (shares of its width).
pub fn nine_window(line: &Image, x0: f64, x1: f64) -> Image {
    let g = line.to_gray();
    let (h, w) = (g.height as i64, g.width as i64);
    let cx = (x0 + x1) / 2.0 * w as f64;
    let half = h as f64;
    let a = pyround(cx - half) as i64;
    let b = pyround(cx + half) as i64;
    let (left, right) = ((-a).max(0) as usize, (b - w).max(0) as usize);
    let mut g = g.crop(a.max(0) as usize, 0, b.min(w).max(0) as usize, h as usize);
    if left > 0 || right > 0 {
        g = g.pad_replicate_x(left, right);
    }
    let g = if h > 48 { im::resize_area(&g, 96, 48) } else { im::resize_linear(&g, 96, 48) };
    g.crop(8, 0, 88, 48)
}
