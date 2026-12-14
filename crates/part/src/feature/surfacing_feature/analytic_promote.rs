// SPDX-License-Identifier: GPL-2.0-only
//! Analytic-to-NURBS promotion for non-`Surfacing` Part features (`NonParametricBase`,
//! `SketchPrism`, `SketchRevolve`, `SketchLoft`, `SketchSweep`, `BoundaryPatch`, `RuledSurface`,
//! `Freeform`, `Stitch`) so every Part surface/solid face interoperates seamlessly with Class-A
//! surfacing features (#4248, #4251, #4252, #4253, #4261).

use super::freeform_promote::{first_bspline_patch, promote_brep_body_face, promote_freeform_face};
use super::inputs::SurfacingGeometryRef;
use super::inputs_face_key::{resolve_body_face_index, resolve_prism_face_index};
use super::inputs_resolve::resolve_surface_body_ref_before;
use super::sketch_curves::{
    exact_rational_circle_3d, extract_sketch2d_entity_curve, extract_spatial_sketch_curves,
};
use crate::feature::{
    AuthoredFeature, FeatureId,
    boundary_patch::BoundaryPatchDefinition,
    non_parametric_base::BrepBodyModel,
    ruled_surface::RuledSurfaceDefinition,
    sketch_loft::SketchLoftDefinition,
    sketch_prism::{SketchPrismDefinition, SketchPrismDirection},
    sketch_revolve::{SketchRevolveDefinition, SketchRevolveDirection},
    sketch_sweep::{ResolvedSweepPath, SketchSweepDefinition},
    stitch::StitchDefinition,
    work_geometry::WorkGeometryDefinition,
};
use crate::history::DocumentSnapshot;
use crate::sketch::SketchPlane;
use crate::surfacing::{
    NurbsCurve3D,
    advanced_ops::set_planar,
    curve_tools::reverse_curve,
    primary_surfaces::{
        NurbsSurfacePatch, primitive_plane, rail_surface, revolve_nurbs_surface, skin_surface,
        square_coons_patch,
    },
};
use crate::vec3;
use std::f64::consts::TAU;

/// Promote `face_index` of any non-`Surfacing` surface/solid Part feature into an exact NURBS patch.
#[cfg(test)]
pub(crate) fn promote_feature_face(
    snapshot: &DocumentSnapshot,
    record: &AuthoredFeature<WorkGeometryDefinition>,
    face_index: usize,
    before_feature: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    promote_feature_face_by_ref(snapshot, record, face_index, None, before_feature)
}

/// Promote a face of any non-`Surfacing` surface/solid Part feature into an exact NURBS patch,
/// resolving persistent `reference_key` before legacy `face_index`.
pub(crate) fn promote_feature_face_by_ref(
    snap: &DocumentSnapshot,
    rec: &AuthoredFeature<WorkGeometryDefinition>,
    face_index: usize,
    ref_key: Option<&str>,
    before: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    use WorkGeometryDefinition as Def;
    let (id, n) = (rec.id(), rec.name());
    match rec.definition() {
        Def::NonParametricBase(d) => {
            promote_npb_by_ref(d.body_definition(), (face_index, ref_key), (id, n))
        }
        Def::SketchPrism(d) => promote_prism_by_ref(snap, d, (face_index, ref_key), (id, n)),
        Def::Freeform(d) => promote_freeform_face(snap, d, (face_index, ref_key), (id, n)),
        _ => promote_other_analytic_face(snap, rec, face_index, before),
    }
}

