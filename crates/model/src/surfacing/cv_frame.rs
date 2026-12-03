// SPDX-License-Identifier: GPL-2.0-only
//! Local hull tangent/normal/slide frames for NURBS CV manipulation (#4249).

use super::cv_edit::CvMoveMode;
use crate::feature::non_parametric_base::{BsplineCurveModel, BsplinePoint3, BsplineSurfaceModel};
use crate::vec3;

const FRAME_EPS: f64 = 1e-12;

pub(crate) fn surface_dims(surf: &BsplineSurfaceModel) -> Result<(usize, usize), String> {
    if surf.poles_u < 2 || surf.poles_v < 2 {
        return Err(format!(
            "surface poles ({}, {}): expected >= 2x2",
            surf.poles_u, surf.poles_v
        ));
    }
    let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
    if surf.poles.len() != pu.saturating_mul(pv) {
        return Err(format!(
            "surface pole count {}: expected {}",
            surf.poles.len(),
            pu * pv
        ));
    }
    Ok((pu, pv))
}

pub(crate) fn surface_pole_index(
    surf: &BsplineSurfaceModel,
    u: usize,
    v: usize,
) -> Result<usize, String> {
    let (pu, pv) = surface_dims(surf)?;
    if u >= pu || v >= pv {
        return Err(format!(
            "surface CV ({u}, {v}): out of bounds for {pu}x{pv} grid"
        ));
    }
    Ok(u * pv + v)
}

pub(crate) fn surface_cv_world_delta(
    surf: &BsplineSurfaceModel,
    u: usize,
    v: usize,
    mode: CvMoveMode,
    delta: [f64; 3],
) -> Result<[f64; 3], String> {
    let (pu, pv) = surface_dims(surf)?;
    match mode {
        CvMoveMode::Xyz => Ok(delta),
        CvMoveMode::Nuv => {
            let u_tan = hull_tangent_u(surf, pu, pv, u, v)?;
            let v_tan = hull_tangent_v(surf, pv, u, v)?;
            let normal = vec3::normalize(vec3::cross(u_tan, v_tan), FRAME_EPS)
                .ok_or_else(|| format!("surface CV ({u}, {v}): degenerate NUV normal"))?;
            Ok(vec3::add(
                vec3::scale(normal, delta[0]),
                vec3::add(vec3::scale(u_tan, delta[1]), vec3::scale(v_tan, delta[2])),
            ))
        }
        CvMoveMode::Slide => {
            let u_dir = slide_direction_u(surf, pu, pv, u, v, delta[0])?;
            let v_dir = slide_direction_v(surf, pv, u, v, delta[1])?;
            Ok(vec3::add(
                vec3::scale(u_dir, delta[0]),
                vec3::scale(v_dir, delta[1]),
            ))
        }
    }
}

