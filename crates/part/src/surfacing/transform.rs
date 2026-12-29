// SPDX-License-Identifier: GPL-2.0-only
//! Object transforms about `ObjectPivot` for ADR-0044 NURBS curves, surfaces, and B-Rep bodies (#4249).

use super::ObjectPivot;
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepFaceModel, BrepLoopModel, BrepSurfaceModel,
    BsplineCurve2dModel, BsplineCurveModel, BsplinePoint3, BsplineSurfaceModel,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const EPS: f64 = 1e-12;

/// Rigid, scaling, or reflection transform evaluated relative to an `ObjectPivot`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingTransform {
    /// World-space translation `[dx, dy, dz]` in database units (cm).
    Translate { delta: [f64; 3] },
    /// Right-handed rotation by `angle_rad` around `axis` passing through `pivot.origin`.
    RotateAxis { axis: [f64; 3], angle_rad: f64 },
    /// Isotropic scaling about `pivot.origin`. Negative factors perform a central inversion (reflection).
    UniformScale { factor: f64 },
    /// Anisotropic scaling along `pivot`'s local `(x_axis, y_axis, z_axis)` about `pivot.origin`.
    NonProportionalScale { factors: [f64; 3] },
    /// Planar reflection across the plane `(origin, normal)`.
    MirrorPlane { origin: [f64; 3], normal: [f64; 3] },
}

impl SurfacingTransform {
    /// Return `true` when this transform has a negative linear determinant (orientation-reversing).
    /// Example: `SurfacingTransform::MirrorPlane { origin: [0.;3], normal: [0.,1.,0.] }.is_reflection()`.
    pub fn is_reflection(self) -> bool {
        match self {
            Self::Translate { .. } | Self::RotateAxis { .. } => false,
            Self::UniformScale { factor } => factor < 0.0,
            Self::NonProportionalScale { factors } => factors[0] * factors[1] * factors[2] < 0.0,
            Self::MirrorPlane { .. } => true,
        }
    }

    /// Validate transform parameters before applying them to geometry.
    pub fn validate(self) -> Result<(), String> {
        match self {
            Self::Translate { delta } => require_finite3(delta, "translate delta"),
            Self::RotateAxis { axis, angle_rad } => validate_rotate(axis, angle_rad),
            Self::UniformScale { factor } => validate_uniform_scale(factor),
            Self::NonProportionalScale { factors } => validate_non_prop_scale(factors),
            Self::MirrorPlane { origin, normal } => validate_mirror_plane(origin, normal),
        }
    }

    /// Apply this transform to a single 3D point about `pivot`.
    /// Example: `SurfacingTransform::Translate { delta: [1.,0.,0.] }.apply_point(&ObjectPivot::default(), [0.;3])?`.
    pub fn apply_point(self, pivot: &ObjectPivot, point: [f64; 3]) -> Result<[f64; 3], String> {
        self.validate()?;
        require_finite3(point, "point")?;
        Ok(match self {
            Self::Translate { delta } => vec3::add(point, delta),
            Self::RotateAxis { axis, angle_rad } => apply_rotate(pivot, point, axis, angle_rad),
            Self::UniformScale { factor } => vec3::add(
                pivot.origin,
                vec3::scale(vec3::sub(point, pivot.origin), factor),
            ),
            Self::NonProportionalScale { factors } => apply_non_prop_scale(pivot, point, factors),
            Self::MirrorPlane { origin, normal } => apply_mirror_plane(point, origin, normal),
        })
    }

    /// Apply the linear part of this transform to a 3D direction vector (not renormalized).
    pub fn apply_vector(self, pivot: &ObjectPivot, vector: [f64; 3]) -> Result<[f64; 3], String> {
        let p0 = self.apply_point(pivot, pivot.origin)?;
        let p1 = self.apply_point(pivot, vec3::add(pivot.origin, vector))?;
        Ok(vec3::sub(p1, p0))
    }
}