fn promote_npb_by_ref(
    body: &BrepBodyModel,
    (face_index, ref_key): (usize, Option<&str>),
    (id, name): (FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let idx = resolve_body_face_index(body, name, face_index, ref_key, (id, id))?;
    promote_brep_body_face(body, idx, name)
}

fn promote_prism_by_ref(
    snap: &DocumentSnapshot,
    def: &SketchPrismDefinition,
    (face_index, ref_key): (usize, Option<&str>),
    (id, name): (FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let idx = resolve_prism_face_index(def, name, face_index, ref_key, id)?;
    promote_sketch_prism_face(snap, def, idx, name).map(|p| (p, None))
}

fn promote_other_analytic_face(
    snap: &DocumentSnapshot,
    rec: &AuthoredFeature<WorkGeometryDefinition>,
    fi: usize,
    before: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    use WorkGeometryDefinition as Def;
    let n = rec.name();
    match rec.definition() {
        Def::SketchRevolve(d) => promote_sketch_revolve_face(snap, d, fi, n).map(|p| (p, None)),
        Def::SketchLoft(d) => promote_sketch_loft_face(snap, d, n).map(|p| (p, None)),
        Def::SketchSweep(d) => promote_sketch_sweep_face(snap, d, fi, n).map(|p| (p, None)),
        Def::BoundaryPatch(d) => promote_boundary_patch_face(snap, d, n),
        Def::RuledSurface(d) => promote_ruled_surface_face(snap, d, before, n).map(|p| (p, None)),
        Def::Stitch(d) => promote_stitch_face(snap, d, fi, before, n),
        _ => Err(format!("referenced feature {n:?} has no promotable face")),
    }
}

fn promote_sketch_prism_face(
    snapshot: &DocumentSnapshot,
    def: &SketchPrismDefinition,
    face_index: usize,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let placed = snapshot
        .sketches
        .get(def.sketch())
        .map_err(|e| format!("prism {name:?} sketch: {e}"))?;
    let plane = placed
        .plane(
            eval.as_ref()
                .map(|e| e as &dyn crate::document_sketch::SketchPlaneResolver),
        )
        .map_err(|e| format!("prism {name:?} plane: {e}"))?;
    let (disp_local, symmetric) = match def.resolve(snapshot) {
        Ok(r) => (r.displacement, r.symmetric),
        Err(_) => {
            let recipe = def.recipe();
            let d = [
                recipe.displacement[0]
                    .resolve(&snapshot.parameters)
                    .unwrap_or(0.0),
                recipe.displacement[1]
                    .resolve(&snapshot.parameters)
                    .unwrap_or(0.0),
                recipe.displacement[2]
                    .resolve(&snapshot.parameters)
                    .unwrap_or(1.0),
            ];
            let signed_z = if recipe.reversed_normal { -d[2] } else { d[2] };
            ([d[0], d[1], signed_z], recipe.centered_normal)
        }
    };
    let rec = plane.recipe();
    let n = plane.normal();
    let disp_3d = vec3::add(
        vec3::add(
            vec3::scale(rec.x_axis, disp_local[0]),
            vec3::scale(rec.y_axis, disp_local[1]),
        ),
        vec3::scale(n, disp_local[2]),
    );
    let start_shift = if symmetric || def.direction() == SketchPrismDirection::Symmetric {
        vec3::scale(disp_3d, -0.5)
    } else {
        [0.0; 3]
    };
    let outer = &def.selection().outer;
    let geom = placed.geometry();
    let mut side_curves = Vec::with_capacity(outer.len());
    for dc in outer {
        let mut c = extract_sketch2d_entity_curve(geom, plane, dc.curve)?;
        if dc.reversed {
            c = reverse_curve(&c);
        }
        if vec3::norm(start_shift) > crate::tolerances::SINGULARITY_TOL {
            c = shift_curve(&c, start_shift);
        }
        side_curves.push(c);
    }
    if side_curves.is_empty() {
        return Err(format!("prism {name:?}: profile has no outer curves"));
    }
    if let Some(curve) = side_curves.get(face_index) {
        return extrude_curve_to_nurbs_patch(curve, disp_3d);
    }
    let cap_idx = face_index - side_curves.len();
    if cap_idx <= 1 {
        let shift = if cap_idx == 0 { [0.0; 3] } else { disp_3d };
        return planar_cap_patch(&side_curves, plane, shift);
    }
    Err(format!(
        "prism {name:?}: face_index {face_index} out of range 0..{}",
        side_curves.len() + 2
    ))
}

fn promote_sketch_revolve_face(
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
    let plane = resolved.sketch.plane;
    let rec = plane.recipe();
    let to_3d = |p: [f64; 2]| {
        vec3::add(
            rec.origin,
            vec3::add(vec3::scale(rec.x_axis, p[0]), vec3::scale(rec.y_axis, p[1])),
        )
    };
    let a0 = to_3d(resolved.axis[0]);
    let a1 = to_3d(resolved.axis[1]);
    let axis_dir = vec3::normalize(vec3::sub(a1, a0), crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| format!("revolve {name:?}: degenerate axis"))?;
    let (axis_dir, angle) = if resolved.full {
        (axis_dir, TAU)
    } else if resolved.direction == SketchRevolveDirection::Negative {
        (vec3::scale(axis_dir, -1.0), resolved.angle)
    } else {
        (axis_dir, resolved.angle)
    };
    let outer = &resolved.selection.outer;
    let dc = outer.get(face_index).ok_or_else(|| {
        format!(
            "revolve {name:?}: face_index {face_index} out of range 0..{}",
            outer.len()
        )
    })?;
    let mut curve =
        extract_sketch2d_entity_curve(resolved.sketch.sketch.geometry(), plane, dc.curve)?;
    if dc.reversed {
        curve = reverse_curve(&curve);
    }
    revolve_nurbs_surface(&curve, a0, axis_dir, angle).map_err(|e| e.to_string())
}

fn promote_sketch_loft_face(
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
    let mut sections = Vec::with_capacity(2);
    for sec in &resolved.sections {
        sections.push(exact_rational_circle_3d(
            sec.center,
            sec.normal,
            sec.x_direction,
            sec.radius,
        )?);
    }
    skin_surface(&sections).map_err(|e| e.to_string())
}

fn promote_sketch_sweep_face(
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
    let outer = &resolved.boundary.outer;
    let dc = outer.get(face_index).ok_or_else(|| {
        format!(
            "sweep {name:?}: face_index {face_index} out of range 0..{}",
            outer.len()
        )
    })?;
    let profile = extract_sketch2d_entity_curve(
        resolved.profile.sketch.geometry(),
        resolved.profile.plane,
        dc.curve,
    )?;
    let path_curve = match resolved.path {
        ResolvedSweepPath::Planar(p) => {
            let first = resolved
                .traversal
                .first()
                .ok_or_else(|| format!("sweep {name:?}: empty path"))?;
            extract_sketch2d_entity_curve(p.sketch.geometry(), p.plane, first.curve)?
        }
        ResolvedSweepPath::Spatial(sp) => extract_spatial_sketch_curves(sp)?
            .into_iter()
            .next()
            .ok_or_else(|| format!("sweep {name:?}: empty 3D path sketch"))?,
    };
    rail_surface(&profile, &path_curve, None).map_err(|e| e.to_string())
}

fn promote_boundary_patch_face(
    snapshot: &DocumentSnapshot,
    def: &BoundaryPatchDefinition,
    name: &str,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let mut curves = Vec::new();
    for set in &def.recipe().edge_sets {
        for edge in &set.edges {
            let placed = snapshot
                .sketches
                .get(edge.sketch())
                .map_err(|e| format!("boundaryPatch {name:?}: {e}"))?;
            let plane = placed
                .plane(
                    eval.as_ref()
                        .map(|e| e as &dyn crate::document_sketch::SketchPlaneResolver),
                )
                .map_err(|e| format!("boundaryPatch {name:?}: {e}"))?;
            curves.push(extract_sketch2d_entity_curve(
                placed.geometry(),
                plane,
                edge.entity(),
            )?);
        }
    }
    if curves.len() == 4 {
        let p = square_coons_patch(&curves[0], &curves[1], &curves[2], &curves[3])
            .map_err(|e| e.to_string())?;
        return Ok((p, None));
    }
    if curves.len() >= 2 {
        let p = skin_surface(&curves).map_err(|e| e.to_string())?;
        return Ok((p, None));
    }
    if let Some(boundary) = curves.first() {
        let body = set_planar(boundary, 1e-3)?;
        let patch = first_bspline_patch(&body)?;
        return Ok((patch, Some(body)));
    }
    Err(format!("boundaryPatch {name:?}: no boundary curves"))
}

fn promote_ruled_surface_face(
    snapshot: &DocumentSnapshot,
    def: &RuledSurfaceDefinition,
    before_feature: Option<FeatureId>,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let src_ref = SurfacingGeometryRef::SurfaceBody {
        feature: String::new(),
        feature_id: Some(def.body_source()),
        face_index: 0,
        reference_key: None,
    };
    let (base, _) = resolve_surface_body_ref_before(snapshot, &src_ref, before_feature)?;
    let (u0, u1) = base.u_domain();
    let (v0, _) = base.v_domain();
    let pts: Vec<[f64; 3]> = (0..=4)
        .map(|i| base.eval(u0 + (u1 - u0) * (i as f64 / 4.0), v0))
        .collect();
    let edge = NurbsCurve3D::from_cvs(3.min(pts.len() - 1), pts, None)?;
    let dir = base.normal(0.5 * (u0 + u1), v0).unwrap_or([0.0, 0.0, 1.0]);
    let dist = if def.recipe().flip {
        -def.recipe().distance
    } else {
        def.recipe().distance
    };
    let shifted = shift_curve(&edge, vec3::scale(dir, dist));
    skin_surface(&[edge, shifted]).map_err(|e| format!("ruledSurface {name:?}: {e}"))
}

fn promote_stitch_face(
    snapshot: &DocumentSnapshot,
    def: &StitchDefinition,
    face_index: usize,
    before_feature: Option<FeatureId>,
    name: &str,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let mut cursor = 0usize;
    for &src_id in def.surface_sources() {
        let src_ref = SurfacingGeometryRef::SurfaceBody {
            feature: String::new(),
            feature_id: Some(src_id),
            face_index: 0,
            reference_key: None,
        };
        let (patch, body) = resolve_surface_body_ref_before(snapshot, &src_ref, before_feature)?;
        let count = body.as_ref().map_or(1, |b| b.faces.len().max(1));
        if face_index < cursor + count {
            let local_idx = face_index - cursor;
            if local_idx == 0 {
                return Ok((patch, body));
            }
            let local_ref = SurfacingGeometryRef::SurfaceBody {
                feature: String::new(),
                feature_id: Some(src_id),
                face_index: local_idx,
                reference_key: None,
            };
            return resolve_surface_body_ref_before(snapshot, &local_ref, before_feature);
        }
        cursor += count;
    }
    Err(format!(
        "stitch {name:?}: face_index {face_index} out of range 0..{cursor}"
    ))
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
    let cv_grid: Vec<Vec<[f64; 3]>> = curve
        .control_points
        .iter()
        .map(|&p| vec![p, vec3::add(p, disp)])
        .collect();
    let weights = curve
        .weights
        .as_ref()
        .map(|ws| ws.iter().map(|&w| vec![w, w]).collect());
    NurbsSurfacePatch::new(
        curve.degree,
        1,
        curve.knots.clone(),
        vec![0.0, 0.0, 1.0, 1.0],
        cv_grid,
        weights,
    )
    .map_err(|e| e.to_string())
}

fn shift_curve(curve: &NurbsCurve3D, delta: [f64; 3]) -> NurbsCurve3D {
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
    let mut u_min = f64::INFINITY;
    let mut u_max = f64::NEG_INFINITY;
    let mut v_min = f64::INFINITY;
    let mut v_max = f64::NEG_INFINITY;
    for c in curves {
        for &p in &c.control_points {
            let rel = vec3::sub(p, rec.origin);
            u_min = u_min.min(vec3::dot(rel, rec.x_axis));
            u_max = u_max.max(vec3::dot(rel, rec.x_axis));
            v_min = v_min.min(vec3::dot(rel, rec.y_axis));
            v_max = v_max.max(vec3::dot(rel, rec.y_axis));
        }
    }
    let origin = vec3::add(
        vec3::add(
            rec.origin,
            vec3::add(
                vec3::scale(rec.x_axis, u_min),
                vec3::scale(rec.y_axis, v_min),
            ),
        ),
        shift,
    );
    primitive_plane(
        origin,
        rec.x_axis,
        rec.y_axis,
        (u_max - u_min).max(1e-3),
        (v_max - v_min).max(1e-3),
    )
    .map_err(|e| e.to_string())
}