pub(crate) fn curve_cv_world_delta(
    curve: &BsplineCurveModel,
    idx: usize,
    mode: CvMoveMode,
    delta: [f64; 3],
) -> Result<[f64; 3], String> {
    let n = curve.poles.len();
    if n < 2 {
        return Err(format!("curve pole count {n}: expected >= 2"));
    }
    match mode {
        CvMoveMode::Xyz => Ok(delta),
        CvMoveMode::Slide => {
            if delta[0] == 0.0 {
                return Ok([0.0; 3]);
            }
            let cur = to_arr(curve.poles[idx]);
            let raw = if delta[0] > 0.0 && idx + 1 < n {
                vec3::sub(to_arr(curve.poles[idx + 1]), cur)
            } else if delta[0] < 0.0 && idx > 0 {
                vec3::sub(cur, to_arr(curve.poles[idx - 1]))
            } else {
                vec3::sub(
                    to_arr(curve.poles[(idx + 1).min(n - 1)]),
                    to_arr(curve.poles[idx.saturating_sub(1)]),
                )
            };
            let dir = vec3::normalize(raw, FRAME_EPS)
                .ok_or_else(|| format!("curve CV {idx}: degenerate slide tangent"))?;
            Ok(vec3::scale(dir, delta[0]))
        }
        CvMoveMode::Nuv => {
            let a = to_arr(curve.poles[idx.saturating_sub(1)]);
            let b = to_arr(curve.poles[(idx + 1).min(n - 1)]);
            let u_tan = vec3::normalize(vec3::sub(b, a), FRAME_EPS)
                .ok_or_else(|| format!("curve CV {idx}: degenerate curve tangent"))?;
            let hint = if u_tan[2].abs() < 0.9 {
                [0.0, 0.0, 1.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let v_dir = vec3::normalize(vec3::cross(u_tan, hint), FRAME_EPS)
                .ok_or_else(|| format!("curve CV {idx}: degenerate binormal"))?;
            let n_dir = vec3::cross(v_dir, u_tan);
            Ok(vec3::add(
                vec3::scale(n_dir, delta[0]),
                vec3::add(vec3::scale(u_tan, delta[1]), vec3::scale(v_dir, delta[2])),
            ))
        }
    }
}

fn hull_tangent_u(
    surf: &BsplineSurfaceModel,
    pu: usize,
    pv: usize,
    u: usize,
    v: usize,
) -> Result<[f64; 3], String> {
    let a = to_arr(surf.poles[u.saturating_sub(1) * pv + v]);
    let b = to_arr(surf.poles[(u + 1).min(pu - 1) * pv + v]);
    vec3::normalize(vec3::sub(b, a), FRAME_EPS)
        .ok_or_else(|| format!("surface CV ({u}, {v}): degenerate U hull tangent"))
}

fn hull_tangent_v(
    surf: &BsplineSurfaceModel,
    pv: usize,
    u: usize,
    v: usize,
) -> Result<[f64; 3], String> {
    let a = to_arr(surf.poles[u * pv + v.saturating_sub(1)]);
    let b = to_arr(surf.poles[u * pv + (v + 1).min(pv - 1)]);
    vec3::normalize(vec3::sub(b, a), FRAME_EPS)
        .ok_or_else(|| format!("surface CV ({u}, {v}): degenerate V hull tangent"))
}

fn slide_direction_u(
    surf: &BsplineSurfaceModel,
    pu: usize,
    pv: usize,
    u: usize,
    v: usize,
    amount: f64,
) -> Result<[f64; 3], String> {
    if amount == 0.0 {
        return Ok([0.0; 3]);
    }
    let cur = to_arr(surf.poles[u * pv + v]);
    let raw = if amount > 0.0 && u + 1 < pu {
        vec3::sub(to_arr(surf.poles[(u + 1) * pv + v]), cur)
    } else if amount < 0.0 && u > 0 {
        vec3::sub(cur, to_arr(surf.poles[(u - 1) * pv + v]))
    } else {
        return hull_tangent_u(surf, pu, pv, u, v);
    };
    vec3::normalize(raw, FRAME_EPS)
        .ok_or_else(|| format!("surface CV ({u}, {v}): degenerate U slide leg"))
}

fn slide_direction_v(
    surf: &BsplineSurfaceModel,
    pv: usize,
    u: usize,
    v: usize,
    amount: f64,
) -> Result<[f64; 3], String> {
    if amount == 0.0 {
        return Ok([0.0; 3]);
    }
    let cur = to_arr(surf.poles[u * pv + v]);
    let raw = if amount > 0.0 && v + 1 < pv {
        vec3::sub(to_arr(surf.poles[u * pv + (v + 1)]), cur)
    } else if amount < 0.0 && v > 0 {
        vec3::sub(cur, to_arr(surf.poles[u * pv + (v - 1)]))
    } else {
        return hull_tangent_v(surf, pv, u, v);
    };
    vec3::normalize(raw, FRAME_EPS)
        .ok_or_else(|| format!("surface CV ({u}, {v}): degenerate V slide leg"))
}

pub(crate) fn to_arr(p: BsplinePoint3) -> [f64; 3] {
    [p.x, p.y, p.z]
}
