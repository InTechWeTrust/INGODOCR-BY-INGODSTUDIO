// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! getPerspectiveTransform, getRotationMatrix2D, warpPerspective and warpAffine with INTER_CUBIC, following
//! OpenCV: source positions on a 1/32-pixel grid, cubic taps with A = -0.75 in 15-bit fixed point.

use crate::Image;

/// 3x3 map, row-major.
pub type Homography = [[f64; 3]; 3];
/// 2x3 map, row-major.
pub type Affine = [[f64; 3]; 2];

const TAB: i32 = 32;
const COEF_SCALE: i32 = 1 << 15;

fn cubic(x: f64) -> [f64; 4] {
    const A: f64 = -0.75;
    let c0 = ((A * (x + 1.0) - 5.0 * A) * (x + 1.0) + 8.0 * A) * (x + 1.0) - 4.0 * A;
    let c1 = ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0;
    let c2 = ((A + 2.0) * (1.0 - x) - (A + 3.0)) * (1.0 - x) * (1.0 - x) + 1.0;
    [c0, c1, c2, 1.0 - c0 - c1 - c2]
}

/// 16 integer taps for one sub-pixel position, summing exactly to 2^15 (OpenCV's initInterTab2D).
fn taps(fx: i32, fy: i32) -> [i32; 16] {
    let vx = cubic(fx as f64 / TAB as f64);
    let vy = cubic(fy as f64 / TAB as f64);
    let mut t = [0i32; 16];
    let mut sum = 0;
    for i in 0..4 {
        for j in 0..4 {
            let v = ((vy[i] * vx[j]) as f32 * COEF_SCALE as f32).round_ties_even() as i32;
            t[i * 4 + j] = v;
            sum += v;
        }
    }
    if sum != COEF_SCALE {
        let diff = sum - COEF_SCALE;
        let (mut lo, mut hi) = (5, 5);
        for k1 in 1..3 {
            for k2 in 1..3 {
                let k = k1 * 4 + k2;
                if t[k] < t[lo] {
                    lo = k;
                }
                if t[k] > t[hi] {
                    hi = k;
                }
            }
        }
        if diff < 0 {
            t[hi] -= diff;
        } else {
            t[lo] -= diff;
        }
    }
    t
}

/// One output pixel from source position (X, Y) given in 1/32 pixels.
fn sample(src: &Image, x: i32, y: i32, border: Option<&[u8]>, out: &mut [u8]) {
    let (ix, iy) = (x >> 5, y >> 5);
    let t = taps(x & 31, y & 31);
    let (w, h) = (src.width as i32, src.height as i32);
    for (c, o) in out.iter_mut().enumerate() {
        let mut acc: i64 = 0;
        for i in 0..4 {
            for j in 0..4 {
                let (sx, sy) = (ix - 1 + j, iy - 1 + i);
                let v = if sx >= 0 && sy >= 0 && sx < w && sy < h {
                    src.at(sx as usize, sy as usize, c)
                } else {
                    match border {
                        Some(fill) => fill[c],
                        None => src.at(sx.clamp(0, w - 1) as usize, sy.clamp(0, h - 1) as usize, c),
                    }
                };
                acc += v as i64 * t[(i * 4 + j) as usize] as i64;
            }
        }
        *o = ((acc + (1 << 14)) >> 15).clamp(0, 255) as u8;
    }
}

