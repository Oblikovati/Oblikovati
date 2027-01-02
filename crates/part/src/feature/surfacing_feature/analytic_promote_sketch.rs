// SPDX-License-Identifier: GPL-2.0-only
//! Sketch-based analytic-to-NURBS face promotion (`SketchPrism`, `SketchRevolve`, `SketchLoft`,
//! `SketchSweep`) and curve extrusion / planar cap helpers.

use super::sketch_curves::{
    exact_rational_circle_3d, extract_sketch2d_entity_curve, extract_spatial_sketch_curves,
};
use crate::feature::{
    sketch_loft::SketchLoftDefinition,
    sketch_prism::{SketchPrismDefinition, SketchPrismDirection},
    sketch_revolve::{SketchRevolveDefinition, SketchRevolveDirection},
    sketch_sweep::{ResolvedSweepPath, SketchSweepDefinition},
};
use crate::history::DocumentSnapshot;
use crate::sketch::SketchPlane;
use crate::surfacing::{
    NurbsCurve3D,
    curve_tools::reverse_curve,
    primary_surfaces::{
        NurbsSurfacePatch, primitive_plane, rail_surface, revolve_nurbs_surface, skin_surface,
    },
};
use crate::vec3;
use std::f64::consts::TAU;

pub(super) fn promote_sketch_prism_face(
    snapshot: &DocumentSnapshot,
    def: &SketchPrismDefinition,
    face_index: usize,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let (placed, plane) = resolve_prism_sketch_plane(snapshot, def, name)?;
    let disp_3d = prism_displacement_3d(snapshot, def, plane);
    let side_curves = prism_side_curves(def, placed.geometry(), plane, disp_3d)?;
    if side_curves.is_empty() {
        return Err(format!("prism {name:?}: profile has no outer curves"));
    }
    if let Some(curve) = side_curves.get(face_index) {
        return extrude_curve_to_nurbs_patch(curve, disp_3d);
    }
    promote_prism_cap(name, face_index, &side_curves, plane, disp_3d)
}

fn resolve_prism_sketch_plane<'a>(
    snapshot: &'a DocumentSnapshot,
    def: &SketchPrismDefinition,
    name: &str,
) -> Result<(&'a crate::document_sketch::PlacedSketch, SketchPlane), String> {
    let eval = eval_datums_opt(snapshot);
    let placed = snapshot
        .sketches
        .get(def.sketch())
        .map_err(|e| format!("prism {name:?}: {e}"))?;
    let res = eval
        .as_ref()
        .map(|e| e as &dyn crate::document_sketch::SketchPlaneResolver);
    let plane = placed
        .plane(res)
        .map_err(|e| format!("prism {name:?} plane: {e}"))?;
    Ok((placed, plane))
}

fn eval_datums_opt(
    snapshot: &DocumentSnapshot,
) -> Option<crate::feature::work_geometry::WorkGeometryEvaluation> {
    snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok()
}

fn prism_displacement_3d(
    snapshot: &DocumentSnapshot,
    def: &SketchPrismDefinition,
    plane: SketchPlane,
) -> [f64; 3] {
    let disp_local = match def.resolve(snapshot) {
        Ok(r) => r.displacement,
        Err(_) => fallback_prism_displacement(snapshot, def),
    };
    let (rec, n) = (plane.recipe(), plane.normal());
    let xy = vec3::add(
        vec3::scale(rec.x_axis, disp_local[0]),
        vec3::scale(rec.y_axis, disp_local[1]),
    );
    vec3::add(xy, vec3::scale(n, disp_local[2]))
}

fn fallback_prism_displacement(
    snapshot: &DocumentSnapshot,
    def: &SketchPrismDefinition,
) -> [f64; 3] {
    let recipe = def.recipe();
    let resolve = |i: usize, default: f64| {
        recipe.displacement[i]
            .resolve(&snapshot.parameters)
            .unwrap_or(default)
    };
    let (dx, dy, dz) = (resolve(0, 0.0), resolve(1, 0.0), resolve(2, 1.0));
    [dx, dy, if recipe.reversed_normal { -dz } else { dz }]
}

fn prism_side_curves(
    def: &SketchPrismDefinition,
    geom: &crate::sketch::Sketch2D,
    plane: SketchPlane,
    disp_3d: [f64; 3],
) -> Result<Vec<NurbsCurve3D>, String> {
    let shift = match def.direction() {
        SketchPrismDirection::Symmetric => vec3::scale(disp_3d, -0.5),
        _ => [0.0; 3],
    };
    let shift = (vec3::norm(shift) > crate::tolerances::SINGULARITY_TOL).then_some(shift);
    def.selection()
        .outer
        .iter()
        .map(|dc| prism_one_side_curve(geom, plane, dc.curve, dc.reversed, shift))
        .collect()
}

