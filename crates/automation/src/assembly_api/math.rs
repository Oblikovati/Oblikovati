// SPDX-License-Identifier: GPL-2.0-only
//! Pure 4x4 row-major transform helpers for `assembly_api`.

use oblikovati_api::{Error, types::Matrix};

pub(super) fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

pub(super) fn matrix_or_identity(matrix: &Matrix) -> Matrix {
    if matrix.cells == [0.0; 16] {
        identity_matrix()
    } else {
        *matrix
    }
}

pub(super) fn normalize_vec3(v: [f64; 3], method: &str, label: &str) -> Result<[f64; 3], Error> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return Err(Error(format!("{method}: {label} {v:?} is not a direction")));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

pub(super) fn mul_mat4(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[r * 4 + c] = a[r * 4] * b[c]
                + a[r * 4 + 1] * b[4 + c]
                + a[r * 4 + 2] * b[8 + c]
                + a[r * 4 + 3] * b[12 + c];
        }
    }
    out
}

pub(super) fn translation_mat4(dx: f64, dy: f64, dz: f64) -> [f64; 16] {
    [
        1.0, 0.0, 0.0, dx, 0.0, 1.0, 0.0, dy, 0.0, 0.0, 1.0, dz, 0.0, 0.0, 0.0, 1.0,
    ]
}

pub(super) fn reflection_mat4(origin: [f64; 3], n: [f64; 3]) -> [f64; 16] {
    let d = n[0] * origin[0] + n[1] * origin[1] + n[2] * origin[2];
    [
        1.0 - 2.0 * n[0] * n[0],
        -2.0 * n[0] * n[1],
        -2.0 * n[0] * n[2],
        2.0 * n[0] * d,
        -2.0 * n[1] * n[0],
        1.0 - 2.0 * n[1] * n[1],
        -2.0 * n[1] * n[2],
        2.0 * n[1] * d,
        -2.0 * n[2] * n[0],
        -2.0 * n[2] * n[1],
        1.0 - 2.0 * n[2] * n[2],
        2.0 * n[2] * d,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

pub(super) fn rotation_about_axis_mat4(origin: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 16] {
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    let [x, y, z] = axis;
    let rot = [
        t * x * x + c,
        t * x * y - s * z,
        t * x * z + s * y,
        0.0,
        t * x * y + s * z,
        t * y * y + c,
        t * y * z - s * x,
        0.0,
        t * x * z - s * y,
        t * y * z + s * x,
        t * z * z + c,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ];
    let to_origin = translation_mat4(-origin[0], -origin[1], -origin[2]);
    let from_origin = translation_mat4(origin[0], origin[1], origin[2]);
    mul_mat4(&from_origin, &mul_mat4(&rot, &to_origin))
}
