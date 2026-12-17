// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Box geometry for the DB text detector, in plain Rust: connected regions of a bitmap, convex hull, minimum-area
//! rectangle (cv2.minAreaRect + boxPoints), polygon area / perimeter, the mean of a map inside a quad
//! (cv2.fillPoly + cv2.mean), and the round-joined polygon offset of Clipper 6.4 (pyclipper) used to "unclip" a box.

/// A point (x, y).
pub type Pt = [f64; 2];
/// Four corners: top-left, top-right, bottom-right, bottom-left.
pub type Quad = [Pt; 4];

pub fn dist(a: Pt, b: Pt) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn sub(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn add(a: Pt, b: Pt) -> Pt {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn scale(a: Pt, s: f64) -> Pt {
    [a[0] * s, a[1] * s]
}

/// Width of a quad along its top edge and height along its left edge.
pub fn width(q: &Quad) -> f64 {
    dist(q[0], q[1])
}

pub fn height(q: &Quad) -> f64 {
    dist(q[0], q[3])
}

pub fn x_range(q: &Quad) -> (f64, f64) {
    q.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])))
}

pub fn y_range(q: &Quad) -> (f64, f64) {
    q.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])))
}

/// 4 points -> top-left, top-right, bottom-right, bottom-left (sorted by x, then each pair by y).
pub fn order_points(pts: [Pt; 4]) -> Quad {
    let mut p = pts;
    // numpy's argsort on 4 values is an insertion sort: stable.
    p.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut l, mut r) = ([p[0], p[1]], [p[2], p[3]]);
    l.sort_by(|a, b| a[1].total_cmp(&b[1]));
    r.sort_by(|a, b| a[1].total_cmp(&b[1]));
    [l[0], r[0], r[1], l[1]]
}

fn cross(o: Pt, a: Pt, b: Pt) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// Convex hull (Andrew's monotone chain), counter-clockwise in a y-down frame's terms, no collinear points.
pub fn convex_hull(points: &[Pt]) -> Vec<Pt> {
    let mut p: Vec<Pt> = points.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let mut hull: Vec<Pt> = Vec::with_capacity(p.len() * 2);
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &Pt>> = if pass == 0 { Box::new(p.iter()) } else { Box::new(p.iter().rev()) };
        for &q in iter {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], q) <= 0.0 {
                hull.pop();
            }
            hull.push(q);
        }
        hull.pop();
    }
    hull
}

/// cv2.minAreaRect + cv2.boxPoints + order_points: the smallest rectangle around the points, and its shorter side.
pub fn min_area_rect(points: &[Pt]) -> (Quad, f64) {
    let hull = convex_hull(points);
    match hull.len() {
        0 => return ([[0.0; 2]; 4], 0.0),
        1 => return ([hull[0]; 4], 0.0),
        _ => {}
    }
    let n = hull.len();
    let mut best: Option<(f64, Quad, f64)> = None;
    for i in 0..n {
        let (a, b) = (hull[i], hull[(i + 1) % n]);
        let len = dist(a, b);
        if len == 0.0 {
            continue;
        }
        let u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let v = [-u[1], u[0]];
        let (mut s0, mut s1, mut t0, mut t1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for &p in &hull {
            let d = sub(p, a);
            let (s, t) = (d[0] * u[0] + d[1] * u[1], d[0] * v[0] + d[1] * v[1]);
            s0 = s0.min(s);
            s1 = s1.max(s);
            t0 = t0.min(t);
            t1 = t1.max(t);
        }
        let area = (s1 - s0) * (t1 - t0);
        if best.as_ref().is_none_or(|(ba, _, _)| area < *ba - 1e-9) {
            let corner = |s: f64, t: f64| add(a, add(scale(u, s), scale(v, t)));
            let q = [corner(s0, t0), corner(s1, t0), corner(s1, t1), corner(s0, t1)];
            // boxPoints works in float32
            let q = q.map(|p| [p[0] as f32 as f64, p[1] as f32 as f64]);
            best = Some((area, q, (s1 - s0).min(t1 - t0)));
        }
    }
    let (_, q, side) = best.unwrap_or((0.0, [hull[0]; 4], 0.0));
    (order_points(q), side)
}

/// cv2.contourArea (absolute) and cv2.arcLength(closed=True).
pub fn area_and_perimeter(poly: &[Pt]) -> (f64, f64) {
    let n = poly.len();
    let (mut a, mut l) = (0.0, 0.0);
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        a += p[0] * q[1] - q[0] * p[1];
        l += dist(p, q);
    }
    ((a / 2.0).abs(), l)
}

