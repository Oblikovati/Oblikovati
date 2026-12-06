// SPDX-License-Identifier: GPL-2.0-only
//! Internal vector and direction helpers bridging moved Part domain modules to `oblikovati-foundation::Vec3`.

pub(crate) use oblikovati_foundation::Vec3;

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::dot(a, b)
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::cross(a, b)
}

pub(crate) fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::add(a, b)
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    Vec3::sub(a, b)
}

pub(crate) fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    Vec3::scale(v, s)
}

pub(crate) fn norm_sq(v: [f64; 3]) -> f64 {
    Vec3::norm_sq(v)
}

pub(crate) fn norm(v: [f64; 3]) -> f64 {
    Vec3::norm(v)
}

pub(crate) fn normalize(v: [f64; 3], eps: f64) -> Option<[f64; 3]> {
    Vec3::normalize(v, eps)
}

pub(crate) fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::dist_sq(a, b)
}

pub(crate) fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    Vec3::dist(a, b)
}

pub(crate) fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    Vec3::lerp(a, b, t)
}

pub(crate) fn normalize_direction(v: [f64; 3]) -> Result<[f64; 3], oblikovati_sketch::SketchError> {
    if !v.iter().all(|c| c.is_finite()) {
        return Err(oblikovati_sketch::SketchError::Definition(format!(
            "direction {v:?}: expected finite components"
        )));
    }
    let len = norm(v);
    if len <= crate::tolerances::SINGULARITY_TOL {
        return Err(oblikovati_sketch::SketchError::Definition(format!(
            "direction {v:?}: expected nonzero length"
        )));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

pub(crate) fn require_unit(
    v: [f64; 3],
    tol: f64,
) -> Result<[f64; 3], oblikovati_sketch::SketchError> {
    if !v.iter().all(|c| c.is_finite()) {
        return Err(oblikovati_sketch::SketchError::Definition(format!(
            "unit direction {v:?}: expected finite components"
        )));
    }
    let len = norm(v);
    if (len - 1.0).abs() > tol {
        return Err(oblikovati_sketch::SketchError::Definition(format!(
            "unit direction {v:?} (length {len}): expected unit vector within {tol}"
        )));
    }
    Ok(v)
}

pub(crate) fn point_difference(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    sub(a, b)
}

pub(crate) fn same_components(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter()
        .zip(b)
        .all(|(left, right)| left.to_bits() == right.to_bits())
}
