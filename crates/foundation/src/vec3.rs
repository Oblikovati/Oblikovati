// SPDX-License-Identifier: GPL-2.0-only
//! Pure 3D Euclidean vector helpers shared across the domain and host crates.

/// Pure 3D Euclidean vector operations.
///
/// ```
/// use oblikovati_foundation::Vec3;
/// assert_eq!(Vec3::cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
/// ```
pub struct Vec3;

impl Vec3 {
    /// Component-wise vector addition; example: `Vec3::add([1.0, 0.0, 0.0], [0.0, 2.0, 0.0])`.
    pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }

    /// Component-wise vector subtraction; example: `Vec3::sub([1.0, 2.0, 3.0], [1.0, 0.0, 0.0])`.
    pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    /// Scalar multiplication; example: `Vec3::scale([1.0, 2.0, 3.0], 0.5)`.
    pub fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
        [v[0] * s, v[1] * s, v[2] * s]
    }

    /// 3D dot product; example: `Vec3::dot([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])`.
    pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    /// 3D cross product; example: `Vec3::cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])`.
    pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    /// Squared Euclidean length; example: `Vec3::norm_sq([3.0, 4.0, 0.0])`.
    pub fn norm_sq(v: [f64; 3]) -> f64 {
        Self::dot(v, v)
    }

    /// Euclidean length; example: `Vec3::norm([3.0, 4.0, 0.0])`.
    pub fn norm(v: [f64; 3]) -> f64 {
        Self::dot(v, v).sqrt()
    }

    /// Normalize a 3D vector, returning `None` when its length is `<= eps`.
    /// Example: `Vec3::normalize([3.0, 4.0, 0.0], 1e-12)`.
    pub fn normalize(v: [f64; 3], eps: f64) -> Option<[f64; 3]> {
        let len = Self::norm(v);
        (len > eps).then(|| Self::scale(v, 1.0 / len))
    }

    /// Squared Euclidean distance between two 3D points; example: `Vec3::dist_sq([0.0; 3], [1.0, 0.0, 0.0])`.
    pub fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
        Self::norm_sq(Self::sub(a, b))
    }

    /// Euclidean distance between two 3D points; example: `Vec3::dist([0.0; 3], [3.0, 4.0, 0.0])`.
    pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
        Self::norm(Self::sub(a, b))
    }

    /// Linear interpolation between two 3D points; example: `Vec3::lerp([0.0; 3], [2.0, 0.0, 0.0], 0.5)`.
    pub fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    }
}