/// Mean of `map` (row-major, `w` x `h`) over the pixels a convex quad covers, after its corners are cut to
/// integers as `_box_score` does (mask from cv2.fillPoly on the truncated corners).
pub fn mean_in_quad(map: &[f32], w: usize, h: usize, q: &Quad) -> f64 {
    let clampi = |v: f64, hi: usize| (v as i64).clamp(0, hi as i64 - 1);
    let (xl, xh) = x_range(q);
    let (yl, yh) = y_range(q);
    let (x0, x1) = (clampi(xl.floor(), w), clampi(xh.ceil(), w));
    let (y0, y1) = (clampi(yl.floor(), h), clampi(yh.ceil(), h));
    let pts: Vec<Pt> =
        q.iter().map(|p| [((p[0] - x0 as f64) as i64) as f64, ((p[1] - y0 as f64) as i64) as f64]).collect();
    let (mut sum, mut count) = (0.0f64, 0usize);
    let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
    let pmin = pts.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min).max(0.0) as i64;
    let pmax = (pts.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max) as i64).min(bh - 1);
    for y in pmin..=pmax {
        let yf = y as f64;
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..4 {
            let (a, b) = (pts[i], pts[(i + 1) % 4]);
            if (a[1] <= yf && yf <= b[1]) || (b[1] <= yf && yf <= a[1]) {
                if a[1] == b[1] {
                    lo = lo.min(a[0].min(b[0]));
                    hi = hi.max(a[0].max(b[0]));
                } else {
                    let x = a[0] + (yf - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
                    lo = lo.min(x);
                    hi = hi.max(x);
                }
            }
        }
        if lo > hi {
            continue;
        }
        let (xa, xb) = ((lo.round() as i64).max(0), (hi.round() as i64).min(bw - 1));
        for x in xa..=xb {
            sum += map[((y + y0) as usize) * w + (x + x0) as usize] as f64;
            count += 1;
        }
    }
    if count == 0 { 0.0 } else { sum / count as f64 }
}

/// Clipper's Round: half away from zero.
fn cround(v: f64) -> f64 {
    if v < 0.0 { (v - 0.5).trunc() } else { (v + 0.5).trunc() }
}

/// pyclipper.PyclipperOffset with JT_ROUND / ET_CLOSEDPOLYGON (ArcTolerance 0.25) on one polygon. Points are cut to
/// integers on the way in, as pyclipper does with floats. Returns the offset polygon's points (integers).
pub fn offset_round(poly: &[Pt], delta: f64) -> Vec<Pt> {
    let mut src: Vec<Pt> = poly.iter().map(|p| [p[0].trunc(), p[1].trunc()]).collect();
    src.dedup();
    while src.len() > 1 && src.first() == src.last() {
        src.pop();
    }
    if src.len() < 3 {
        return Vec::new();
    }
    if delta.abs() < 1e-20 {
        return src;
    }
    // Clipper orientation: Area >= 0 means "outer"; flip the path otherwise.
    let mut a = 0.0;
    for i in 0..src.len() {
        let j = if i == 0 { src.len() - 1 } else { i - 1 };
        a += (src[j][0] + src[i][0]) * (src[j][1] - src[i][1]);
    }
    if -a * 0.5 < 0.0 {
        src.reverse();
    }
    let y = if 0.25 > delta.abs() * 0.25 { delta.abs() * 0.25 } else { 0.25 };
    let mut steps = std::f64::consts::PI / (1.0 - y / delta.abs()).acos();
    if steps > delta.abs() * std::f64::consts::PI {
        steps = delta.abs() * std::f64::consts::PI;
    }
    let two_pi = 2.0 * std::f64::consts::PI;
    let (mut msin, mcos) = ((two_pi / steps).sin(), (two_pi / steps).cos());
    let steps_per_rad = steps / two_pi;
    if delta < 0.0 {
        msin = -msin;
    }
    let n = src.len();
    let normals: Vec<Pt> = (0..n)
        .map(|j| {
            let (p, q) = (src[j], src[(j + 1) % n]);
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            if dx == 0.0 && dy == 0.0 {
                return [0.0, 0.0];
            }
            let f = 1.0 / (dx * dx + dy * dy).sqrt();
            [dy * f, -dx * f]
        })
        .collect();
    let mut out = Vec::new();
    let mut k = n - 1;
    for j in 0..n {
        let (nk, nj, s) = (normals[k], normals[j], src[j]);
        let mut sin_a = nk[0] * nj[1] - nj[0] * nk[1];
        let cos_a = nk[0] * nj[0] + nj[1] * nk[1];
        if (sin_a * delta).abs() < 1.0 {
            if cos_a > 0.0 {
                out.push([cround(s[0] + nk[0] * delta), cround(s[1] + nk[1] * delta)]);
                k = j;
                continue;
            }
        } else {
            sin_a = sin_a.clamp(-1.0, 1.0);
        }
        if sin_a * delta < 0.0 {
            out.push([cround(s[0] + nk[0] * delta), cround(s[1] + nk[1] * delta)]);
            out.push(s);
            out.push([cround(s[0] + nj[0] * delta), cround(s[1] + nj[1] * delta)]);
        } else {
            let a = sin_a.atan2(nk[0] * nj[0] + nk[1] * nj[1]);
            let count = (cround(steps_per_rad * a.abs()) as i64).max(1);
            let (mut x, mut yv) = (nk[0], nk[1]);
            for _ in 0..count {
                out.push([cround(s[0] + x * delta), cround(s[1] + yv * delta)]);
                let x2 = x;
                x = x * mcos - msin * yv;
                yv = x2 * msin + yv * mcos;
            }
            out.push([cround(s[0] + nj[0] * delta), cround(s[1] + nj[1] * delta)]);
        }
        k = j;
    }
    out
}