fn prism_one_side_curve(
    geom: &crate::sketch::Sketch2D,
    plane: SketchPlane,
    curve_id: crate::sketch::SketchEntityId,
    reversed: bool,
    shift: Option<[f64; 3]>,
) -> Result<NurbsCurve3D, String> {
    let mut c = extract_sketch2d_entity_curve(geom, plane, curve_id)?;
    if reversed {
        c = reverse_curve(&c);
    }
    Ok(shift.map_or(c.clone(), |s| shift_curve(&c, s)))
}

fn promote_prism_cap(
    name: &str,
    face_index: usize,
    side_curves: &[NurbsCurve3D],
    plane: SketchPlane,
    disp_3d: [f64; 3],
) -> Result<NurbsSurfacePatch, String> {
    let cap_idx = face_index - side_curves.len();
    if cap_idx <= 1 {
        let shift = if cap_idx == 0 { [0.0; 3] } else { disp_3d };
        return planar_cap_patch(side_curves, plane, shift);
    }
    Err(format!(
        "prism {name:?}: face_index {face_index} out of range 0..{}",
        side_curves.len() + 2
    ))
}

pub(super) fn promote_sketch_revolve_face(
    snapshot: &DocumentSnapshot,
    def: &SketchRevolveDefinition,
    face_index: usize,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .unwrap_or_default();
    let resolved = def
        .resolve_with_datums(snapshot, &eval)
        .or_else(|_| def.resolve(snapshot))
        .map_err(|e| format!("revolve {name:?}: {e}"))?;
    let (a0, axis_dir, angle) = revolve_axis_and_angle(&resolved, name)?;
    let curve = revolve_profile_curve(&resolved, face_index, name)?;
    revolve_nurbs_surface(&curve, a0, axis_dir, angle).map_err(|e| e.to_string())
}

fn revolve_axis_and_angle(
    resolved: &crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    name: &str,
) -> Result<([f64; 3], [f64; 3], f64), String> {
    let rec = resolved.sketch.plane.recipe();
    let to_3d = |p: [f64; 2]| {
        let xy = vec3::add(vec3::scale(rec.x_axis, p[0]), vec3::scale(rec.y_axis, p[1]));
        vec3::add(rec.origin, xy)
    };
    let (a0, a1) = (to_3d(resolved.axis[0]), to_3d(resolved.axis[1]));
    let dir = vec3::normalize(vec3::sub(a1, a0), crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| format!("revolve {name:?}: degenerate axis"))?;
    let (dir, angle) = match (resolved.full, resolved.direction) {
        (true, _) => (dir, TAU),
        (false, SketchRevolveDirection::Negative) => (vec3::scale(dir, -1.0), resolved.angle),
        (false, _) => (dir, resolved.angle),
    };
    Ok((a0, dir, angle))
}

fn revolve_profile_curve(
    resolved: &crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    face_index: usize,
    name: &str,
) -> Result<NurbsCurve3D, String> {
    let outer = &resolved.selection.outer;
    let dc = outer.get(face_index).ok_or_else(|| {
        format!(
            "revolve {name:?}: face_index {face_index} out of range 0..{}",
            outer.len()
        )
    })?;
    let geom = resolved.sketch.sketch.geometry();
    let mut curve = extract_sketch2d_entity_curve(geom, resolved.sketch.plane, dc.curve)?;
    if dc.reversed {
        curve = reverse_curve(&curve);
    }
    Ok(curve)
}

pub(super) fn promote_sketch_loft_face(
    snapshot: &DocumentSnapshot,
    def: &SketchLoftDefinition,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .unwrap_or_default();
    let resolved = def
        .resolve(snapshot, &eval)
        .map_err(|e| format!("loft {name:?}: {e}"))?;
    let sections: Vec<_> = resolved
        .sections
        .iter()
        .map(|s| exact_rational_circle_3d(s.center, s.normal, s.x_direction, s.radius))
        .collect::<Result<_, _>>()?;
    skin_surface(&sections).map_err(|e| e.to_string())
}

