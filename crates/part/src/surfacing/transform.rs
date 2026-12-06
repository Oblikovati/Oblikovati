// SPDX-License-Identifier: GPL-2.0-only
//! Object transforms about `ObjectPivot` for ADR-0044 NURBS curves, surfaces, and B-Rep bodies (#4249).

use super::ObjectPivot;
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepFaceModel, BrepSurfaceModel, BsplineCurve2dModel,
    BsplineCurveModel, BsplinePoint3, BsplineSurfaceModel,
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
            Self::RotateAxis { axis, angle_rad } => {
                require_finite3(axis, "rotate axis")?;
                if !angle_rad.is_finite() {
                    return Err(format!("rotate angle {angle_rad}: expected finite radians"));
                }
                vec3::normalize(axis, EPS)
                    .map(|_| ())
                    .ok_or_else(|| format!("rotate axis {axis:?}: must be non-zero"))
            }
            Self::UniformScale { factor } => {
                if !factor.is_finite() || factor.abs() <= EPS {
                    return Err(format!(
                        "uniform scale {factor}: expected finite non-zero factor"
                    ));
                }
                Ok(())
            }
            Self::NonProportionalScale { factors } => {
                require_finite3(factors, "non-proportional scale")?;
                if factors.iter().any(|f| f.abs() <= EPS) {
                    return Err(format!(
                        "non-proportional scale {factors:?}: all factors must be non-zero"
                    ));
                }
                Ok(())
            }
            Self::MirrorPlane { origin, normal } => {
                require_finite3(origin, "mirror plane origin")?;
                require_finite3(normal, "mirror plane normal")?;
                vec3::normalize(normal, EPS)
                    .map(|_| ())
                    .ok_or_else(|| format!("mirror plane normal {normal:?}: must be non-zero"))
            }
        }
    }

    /// Apply this transform to a single 3D point about `pivot`.
    /// Example: `SurfacingTransform::Translate { delta: [1.,0.,0.] }.apply_point(&ObjectPivot::default(), [0.;3])?`.
    pub fn apply_point(self, pivot: &ObjectPivot, point: [f64; 3]) -> Result<[f64; 3], String> {
        self.validate()?;
        require_finite3(point, "point")?;
        Ok(match self {
            Self::Translate { delta } => vec3::add(point, delta),
            Self::RotateAxis { axis, angle_rad } => {
                let unit = vec3::normalize(axis, EPS).unwrap_or([0.0, 0.0, 1.0]);
                let rel = vec3::sub(point, pivot.origin);
                vec3::add(pivot.origin, rodrigues_rotate(rel, unit, angle_rad))
            }
            Self::UniformScale { factor } => {
                let rel = vec3::sub(point, pivot.origin);
                vec3::add(pivot.origin, vec3::scale(rel, factor))
            }
            Self::NonProportionalScale { factors } => {
                let local = pivot.world_to_local(point);
                pivot.local_to_world([
                    local[0] * factors[0],
                    local[1] * factors[1],
                    local[2] * factors[2],
                ])
            }
            Self::MirrorPlane { origin, normal } => {
                let unit = vec3::normalize(normal, EPS).unwrap_or([0.0, 1.0, 0.0]);
                let signed = vec3::dot(vec3::sub(point, origin), unit);
                vec3::sub(point, vec3::scale(unit, 2.0 * signed))
            }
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
        if vertex.position.len() == 3 {
            let p = transform.apply_point(
                pivot,
                [vertex.position[0], vertex.position[1], vertex.position[2]],
            )?;
            vertex.position = p.to_vec();
        }
    }
    for edge in &mut out.edges {
        transform_brep_curve(&mut edge.curve, pivot, transform)?;
    }
    for face in &mut out.faces {
        transform_brep_face(face, pivot, transform)?;
    }
    Ok(out)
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
    if let Some(pts) = &mut curve.points {
        for chunk in pts.as_chunks_mut::<3>().0 {
            let p = transform.apply_point(pivot, *chunk)?;
            *chunk = p;
        }
    }
    if let Some(center) = &mut curve.center
        && center.len() == 3
    {
        let c = transform.apply_point(pivot, [center[0], center[1], center[2]])?;
        center.copy_from_slice(&c);
    }
    if let Some(normal) = &mut curve.normal
        && normal.len() == 3
    {
        let n = transform.apply_vector(pivot, [normal[0], normal[1], normal[2]])?;
        if let Some(unit) = vec3::normalize(n, EPS) {
            normal.copy_from_slice(&unit);
        }
    }
    if let Some(ref_dir) = &mut curve.ref_dir
        && ref_dir.len() == 3
    {
        let r = transform.apply_vector(pivot, [ref_dir[0], ref_dir[1], ref_dir[2]])?;
        if let Some(unit) = vec3::normalize(r, EPS) {
            ref_dir.copy_from_slice(&unit);
        }
    }
    if let SurfacingTransform::UniformScale { factor } = transform {
        curve.radius *= factor.abs();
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
            if let Some((u_min, u_max)) = u_bounds {
                remap_face_uv_for_reversed_u(face, u_min, u_max);
            }
            for lp in &mut face.loops {
                lp.uses.reverse();
                for edge_use in &mut lp.uses {
                    edge_use.opposed = !edge_use.opposed;
                }
            }
        }
        return Ok(());
    }
    transform_analytic_surface(&mut face.surface, pivot, transform)?;
    if transform.is_reflection() {
        face.param_reversed = !face.param_reversed;
    }
    Ok(())
}

