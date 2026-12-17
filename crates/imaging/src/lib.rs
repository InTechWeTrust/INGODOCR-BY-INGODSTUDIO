// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Pictures for the OCR pipeline: 8-bit BGR or grey, row-major, as OpenCV keeps them, and the few operations the
//! pipeline needs (colour, resize, warps, borders, turns). Written to follow OpenCV's own definitions so the Rust
//! port reads pages the way the Python reference does, without linking OpenCV.

mod decode;
mod resize;
mod warp;

pub use decode::{decode, encode_jpeg, encode_png, load};
pub use resize::{resize_area, resize_linear};
pub use warp::{Affine, Homography, perspective_transform, rotation_matrix, warp_affine_cubic, warp_perspective_cubic};

/// An 8-bit picture: `channels` is 3 (BGR) or 1 (grey).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub channels: usize,
    pub data: Vec<u8>,
}

impl Image {
    pub fn new(width: usize, height: usize, channels: usize) -> Self {
        Self { width, height, channels, data: vec![0; width * height * channels] }
    }

    pub fn filled(width: usize, height: usize, value: &[u8]) -> Self {
        let mut data = Vec::with_capacity(width * height * value.len());
        for _ in 0..width * height {
            data.extend_from_slice(value);
        }
        Self { width, height, channels: value.len(), data }
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    #[inline]
    pub fn at(&self, x: usize, y: usize, c: usize) -> u8 {
        self.data[(y * self.width + x) * self.channels + c]
    }

    #[inline]
    pub fn put(&mut self, x: usize, y: usize, c: usize, v: u8) {
        let i = (y * self.width + x) * self.channels + c;
        self.data[i] = v;
    }

    pub fn row(&self, y: usize) -> &[u8] {
        let n = self.width * self.channels;
        &self.data[y * n..(y + 1) * n]
    }

    /// Grey from BGR with OpenCV's fixed-point weights (R .299, G .587, B .114).
    pub fn to_gray(&self) -> Image {
        if self.channels == 1 {
            return self.clone();
        }
        let mut out = Image::new(self.width, self.height, 1);
        for (o, p) in out.data.iter_mut().zip(self.data.chunks_exact(3)) {
            let (b, g, r) = (p[0] as u32, p[1] as u32, p[2] as u32);
            *o = ((b * 1868 + g * 9617 + r * 4899 + (1 << 13)) >> 14) as u8;
        }
        out
    }

    /// BGR copy of a grey picture (BGR pictures are returned as they are).
    pub fn to_bgr(&self) -> Image {
        if self.channels == 3 {
            return self.clone();
        }
        let mut data = Vec::with_capacity(self.data.len() * 3);
        for &v in &self.data {
            data.extend_from_slice(&[v, v, v]);
        }
        Image { width: self.width, height: self.height, channels: 3, data }
    }

    /// A rectangle of the picture (clamped to it).
    pub fn crop(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> Image {
        let (x1, y1) = (x1.min(self.width), y1.min(self.height));
        let (x0, y0) = (x0.min(x1), y0.min(y1));
        let mut out = Image::new(x1 - x0, y1 - y0, self.channels);
        let n = (x1 - x0) * self.channels;
        for y in y0..y1 {
            let s = (y * self.width + x0) * self.channels;
            let d = (y - y0) * n;
            out.data[d..d + n].copy_from_slice(&self.data[s..s + n]);
        }
        out
    }

    /// A constant border on every side (cv2.copyMakeBorder, BORDER_CONSTANT).
    pub fn pad_constant(&self, pad: usize, value: &[u8]) -> Image {
        let mut out = Image::filled(self.width + 2 * pad, self.height + 2 * pad, value);
        let n = self.width * self.channels;
        for y in 0..self.height {
            let d = ((y + pad) * out.width + pad) * self.channels;
            out.data[d..d + n].copy_from_slice(self.row(y));
        }
        out
    }

    /// Columns added left and right by repeating the edge columns (BORDER_REPLICATE).
    pub fn pad_replicate_x(&self, left: usize, right: usize) -> Image {
        let mut out = Image::new(self.width + left + right, self.height, self.channels);
        for y in 0..self.height {
            for x in 0..out.width {
                let sx = x.saturating_sub(left).min(self.width - 1);
                for c in 0..self.channels {
                    out.put(x, y, c, self.at(sx, y, c));
                }
            }
        }
        out
    }

    /// np.rot90(img, k): k = 1 counter-clockwise, -1 clockwise, 2 half a turn.
    pub fn rot90(&self, k: i32) -> Image {
        let k = k.rem_euclid(4);
        if k == 0 {
            return self.clone();
        }
        if k == 2 {
            return self.flip_both();
        }
        let (w, h) = (self.width, self.height);
        let mut out = Image::new(h, w, self.channels);
        for y in 0..h {
            for x in 0..w {
                // counter-clockwise: (x, y) -> (y, w-1-x); clockwise: (x, y) -> (h-1-y, x)
                let (nx, ny) = if k == 1 { (y, w - 1 - x) } else { (h - 1 - y, x) };
                for c in 0..self.channels {
                    out.put(nx, ny, c, self.at(x, y, c));
                }
            }
        }
        out
    }

    /// img[::-1, ::-1]
    pub fn flip_both(&self) -> Image {
        let mut out = Image::new(self.width, self.height, self.channels);
        let ch = self.channels;
        let total = self.width * self.height;
        for i in 0..total {
            let j = total - 1 - i;
            out.data[j * ch..(j + 1) * ch].copy_from_slice(&self.data[i * ch..(i + 1) * ch]);
        }
        out
    }

    /// Every value through a 256-entry table (cv2.LUT).
    pub fn lut(&self, table: &[u8; 256]) -> Image {
        let mut out = self.clone();
        for v in &mut out.data {
            *v = table[*v as usize];
        }
        out
    }
}

/// Round to nearest (ties to even, as cvRound) and saturate to u8, like OpenCV's saturate_cast<uchar>(double).
#[inline]
pub fn sat_u8(v: f64) -> u8 {
    let r = v.round_ties_even();
    if r <= 0.0 {
        0
    } else if r >= 255.0 {
        255
    } else {
        r as u8
    }
}

#[cfg(test)]
mod tests;