fn invert3(m: &Homography) -> Homography {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    let d = if det != 0.0 { 1.0 / det } else { 0.0 };
    [
        [
            (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * d,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * d,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * d,
        ],
        [
            (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * d,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * d,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * d,
        ],
        [
            (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * d,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * d,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * d,
        ],
    ]
}

/// The map taking four source points onto four destination points.
pub fn perspective_transform(src: &[[f64; 2]; 4], dst: &[[f64; 2]; 4]) -> Homography {
    // 8 unknowns (m22 = 1): Gaussian elimination with partial pivoting.
    let mut a = [[0f64; 9]; 8];
    for i in 0..4 {
        let ([x, y], [u, v]) = (src[i], dst[i]);
        a[i] = [x, y, 1.0, 0.0, 0.0, 0.0, -x * u, -y * u, u];
        a[i + 4] = [0.0, 0.0, 0.0, x, y, 1.0, -x * v, -y * v, v];
    }
    for col in 0..8 {
        let piv = (col..8).max_by(|&p, &q| a[p][col].abs().total_cmp(&a[q][col].abs())).unwrap_or(col);
        a.swap(col, piv);
        let p = a[col][col];
        if p == 0.0 {
            continue;
        }
        for r in 0..8 {
            if r != col {
                let f = a[r][col] / p;
                for k in col..9 {
                    a[r][k] -= f * a[col][k];
                }
            }
        }
    }
    let s: Vec<f64> = (0..8).map(|i| if a[i][i] != 0.0 { a[i][8] / a[i][i] } else { 0.0 }).collect();
    [[s[0], s[1], s[2]], [s[3], s[4], s[5]], [s[6], s[7], 1.0]]
}

/// cv2.warpPerspective(src, m, (width, height), flags=INTER_CUBIC, borderMode=BORDER_REPLICATE)
pub fn warp_perspective_cubic(src: &Image, m: &Homography, width: usize, height: usize) -> Image {
    let inv = invert3(m);
    let mut out = Image::new(width, height, src.channels);
    let mut px = vec![0u8; src.channels];
    for y in 0..height {
        for x in 0..width {
            let (xf, yf) = (x as f64, y as f64);
            let x0 = inv[0][0] * xf + inv[0][1] * yf + inv[0][2];
            let y0 = inv[1][0] * xf + inv[1][1] * yf + inv[1][2];
            let w = inv[2][0] * xf + inv[2][1] * yf + inv[2][2];
            let w = if w != 0.0 { TAB as f64 / w } else { 0.0 };
            let xs = (x0 * w).clamp(i32::MIN as f64, i32::MAX as f64).round_ties_even() as i32;
            let ys = (y0 * w).clamp(i32::MIN as f64, i32::MAX as f64).round_ties_even() as i32;
            sample(src, xs, ys, None, &mut px);
            let i = (y * width + x) * src.channels;
            out.data[i..i + src.channels].copy_from_slice(&px);
        }
    }
    out
}

/// cv2.getRotationMatrix2D(center, angle_degrees, scale)
pub fn rotation_matrix(cx: f64, cy: f64, angle: f64, scale: f64) -> Affine {
    let a = angle.to_radians();
    let (alpha, beta) = (a.cos() * scale, a.sin() * scale);
    [[alpha, beta, (1.0 - alpha) * cx - beta * cy], [-beta, alpha, beta * cx + (1.0 - alpha) * cy]]
}

/// cv2.warpAffine(src, m, (width, height), flags=INTER_CUBIC, borderMode=BORDER_CONSTANT, borderValue=fill)
pub fn warp_affine_cubic(src: &Image, m: &Affine, width: usize, height: usize, fill: &[u8]) -> Image {
    let full = [m[0], m[1], [0.0, 0.0, 1.0]];
    let inv = invert3(&full);
    let mut out = Image::new(width, height, src.channels);
    let mut px = vec![0u8; src.channels];
    for y in 0..height {
        for x in 0..width {
            let (xf, yf) = (x as f64, y as f64);
            let xs = ((inv[0][0] * xf + inv[0][1] * yf + inv[0][2]) * TAB as f64).round_ties_even() as i32;
            let ys = ((inv[1][0] * xf + inv[1][1] * yf + inv[1][2]) * TAB as f64).round_ties_even() as i32;
            sample(src, xs, ys, Some(fill), &mut px);
            let i = (y * width + x) * src.channels;
            out.data[i..i + src.channels].copy_from_slice(&px);
        }
    }
    out
}