fn transform_analytic_surface(
    surface: &mut BrepSurfaceModel,
    pivot: &ObjectPivot,
    transform: SurfacingTransform,
) -> Result<(), String> {
    if let Some(origin) = &mut surface.origin
        && origin.len() == 3
    {
        let o = transform.apply_point(pivot, [origin[0], origin[1], origin[2]])?;
        origin.copy_from_slice(&o);
    }
    for vec_field in [&mut surface.normal, &mut surface.axis] {
        if let Some(dir) = vec_field
            && dir.len() == 3
        {
            let v = transform.apply_vector(pivot, [dir[0], dir[1], dir[2]])?;
            if let Some(unit) = vec3::normalize(v, EPS) {
                dir.copy_from_slice(&unit);
            }
        }
    }
    if let SurfacingTransform::UniformScale { factor } = transform {
        let s = factor.abs();
        surface.radius *= s;
        surface.major_radius *= s;
        surface.minor_radius *= s;
    }
    Ok(())
}

fn reverse_bspline_surface_u(surf: &mut BsplineSurfaceModel) -> Result<(), String> {
    if surf.poles_u < 2 || surf.poles_v < 2 {
        return Err(format!(
            "reverse U: surface poles ({}, {}) must be >= 2x2",
            surf.poles_u, surf.poles_v
        ));
    }
    let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
    if surf.poles.len() != pu.saturating_mul(pv) {
        return Err(format!(
            "reverse U: pole count {} does not match {}x{}",
            surf.poles.len(),
            pu,
            pv
        ));
    }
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
    if let Some((u_min, u_max)) = knot_bounds(&surf.knots_u) {
        let sum = u_min + u_max;
        surf.knots_u = surf.knots_u.iter().rev().map(|&k| sum - k).collect();
    }
    Ok(())
}