/// Transform a 3D NURBS curve about `pivot`, preserving degree, weights, knots, and periodicity.
/// Example: `transform_bspline_curve(&curve, &ObjectPivot::default(), SurfacingTransform::UniformScale { factor: 2.0 })?`.
pub fn transform_bspline_curve(
    curve: &BsplineCurveModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<BsplineCurveModel, String> {
    transform.validate()?;
    let mut out = curve.clone();
    for pole in &mut out.poles {
        let p = transform.apply_point(pivot, [pole.x, pole.y, pole.z])?;
        *pole = BsplinePoint3 {
            x: p[0],
            y: p[1],
            z: p[2],
        };
    }
    Ok(out)
}

/// Transform a NURBS surface about `pivot`. For reflections (`det < 0`), reverses U parameterization
/// so the surface's natural normal `dS/du x dS/dv` remains valid and outward-consistent.
/// Example: `transform_bspline_surface(&surf, &ObjectPivot::default(), SurfacingTransform::MirrorPlane { origin: [0.;3], normal: [0.,1.,0.] })?`.
pub fn transform_bspline_surface(
    surface: &BsplineSurfaceModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<BsplineSurfaceModel, String> {
    transform.validate()?;
    let mut out = surface.clone();
    for pole in &mut out.poles {
        let p = transform.apply_point(pivot, [pole.x, pole.y, pole.z])?;
        *pole = BsplinePoint3 {
            x: p[0],
            y: p[1],
            z: p[2],
        };
    }
    if transform.is_reflection() {
        reverse_bspline_surface_u(&mut out)?;
    }
    Ok(out)
}

/// Transform an entire ADR-0044 `BrepBodyModel` about `pivot`, handling negative-determinant reflections cleanly.
/// Example: `transform_brep_body(&body, &pivot, SurfacingTransform::RotateAxis { axis: [0.,0.,1.], angle_rad: 1.57 })?`.
pub fn transform_brep_body(
    body: &BrepBodyModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<BrepBodyModel, String> {
    transform.validate()?;
    let mut out = body.clone();
    for vertex in &mut out.vertices {
        transform_vec3_slice(&mut vertex.position, pivot, transform)?;
    }
    for edge in &mut out.edges {
        transform_brep_curve(&mut edge.curve, pivot, transform)?;
    }
    for face in &mut out.faces {
        transform_brep_face(face, pivot, transform)?;
    }
    Ok(out)
}

fn transform_vec3_slice(
    coords: &mut [f64],
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if coords.len() == 3 {
        let p = transform.apply_point(pivot, [coords[0], coords[1], coords[2]])?;
        coords.copy_from_slice(&p);
    }
    Ok(())
}

fn transform_unit_dir_slice(
    coords: &mut [f64],
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if coords.len() == 3 {
        let v = transform.apply_vector(pivot, [coords[0], coords[1], coords[2]])?;
        if let Some(unit) = vec3::normalize(v, EPS) {
            coords.copy_from_slice(&unit);
        }
    }
    Ok(())
}

fn transform_brep_curve(
    curve: &mut BrepCurveModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if let Some(bs) = &curve.bspline {
        curve.bspline = Some(transform_bspline_curve(bs, pivot, transform)?);
        return Ok(());
    }
    transform_curve_points(curve.points.as_deref_mut(), pivot, transform)?;
    transform_curve_frame(curve, pivot, transform)?;
    if let SurfacingTransform::UniformScale { factor } = transform {
        curve.radius *= factor.abs();
    }
    Ok(())
}

fn transform_curve_frame(
    curve: &mut BrepCurveModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if let Some(center) = &mut curve.center {
        transform_vec3_slice(center, pivot, transform)?;
    }
    for dir in [&mut curve.normal, &mut curve.ref_dir]
        .into_iter()
        .flatten()
    {
        transform_unit_dir_slice(dir, pivot, transform)?;
    }
    Ok(())
}

fn transform_curve_points(
    points: Option<&mut [f64]>,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if let Some(pts) = points {
        for chunk in pts.as_chunks_mut::<3>().0 {
            *chunk = transform.apply_point(pivot, *chunk)?;
        }
    }
    Ok(())
}

fn transform_brep_face(
    face: &mut BrepFaceModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if let Some(bs) = &face.surface.bspline {
        let u_bounds = knot_bounds(&bs.knots_u);
        face.surface.bspline = Some(transform_bspline_surface(bs, pivot, transform)?);
        if transform.is_reflection() {
            reflect_bspline_face_trims(face, u_bounds);
        }
        return Ok(());
    }
    transform_analytic_surface(&mut face.surface, pivot, transform)?;
    if transform.is_reflection() {
        face.param_reversed = !face.param_reversed;
    }
    Ok(())
}

fn reflect_bspline_face_trims(face: &mut BrepFaceModel, u_bounds: Option<(f64, f64)>) {
    if let Some((u_min, u_max)) = u_bounds {
        remap_face_uv_for_reversed_u(face, u_min, u_max);
    }
    for lp in all_trim_loops(face) {
        lp.uses.reverse();
        for edge_use in &mut lp.uses {
            edge_use.opposed = !edge_use.opposed;
        }
    }
}

/// The loops of the face and of its trim stages: an untrim uses the stages on the same surface.
fn all_trim_loops(face: &mut BrepFaceModel) -> impl Iterator<Item = &mut BrepLoopModel> {
    let stages = face.trim_stages.iter_mut();
    let earlier = stages.flat_map(|stage| &mut stage.loops);
    face.loops.iter_mut().chain(earlier)
}

fn validate_rotate(axis: [f64; 3], angle_rad: f64) -> Result<(), String> {
    require_finite3(axis, "rotate axis")?;
    if !angle_rad.is_finite() {
        return Err(format!("rotate angle {angle_rad}: expected finite radians"));
    }
    vec3::normalize(axis, EPS)
        .map(|_| ())
        .ok_or_else(|| format!("rotate axis {axis:?}: must be non-zero"))
}

fn validate_uniform_scale(factor: f64) -> Result<(), String> {
    if !factor.is_finite() || factor.abs() <= EPS {
        return Err(format!(
            "uniform scale {factor}: expected finite non-zero factor"
        ));
    }
    Ok(())
}

fn validate_non_prop_scale(factors: [f64; 3]) -> Result<(), String> {
    require_finite3(factors, "non-proportional scale")?;
    if factors.iter().any(|f| f.abs() <= EPS) {
        return Err(format!(
            "non-proportional scale {factors:?}: all factors must be non-zero"
        ));
    }
    Ok(())
}

fn validate_mirror_plane(origin: [f64; 3], normal: [f64; 3]) -> Result<(), String> {
    require_finite3(origin, "mirror plane origin")?;
    require_finite3(normal, "mirror plane normal")?;
    vec3::normalize(normal, EPS)
        .map(|_| ())
        .ok_or_else(|| format!("mirror plane normal {normal:?}: must be non-zero"))
}

fn apply_rotate(pivot: &ObjectPivot, point: [f64; 3], axis: [f64; 3], angle_rad: f64) -> [f64; 3] {
    let unit = vec3::normalize(axis, EPS).unwrap_or([0.0, 0.0, 1.0]);
    let rel = vec3::sub(point, pivot.origin);
    vec3::add(pivot.origin, rodrigues_rotate(rel, unit, angle_rad))
}

fn apply_non_prop_scale(pivot: &ObjectPivot, point: [f64; 3], factors: [f64; 3]) -> [f64; 3] {
    let local = pivot.world_to_local(point);
    pivot.local_to_world([
        local[0] * factors[0],
        local[1] * factors[1],
        local[2] * factors[2],
    ])
}

fn apply_mirror_plane(point: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let unit = vec3::normalize(normal, EPS).unwrap_or([0.0, 1.0, 0.0]);
    let signed = vec3::dot(vec3::sub(point, origin), unit);
    vec3::sub(point, vec3::scale(unit, 2.0 * signed))
}

fn transform_analytic_surface(
    surface: &mut BrepSurfaceModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if let Some(origin) = &mut surface.origin {
        transform_vec3_slice(origin, pivot, transform)?;
    }
    for dir in [&mut surface.normal, &mut surface.axis]
        .into_iter()
        .flatten()
    {
        transform_unit_dir_slice(dir, pivot, transform)?;
    }
    if let SurfacingTransform::UniformScale { factor } = transform {
        scale_surface_radii(surface, factor.abs());
    }
    Ok(())
}

fn scale_surface_radii(surface: &mut BrepSurfaceModel, s: f64) {
    surface.radius *= s;
    surface.major_radius *= s;
    surface.minor_radius *= s;
}

fn reverse_bspline_surface_u(surf: &mut BsplineSurfaceModel) -> Result<(), String> {
    let (pu, pv) = validate_bspline_grid_dims(surf)?;
    swap_surface_u_rows(surf, pu, pv);
    if let Some((u_min, u_max)) = knot_bounds(&surf.knots_u) {
        let sum = u_min + u_max;
        surf.knots_u = surf.knots_u.iter().rev().map(|&k| sum - k).collect();
    }
    Ok(())
}

fn validate_bspline_grid_dims(surf: &BsplineSurfaceModel) -> Result<(usize, usize), String> {
    if surf.poles_u < 2 || surf.poles_v < 2 {
        return Err(format!(
            "reverse U: surface poles ({}, {}) must be >= 2x2",
            surf.poles_u, surf.poles_v
        ));
    }
    let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
    if surf.poles.len() != pu.saturating_mul(pv) {
        return Err(format!(
            "reverse U: pole count {} does not match {pu}x{pv}",
            surf.poles.len()
        ));
    }
    Ok((pu, pv))
}

fn swap_surface_u_rows(surf: &mut BsplineSurfaceModel, pu: usize, pv: usize) {
    for u in 0..(pu / 2) {
        let opp = pu - 1 - u;
        for v in 0..pv {
            surf.poles.swap(u * pv + v, opp * pv + v);
            if let Some(w) = &mut surf.weights
                && w.len() == surf.poles.len()
            {
                w.swap(u * pv + v, opp * pv + v);
            }
        }
    }
}

fn remap_face_uv_for_reversed_u(face: &mut BrepFaceModel, u_min: f64, u_max: f64) {
    let sum = u_min + u_max;
    let uses = all_trim_loops(face).flat_map(|lp| &mut lp.uses);
    for pcurve in uses.filter_map(|edge_use| edge_use.pcurve.as_mut()) {
        remap_pcurve_u(pcurve, sum);
    }
    for cos in &mut face.curves_on_surface {
        remap_pcurve_u(cos, sum);
    }
}

fn remap_pcurve_u(pc: &mut BsplineCurve2dModel, u_sum: f64) {
    for pole in &mut pc.poles {
        pole.x = u_sum - pole.x;
    }
}

fn knot_bounds(knots: &[f64]) -> Option<(f64, f64)> {
    let first = *knots.first()?;
    let last = *knots.last()?;
    (first.is_finite() && last.is_finite()).then_some((first, last))
}

fn rodrigues_rotate(v: [f64; 3], unit_axis: [f64; 3], angle_rad: f64) -> [f64; 3] {
    let (sin_a, cos_a) = angle_rad.sin_cos();
    let k_cross_v = vec3::cross(unit_axis, v);
    let k_dot_v = vec3::dot(unit_axis, v);
    vec3::add(
        vec3::scale(v, cos_a),
        vec3::add(
            vec3::scale(k_cross_v, sin_a),
            vec3::scale(unit_axis, k_dot_v * (1.0 - cos_a)),
        ),
    )
}

fn require_finite3(v: [f64; 3], label: &str) -> Result<(), String> {
    if v.iter().any(|c| !c.is_finite()) {
        return Err(format!("{label} {v:?}: expected finite coordinates"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "transform_tests.rs"]
mod tests;