/// For every 8-connected region of `true` pixels: the points whose hull is the region's hull (each row's leftmost
/// and rightmost pixel), in pixel coordinates. Regions come in raster order of their first pixel.
pub fn regions(bitmap: &[bool], w: usize, h: usize) -> Vec<Vec<Pt>> {
    let mut label = vec![u32::MAX; w * h];
    let mut out: Vec<Vec<Pt>> = Vec::new();
    let mut stack = Vec::new();
    for start in 0..w * h {
        if !bitmap[start] || label[start] != u32::MAX {
            continue;
        }
        let id = out.len() as u32;
        label[start] = id;
        stack.push(start);
        // per-row extremes: row -> (min x, max x)
        let mut rows: Vec<(usize, usize, usize)> = Vec::new();
        let mut row_index = std::collections::HashMap::new();
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            let e = row_index.entry(y).or_insert_with(|| {
                rows.push((y, x, x));
                rows.len() - 1
            });
            let r = &mut rows[*e];
            r.1 = r.1.min(x);
            r.2 = r.2.max(x);
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                        continue;
                    }
                    let j = ny as usize * w + nx as usize;
                    if bitmap[j] && label[j] == u32::MAX {
                        label[j] = id;
                        stack.push(j);
                    }
                }
            }
        }
        let mut pts = Vec::with_capacity(rows.len() * 2);
        for (y, x0, x1) in rows {
            pts.push([x0 as f64, y as f64]);
            if x1 != x0 {
                pts.push([x1 as f64, y as f64]);
            }
        }
        out.push(pts);
    }
    out
}

/// Median as numpy computes it (mean of the two middle values for an even count). Empty -> NaN.
pub fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() { f64::NAN } else { values.iter().sum::<f64>() / values.len() as f64 }
}

/// Points through a 3x3 map.
pub fn apply(m: &[[f64; 3]; 3], q: &Quad) -> Quad {
    q.map(|p| [m[0][0] * p[0] + m[0][1] * p[1] + m[0][2], m[1][0] * p[0] + m[1][1] * p[1] + m[1][2]])
}

pub fn matmul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    r
}

pub fn invert(m: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    let d = 1.0 / det;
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

pub const IDENTITY: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// 3x3 map from a `w` x `h` image to np.rot90(image, k) coordinates (k = 1, -1 or 2).
pub fn rot90_matrix(k: i32, w: usize, h: usize) -> [[f64; 3]; 3] {
    let (w, h) = (w as f64, h as f64);
    match k {
        1 => [[0.0, 1.0, 0.0], [-1.0, 0.0, w - 1.0], [0.0, 0.0, 1.0]],
        -1 => [[0.0, -1.0, h - 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        _ => [[-1.0, 0.0, w - 1.0], [0.0, -1.0, h - 1.0], [0.0, 0.0, 1.0]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_of_axis_aligned_points() {
        let pts = [[2.0, 3.0], [10.0, 3.0], [10.0, 7.0], [2.0, 7.0], [5.0, 5.0]];
        let (q, side) = min_area_rect(&pts);
        assert_eq!(q, [[2.0, 3.0], [10.0, 3.0], [10.0, 7.0], [2.0, 7.0]]);
        assert_eq!(side, 4.0);
    }

    #[test]
    fn offset_grows_a_rectangle_by_delta() {
        let sq = [[0.0, 0.0], [100.0, 0.0], [100.0, 20.0], [0.0, 20.0]];
        let out = offset_round(&sq, 7.0);
        let (q, _) = min_area_rect(&out);
        assert_eq!(q[0], [-7.0, -7.0]);
        assert_eq!(q[2], [107.0, 27.0]);
    }

    #[test]
    fn regions_are_8_connected() {
        #[rustfmt::skip]
        let bm = [true, false, false,
                  false, true, false,
                  false, false, false];
        assert_eq!(regions(&bm, 3, 3).len(), 1);
    }

    #[test]
    fn mean_inside_quad() {
        let map = vec![1.0f32; 100];
        let q = [[1.0, 1.0], [8.0, 1.0], [8.0, 5.0], [1.0, 5.0]];
        assert!((mean_in_quad(&map, 10, 10, &q) - 1.0).abs() < 1e-9);
    }
}
