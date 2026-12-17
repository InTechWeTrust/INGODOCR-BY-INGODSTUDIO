// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! cv2.resize for 8-bit pictures: INTER_LINEAR in OpenCV's fixed point (11-bit taps, the vector path's rounding)
//! and INTER_AREA as area-weighted averages.

use crate::{Image, sat_u8};

const COEF_BITS: i32 = 11;
const COEF_SCALE: f32 = (1 << COEF_BITS) as f32;

/// Source index and fixed-point taps for one destination coordinate (half-pixel centres, edges clamped).
fn taps(d: usize, scale: f64, size: usize) -> (usize, usize, i32, i32) {
    let f = ((d as f64 + 0.5) * scale - 0.5) as f32;
    let mut s = f.floor() as i64;
    let mut frac = f - s as f32;
    if s < 0 {
        s = 0;
        frac = 0.0;
    }
    if s >= size as i64 - 1 {
        s = size as i64 - 1;
        frac = 0.0;
    }
    let a0 = (1.0 - frac) * COEF_SCALE;
    let a1 = frac * COEF_SCALE;
    let s = s as usize;
    (s, (s + 1).min(size - 1), a0.round_ties_even() as i32, a1.round_ties_even() as i32)
}

/// cv2.resize(src, (width, height)) with the default INTER_LINEAR.
pub fn resize_linear(src: &Image, width: usize, height: usize) -> Image {
    if width == src.width && height == src.height {
        return src.clone();
    }
    let ch = src.channels;
    let sx = src.width as f64 / width as f64;
    let sy = src.height as f64 / height as f64;
    let xt: Vec<_> = (0..width).map(|d| taps(d, sx, src.width)).collect();
    // Horizontal pass per source row as it is needed (each kept once).
    let hrow = |y: usize| -> Vec<i32> {
        let row = src.row(y);
        let mut out = vec![0i32; width * ch];
        for (dx, &(x0, x1, a0, a1)) in xt.iter().enumerate() {
            for c in 0..ch {
                out[dx * ch + c] = row[x0 * ch + c] as i32 * a0 + row[x1 * ch + c] as i32 * a1;
            }
        }
        out
    };
    let mut out = Image::new(width, height, ch);
    // The two source rows of the previous output row, reused when the next one needs them again.
    let mut kept: Vec<(usize, Vec<i32>)> = Vec::new();
    for dy in 0..height {
        let (y0, y1, b0, b1) = taps(dy, sy, src.height);
        let fetch = |y: usize| -> Vec<i32> {
            match kept.iter().find(|(k, _)| *k == y) {
                Some((_, r)) => r.clone(),
                None => hrow(y),
            }
        };
        let (r0, r1) = (fetch(y0), fetch(y1));
        kept = vec![(y0, r0.clone()), (y1, r1.clone())];
        let dst = &mut out.data[dy * width * ch..(dy + 1) * width * ch];
        for i in 0..width * ch {
            // OpenCV's VResizeLinearVec_32s8u: 16-bit multiply-high of (S >> 4) by the tap, then (+2) >> 2.
            let v = (((b0 * (r0[i] >> 4)) >> 16) + ((b1 * (r1[i] >> 4)) >> 16) + 2) >> 2;
            dst[i] = v.clamp(0, 255) as u8;
        }
    }
    out
}

/// Overlap of [a, a+1) with [lo, hi).
#[inline]
fn overlap(a: f64, lo: f64, hi: f64) -> f64 {
    ((a + 1.0).min(hi) - a.max(lo)).max(0.0)
}

/// cv2.resize with INTER_AREA when shrinking (area-weighted means); growing falls back to INTER_LINEAR as OpenCV does.
pub fn resize_area(src: &Image, width: usize, height: usize) -> Image {
    if width >= src.width && height >= src.height {
        return resize_linear(src, width, height);
    }
    let ch = src.channels;
    let sx = src.width as f64 / width as f64;
    let sy = src.height as f64 / height as f64;
    let mut out = Image::new(width, height, ch);
    let mut acc = vec![0f64; ch];
    for dy in 0..height {
        let (ylo, yhi) = (dy as f64 * sy, (dy as f64 + 1.0) * sy);
        let (ya, yb) = (ylo.floor() as usize, (yhi.ceil() as usize).min(src.height));
        for dx in 0..width {
            let (xlo, xhi) = (dx as f64 * sx, (dx as f64 + 1.0) * sx);
            let (xa, xb) = (xlo.floor() as usize, (xhi.ceil() as usize).min(src.width));
            acc.iter_mut().for_each(|v| *v = 0.0);
            let mut total = 0.0;
            for y in ya..yb {
                let wy = overlap(y as f64, ylo, yhi);
                for x in xa..xb {
                    let w = wy * overlap(x as f64, xlo, xhi);
                    total += w;
                    for (c, a) in acc.iter_mut().enumerate() {
                        *a += w * src.at(x, y, c) as f64;
                    }
                }
            }
            for (c, a) in acc.iter().enumerate() {
                out.put(dx, dy, c, sat_u8(a / total.max(1e-12)));
            }
        }
    }
    out
}
