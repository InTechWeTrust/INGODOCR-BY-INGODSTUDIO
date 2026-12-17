// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
use super::*;

fn gradient(w: usize, h: usize) -> Image {
    let mut img = Image::new(w, h, 3);
    for y in 0..h {
        for x in 0..w {
            for c in 0..3 {
                img.put(x, y, c, ((x * 7 + y * 3 + c * 40) % 256) as u8);
            }
        }
    }
    img
}

#[test]
fn gray_uses_opencv_weights() {
    let img = Image::filled(1, 1, &[10, 200, 30]); // B G R
    assert_eq!(img.to_gray().data[0], ((10 * 1868 + 200 * 9617 + 30 * 4899 + 8192) >> 14) as u8);
}

#[test]
fn resize_same_size_is_a_copy() {
    let img = gradient(9, 5);
    assert_eq!(resize_linear(&img, 9, 5), img);
}

#[test]
fn resize_constant_stays_constant() {
    let img = Image::filled(13, 7, &[90, 90, 90]);
    for (w, h) in [(5, 3), (40, 21), (13, 2)] {
        assert!(resize_linear(&img, w, h).data.iter().all(|&v| v == 90));
        assert!(resize_area(&img, w.min(12), h.min(6)).data.iter().all(|&v| v == 90));
    }
}

#[test]
fn rot90_round_trip() {
    let img = gradient(6, 4);
    assert_eq!(img.rot90(1).rot90(-1), img);
    assert_eq!(img.rot90(2), img.flip_both());
    assert_eq!(img.rot90(1).width, 4);
}

#[test]
fn identity_warp_keeps_pixels() {
    let img = gradient(16, 10);
    let pts = [[0.0, 0.0], [15.0, 0.0], [15.0, 9.0], [0.0, 9.0]];
    let m = perspective_transform(&pts, &pts);
    assert_eq!(warp_perspective_cubic(&img, &m, 16, 10), img);
    let a = rotation_matrix(8.0, 5.0, 0.0, 1.0);
    assert_eq!(warp_affine_cubic(&img, &a, 16, 10, &[255, 255, 255]), img);
}

#[test]
fn pad_and_crop_round_trip() {
    let img = gradient(5, 4);
    let padded = img.pad_constant(3, &[255, 255, 255]);
    assert_eq!(padded.crop(3, 3, 8, 7), img);
    assert_eq!(padded.at(0, 0, 1), 255);
}