fn remap_face_uv_for_reversed_u(face: &mut BrepFaceModel, u_min: f64, u_max: f64) {
    let sum = u_min + u_max;
    for lp in &mut face.loops {
        for edge_use in &mut lp.uses {
            if let Some(pc) = &mut edge_use.pcurve {
                remap_pcurve_u(pc, sum);
            }
        }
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
mod tests {
    use super::*;
    use crate::feature::non_parametric_base::BsplinePoint2;
    use std::f64::consts::FRAC_PI_2;

    fn p3(x: f64, y: f64, z: f64) -> BsplinePoint3 {
        BsplinePoint3 { x, y, z }
    }

    fn unit_patch() -> BsplineSurfaceModel {
        BsplineSurfaceModel {
            degree_u: 1,
            degree_v: 1,
            poles_u: 2,
            poles_v: 2,
            poles: vec![
                p3(0.0, 1.0, 0.0),
                p3(0.0, 3.0, 0.0),
                p3(2.0, 1.0, 0.0),
                p3(2.0, 3.0, 0.0),
            ],
            weights: Some(vec![1.0, 1.5, 2.0, 2.5]),
            knots_u: vec![0.0, 0.0, 1.0, 1.0],
            knots_v: vec![0.0, 0.0, 1.0, 1.0],
            periodic_u: false,
            periodic_v: false,
        }
    }

    #[test]
    fn translate_rotate_and_scale_about_pivot() {
        let mut pivot = ObjectPivot::at([1.0, 2.0, 0.0]);
        pivot.set_axes([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]).unwrap();

        let rot = SurfacingTransform::RotateAxis {
            axis: [0.0, 0.0, 1.0],
            angle_rad: FRAC_PI_2,
        };
        let p = rot.apply_point(&pivot, [2.0, 2.0, 0.0]).unwrap();
        assert!((p[0] - 1.0).abs() < 1e-12);
        assert!((p[1] - 3.0).abs() < 1e-12);

        // Local X is world +Y, local Y is world -X.
        let nps = SurfacingTransform::NonProportionalScale {
            factors: [3.0, 2.0, 1.0],
        };
        let scaled = nps.apply_point(&pivot, [1.0, 3.0, 0.0]).unwrap();
        assert!((scaled[0] - 1.0).abs() < 1e-12);
        assert!((scaled[1] - 5.0).abs() < 1e-12);
    }

    #[test]
    fn mirror_plane_reverses_u_poles_and_preserves_outward_normal() {
        let surf = unit_patch();
        let mirror = SurfacingTransform::MirrorPlane {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        };
        assert!(mirror.is_reflection());
        let mirrored = transform_bspline_surface(&surf, &ObjectPivot::default(), mirror).unwrap();
        // Original normal is +Z (dU = +X, dV = +Y). Mirrored across XZ should also have +Z normal!
        let p00 = [
            mirrored.poles[0].x,
            mirrored.poles[0].y,
            mirrored.poles[0].z,
        ];
        let p10 = [
            mirrored.poles[2].x,
            mirrored.poles[2].y,
            mirrored.poles[2].z,
        ];
        let p01 = [
            mirrored.poles[1].x,
            mirrored.poles[1].y,
            mirrored.poles[1].z,
        ];
        let n =
            vec3::normalize(vec3::cross(vec3::sub(p10, p00), vec3::sub(p01, p00)), EPS).unwrap();
        assert!((n[2] - 1.0).abs() < 1e-12, "expected +Z normal, got {n:?}");
        // Weights swapped along U alongside poles: [2.0, 2.5, 1.0, 1.5]
        assert_eq!(mirrored.weights.unwrap(), vec![2.0, 2.5, 1.0, 1.5]);
    }

    #[test]
    fn mirror_brep_body_remaps_cos_u_coordinates() {
        let body = BrepBodyModel {
            faces: vec![BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(unit_patch()),
                    ..Default::default()
                },
                curves_on_surface: vec![BsplineCurve2dModel {
                    degree: 1,
                    poles: vec![
                        BsplinePoint2 { x: 0.2, y: 0.3 },
                        BsplinePoint2 { x: 0.7, y: 0.8 },
                    ],
                    weights: None,
                    knots: vec![0.0, 0.0, 1.0, 1.0],
                    periodic: false,
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mirrored = transform_brep_body(
            &body,
            &ObjectPivot::default(),
            SurfacingTransform::MirrorPlane {
                origin: [0.0, 0.0, 0.0],
                normal: [0.0, 1.0, 0.0],
            },
        )
        .unwrap();
        let cos = &mirrored.faces[0].curves_on_surface[0];
        assert!((cos.poles[0].x - 0.8).abs() < 1e-12);
        assert!((cos.poles[1].x - 0.3).abs() < 1e-12);
    }
}
