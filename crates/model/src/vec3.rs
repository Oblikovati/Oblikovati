// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler delegation; canonical 3D vector helpers live in `oblikovati-foundation`.
use oblikovati_foundation::Vec3;

pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::add(a, b)
}
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::sub(a, b)
}
pub fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    Vec3::scale(v, s)
}
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::dot(a, b)
}
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::cross(a, b)
}
pub fn norm_sq(v: [f64; 3]) -> f64 {
    Vec3::norm_sq(v)
}
pub fn norm(v: [f64; 3]) -> f64 {
    Vec3::norm(v)
}
pub fn normalize(v: [f64; 3], eps: f64) -> Option<[f64; 3]> {
    Vec3::normalize(v, eps)
}
pub fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::dist_sq(a, b)
}
pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::dist(a, b)
}
pub fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    Vec3::lerp(a, b, t)
}
