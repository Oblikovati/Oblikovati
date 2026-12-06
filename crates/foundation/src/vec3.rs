// SPDX-License-Identifier: GPL-2.0-only
//! Pure 3D Euclidean vector helpers shared across model, kernel adapter, and automation crates.

/// Component-wise vector addition; example: `vec3::add([1.0, 0.0, 0.0], [0.0, 2.0, 0.0])`.
pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Component-wise vector subtraction; example: `vec3::sub([1.0, 2.0, 3.0], [1.0, 0.0, 0.0])`.
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Scalar multiplication; example: `vec3::scale([1.0, 2.0, 3.0], 0.5)`.
pub fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

/// 3D dot product; example: `vec3::dot([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])`.
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 3D cross product; example: `vec3::cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])`.
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Squared Euclidean length; example: `vec3::norm_sq([3.0, 4.0, 0.0])`.
pub fn norm_sq(v: [f64; 3]) -> f64 {
    dot(v, v)
}

/// Euclidean length; example: `vec3::norm([3.0, 4.0, 0.0])`.
pub fn norm(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

/// Normalize a 3D vector, returning `None` when its length is `<= eps`.
/// Example: `vec3::normalize([3.0, 4.0, 0.0], 1e-12)`.
pub fn normalize(v: [f64; 3], eps: f64) -> Option<[f64; 3]> {
    let len = norm(v);
    (len > eps).then(|| scale(v, 1.0 / len))
}

/// Squared Euclidean distance between two 3D points; example: `vec3::dist_sq([0.0; 3], [1.0, 0.0, 0.0])`.
pub fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    norm_sq(sub(a, b))
}

/// Euclidean distance between two 3D points; example: `vec3::dist([0.0; 3], [3.0, 4.0, 0.0])`.
pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    norm(sub(a, b))
}

/// Pure 3D Euclidean vector operations facade.
pub struct Vec3;

impl Vec3 {
    pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        add(a, b)
    }
    pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        sub(a, b)
    }
    pub fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
        scale(v, s)
    }
    pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        dot(a, b)
    }
    pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        cross(a, b)
    }
    pub fn norm_sq(v: [f64; 3]) -> f64 {
        norm_sq(v)
    }
    pub fn norm(v: [f64; 3]) -> f64 {
        norm(v)
    }
    pub fn normalize(v: [f64; 3], eps: f64) -> Option<[f64; 3]> {
        normalize(v, eps)
    }
    pub fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
        dist_sq(a, b)
    }
    pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
        dist(a, b)
    }
    pub fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
        lerp(a, b, t)
    }
}

/// Linear interpolation between two 3D points; example: `vec3::lerp([0.0; 3], [2.0, 0.0, 0.0], 0.5)`.
pub fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
