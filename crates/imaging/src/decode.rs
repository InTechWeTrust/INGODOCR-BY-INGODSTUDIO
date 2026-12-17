// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Picture files to BGR, upright by their EXIF orientation (as cv2.imread with IMREAD_COLOR), with size limits so a
//! hostile file cannot make the app allocate gigabytes.

use crate::Image;
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use std::{io::Cursor, path::Path};

/// Largest side accepted, in pixels (an A0 scan at 600 DPI is about 28,000 px).
pub const MAX_SIDE: u32 = 30_000;
/// Largest decoded size accepted, in bytes.
pub const MAX_BYTES: u64 = 1 << 30;

pub fn load(path: &Path) -> Result<Image> {
    let bytes = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    decode(&bytes).with_context(|| format!("cannot decode {}", path.display()))
}

pub fn decode(bytes: &[u8]) -> Result<Image> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(orientation);
    let rgb = picture.to_rgb8();
    let (w, h) = (rgb.width() as usize, rgb.height() as usize);
    ensure!(w > 0 && h > 0, "empty picture");
    let mut data = rgb.into_raw();
    for p in data.chunks_exact_mut(3) {
        p.swap(0, 2);
    }
    Ok(Image { width: w, height: h, channels: 3, data })
}

/// JPEG bytes of a picture (BGR or grey), at `quality` 1-100: the page image inside a searchable PDF.
pub fn encode_jpeg(img: &Image, quality: u8) -> Result<Vec<u8>> {
    use image::{ExtendedColorType, codecs::jpeg::JpegEncoder};
    let mut out = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100));
    if img.channels == 1 {
        enc.encode(&img.data, img.width as u32, img.height as u32, ExtendedColorType::L8)?;
    } else {
        let mut rgb = img.data.clone();
        for p in rgb.chunks_exact_mut(3) {
            p.swap(0, 2);
        }
        enc.encode(&rgb, img.width as u32, img.height as u32, ExtendedColorType::Rgb8)?;
    }
    Ok(out)
}

/// Lossless PNG of a picture (kept pages of a document; the PDF export re-encodes them once).
pub fn encode_png(img: &Image) -> Result<Vec<u8>> {
    use image::{
        ExtendedColorType, ImageEncoder,
        codecs::png::{CompressionType, FilterType, PngEncoder},
    };
    let mut out = Vec::new();
    let enc = PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Adaptive);
    if img.channels == 1 {
        enc.write_image(&img.data, img.width as u32, img.height as u32, ExtendedColorType::L8)?;
    } else {
        let mut rgb = img.data.clone();
        for p in rgb.chunks_exact_mut(3) {
            p.swap(0, 2);
        }
        enc.write_image(&rgb, img.width as u32, img.height as u32, ExtendedColorType::Rgb8)?;
    }
    Ok(out)
}
