// SPDX-License-Identifier: GPL-2.0-only
//! Pure math and file parsing helpers for `pointClouds.*`.
use oblikovati_api::types::{Matrix, Point};

// tol:relative — largest ratio of the second to the first principal variance of points on one line.
const COLLINEAR_SPREAD_RATIO: f64 = 1.0e-12;

pub(super) fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

pub(super) fn parse_ascii_points(raw: &[u8]) -> Vec<[f64; 3]> {
    let text = String::from_utf8_lossy(raw);
    let lines = text.lines();
    let mut in_ply_header = false;
    let mut points = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("ply") {
            in_ply_header = true;
            continue;
        }
        if in_ply_header {
            if trimmed.eq_ignore_ascii_case("end_header") {
                in_ply_header = false;
            }
            continue;
        }
        let mut parts = trimmed
            .split(|c: char| c.is_ascii_whitespace() || c == ',' || c == ';')
            .filter(|s| !s.is_empty());
        let (Some(xs), Some(ys), Some(zs)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        if let (Ok(x), Ok(y), Ok(z)) = (xs.parse::<f64>(), ys.parse::<f64>(), zs.parse::<f64>())
            && x.is_finite()
            && y.is_finite()
            && z.is_finite()
        {
            points.push([x, y, z]);
        }
    }
    points
}

pub(super) fn to_model_space(transform: &Matrix, scale: f64, p: [f64; 3]) -> [f64; 3] {
    let sx = p[0] * scale;
    let sy = p[1] * scale;
    let sz = p[2] * scale;
    let m = &transform.cells;
    [
        m[0] * sx + m[1] * sy + m[2] * sz + m[3],
        m[4] * sx + m[5] * sy + m[6] * sz + m[7],
        m[8] * sx + m[9] * sy + m[10] * sz + m[11],
    ]
}

pub(super) fn from_model_space(transform: &Matrix, scale: f64, p: [f64; 3]) -> Option<[f64; 3]> {
    if !scale.is_finite() || scale.abs() <= 1e-12 {
        return None;
    }
    let inv = invert_mat4(&transform.cells)?;
    let lx = inv[0] * p[0] + inv[1] * p[1] + inv[2] * p[2] + inv[3];
    let ly = inv[4] * p[0] + inv[5] * p[1] + inv[6] * p[2] + inv[7];
    let lz = inv[8] * p[0] + inv[9] * p[1] + inv[10] * p[2] + inv[11];
    let out = [lx / scale, ly / scale, lz / scale];
    if out.iter().all(|v| v.is_finite()) {
        Some(out)
    } else {
        None
    }
}

fn invert_mat4(m: &[f64; 16]) -> Option<[f64; 16]> {
    let mut a = [[0.0_f64; 8]; 4];
    for r in 0..4 {
        for c in 0..4 {
            a[r][c] = m[r * 4 + c];
            a[r][4 + c] = if r == c { 1.0 } else { 0.0 };
        }
    }
    for col in 0..4 {
        let mut pivot = col;
        let mut best = a[col][col].abs();
        for (row, item) in a.iter().enumerate().skip(col + 1) {
            if item[col].abs() > best {
                best = item[col].abs();
                pivot = row;
            }
        }
        if !best.is_finite() || best <= 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for cell in &mut a[col] {
            *cell /= div;
        }
        let pivot_row = a[col];
        for (row, target) in a.iter_mut().enumerate() {
            if row == col {
                continue;
            }
            let factor = target[col];
            for (dst, &src) in target.iter_mut().zip(pivot_row.iter()) {
                *dst -= factor * src;
            }
        }
    }
    let mut out = [0.0_f64; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[r * 4 + c] = a[r][4 + c];
        }
    }
    Some(out)
}

pub(super) fn point_in_box(p: [f64; 3], min: Point, max: Point) -> bool {
    p[0] >= min.x
        && p[0] <= max.x
        && p[1] >= min.y
        && p[1] <= max.y
        && p[2] >= min.z
        && p[2] <= max.z
}

pub(super) fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Fit a least-squares plane `(origin, unit_normal)` to 3D points via 3x3 covariance Jacobi.
pub(super) fn fit_least_squares_plane(points: &[[f64; 3]]) -> Option<(Point, Point)> {
    if points.len() < 3 {
        return None;
    }
    let n = points.len() as f64;
    let mut c = [0.0_f64; 3];
    for p in points {
        c[0] += p[0];
        c[1] += p[1];
        c[2] += p[2];
    }
    c[0] /= n;
    c[1] /= n;
    c[2] /= n;

    let mut cov = [[0.0_f64; 3]; 3];
    for p in points {
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        for r in 0..3 {
            for col in 0..3 {
                cov[r][col] += d[r] * d[col];
            }
        }
    }

    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        let mut p_idx = 0;
        let mut q_idx = 1;
        let mut max_off = cov[0][1].abs();
        for &(i, j) in &[(0, 2), (1, 2)] {
            if cov[i][j].abs() > max_off {
                max_off = cov[i][j].abs();
                p_idx = i;
                q_idx = j;
            }
        }
        if max_off <= 1e-14 {
            break;
        }
        let app = cov[p_idx][p_idx];
        let aqq = cov[q_idx][q_idx];
        let apq = cov[p_idx][q_idx];
        let theta = 0.5 * (2.0 * apq).atan2(aqq - app);
        let cs = theta.cos();
        let sn = theta.sin();
        let third = 3 - p_idx - q_idx;
        let akp = cov[third][p_idx];
        let akq = cov[third][q_idx];
        cov[third][p_idx] = cs * akp - sn * akq;
        cov[p_idx][third] = cov[third][p_idx];
        cov[third][q_idx] = sn * akp + cs * akq;
        cov[q_idx][third] = cov[third][q_idx];
        cov[p_idx][p_idx] = cs * cs * app - 2.0 * sn * cs * apq + sn * sn * aqq;
        cov[q_idx][q_idx] = sn * sn * app + 2.0 * sn * cs * apq + cs * cs * aqq;
        cov[p_idx][q_idx] = 0.0;
        cov[q_idx][p_idx] = 0.0;
        for row in &mut v {
            let vp = row[p_idx];
            let vq = row[q_idx];
            row[p_idx] = cs * vp - sn * vq;
            row[q_idx] = sn * vp + cs * vq;
        }
    }

    let mut spread = [cov[0][0], cov[1][1], cov[2][2]];
    spread.sort_by(f64::total_cmp);
    if spread[1] <= spread[2] * COLLINEAR_SPREAD_RATIO {
        return None;
    }

    let mut min_col = 0;
    if cov[1][1] < cov[min_col][min_col] {
        min_col = 1;
    }
    if cov[2][2] < cov[min_col][min_col] {
        min_col = 2;
    }
    let mut nx = v[0][min_col];
    let mut ny = v[1][min_col];
    let mut nz = v[2][min_col];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return None;
    }
    nx /= len;
    ny /= len;
    nz /= len;
    if nz < 0.0 || (nz == 0.0 && ny < 0.0) || (nz == 0.0 && ny == 0.0 && nx < 0.0) {
        nx = -nx;
        ny = -ny;
        nz = -nz;
    }
    Some((
        Point {
            x: c[0],
            y: c[1],
            z: c[2],
        },
        Point {
            x: nx,
            y: ny,
            z: nz,
        },
    ))
}