pub(super) fn promote_sketch_sweep_face(
    snapshot: &DocumentSnapshot,
    def: &SketchSweepDefinition,
    face_index: usize,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .unwrap_or_default();
    let resolved = def
        .resolve(snapshot, &eval)
        .map_err(|e| format!("sweep {name:?}: {e}"))?;
    let profile = sweep_profile_curve(&resolved, face_index, name)?;
    let path_curve = sweep_path_curve(&resolved, name)?;
    rail_surface(&profile, &path_curve, None).map_err(|e| e.to_string())
}

fn sweep_profile_curve(
    resolved: &crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
    face_index: usize,
    name: &str,
) -> Result<NurbsCurve3D, String> {
    let outer = &resolved.boundary.outer;
    let dc = outer.get(face_index).ok_or_else(|| {
        format!(
            "sweep {name:?}: face_index {face_index} out of range 0..{}",
            outer.len()
        )
    })?;
    extract_sketch2d_entity_curve(
        resolved.profile.sketch.geometry(),
        resolved.profile.plane,
        dc.curve,
    )
}

fn sweep_path_curve(
    resolved: &crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
    name: &str,
) -> Result<NurbsCurve3D, String> {
    match &resolved.path {
        ResolvedSweepPath::Planar(p) => {
            let first = resolved
                .traversal
                .first()
                .ok_or_else(|| format!("sweep {name:?}: empty path"))?;
            extract_sketch2d_entity_curve(p.sketch.geometry(), p.plane, first.curve)
        }
        ResolvedSweepPath::Spatial(sp) => extract_spatial_sketch_curves(sp)?
            .into_iter()
            .next()
            .ok_or_else(|| format!("sweep {name:?}: empty 3D path sketch")),
    }
}

/// Promote any exact 3D NURBS curve (line, rational arc/circle, or spline) extruded along `disp`
/// into an exact rational `NurbsSurfacePatch` (`u_deg = curve.degree`, `v_deg = 1`).
pub(crate) fn extrude_curve_to_nurbs_patch(
    curve: &NurbsCurve3D,
    disp: [f64; 3],
) -> Result<NurbsSurfacePatch, String> {
    if vec3::norm(disp) <= crate::tolerances::SINGULARITY_TOL {
        return Err("extrude promotion: extrusion displacement must be non-zero".into());
    }
    let cv_grid = curve
        .control_points
        .iter()
        .map(|&p| vec![p, vec3::add(p, disp)])
        .collect();
    let weights = curve
        .weights
        .as_ref()
        .map(|ws| ws.iter().map(|&w| vec![w, w]).collect());
    let knots = (curve.knots.clone(), vec![0.0, 0.0, 1.0, 1.0]);
    NurbsSurfacePatch::new(curve.degree, 1, knots.0, knots.1, cv_grid, weights)
        .map_err(|e| e.to_string())
}

pub(super) fn shift_curve(curve: &NurbsCurve3D, delta: [f64; 3]) -> NurbsCurve3D {
    let mut out = curve.clone();
    for p in &mut out.control_points {
        *p = vec3::add(*p, delta);
    }
    out
}

fn planar_cap_patch(
    curves: &[NurbsCurve3D],
    plane: SketchPlane,
    shift: [f64; 3],
) -> Result<NurbsSurfacePatch, String> {
    let rec = plane.recipe();
    let (u_min, u_max, v_min, v_max) =
        planar_curve_bounds(curves, rec.origin, rec.x_axis, rec.y_axis);
    let offset = vec3::add(
        vec3::scale(rec.x_axis, u_min),
        vec3::scale(rec.y_axis, v_min),
    );
    let origin = vec3::add(vec3::add(rec.origin, offset), shift);
    let (w, h) = ((u_max - u_min).max(1e-3), (v_max - v_min).max(1e-3));
    primitive_plane(origin, rec.x_axis, rec.y_axis, w, h).map_err(|e| e.to_string())
}

fn planar_curve_bounds(
    curves: &[NurbsCurve3D],
    origin: [f64; 3],
    x_axis: [f64; 3],
    y_axis: [f64; 3],
) -> (f64, f64, f64, f64) {
    let (mut u_min, mut u_max) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut v_min, mut v_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for c in curves {
        for &p in &c.control_points {
            let rel = vec3::sub(p, origin);
            let (u, v) = (vec3::dot(rel, x_axis), vec3::dot(rel, y_axis));
            (u_min, u_max) = (u_min.min(u), u_max.max(u));
            (v_min, v_max) = (v_min.min(v), v_max.max(v));
        }
    }
    (u_min, u_max, v_min, v_max)
}
