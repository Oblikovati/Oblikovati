// SPDX-License-Identifier: GPL-2.0-only
//! Certify and project a qualifying coplanar 3D `SpatialSketch` loop for ordinary Extrude (#4190).
use super::{SketchDirectedCurve, SketchPrismCause, SketchPrismDefinition, SketchPrismError};
use crate::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe},
    spatial_sketch::SpatialSketch,
};
use std::collections::BTreeSet;

/// Certify coplanarity of `definition`'s 3D sketch loop and return an evaluation snapshot where
/// `definition.sketch()` is projected onto its certified `SketchPlane` preserving entity IDs.
pub(crate) fn snapshot_for_coplanar_spatial_extrude(
    snapshot: &DocumentSnapshot,
    definition: &SketchPrismDefinition,
) -> Result<DocumentSnapshot, SketchPrismError> {
    let sketch_id = definition.sketch();
    let spatial = snapshot.sketches.spatial(sketch_id).ok_or_else(|| {
        definition.decline(SketchPrismCause::Definition(format!(
            "spatial sketch {sketch_id:?}: expected an existing 3D sketch"
        )))
    })?;
    let curves = collect_selected_curves(definition);
    let plane = certify_coplanar_plane(spatial, &curves)
        .map_err(|msg| definition.decline(SketchPrismCause::Definition(msg)))?;
    let sketch2d = build_projected_sketch2d(spatial, &curves, plane)
        .map_err(|msg| definition.decline(SketchPrismCause::Definition(msg)))?;
    replace_spatial_with_projected_planar(snapshot, sketch_id, spatial.name(), plane, sketch2d)
        .map_err(|msg| definition.decline(SketchPrismCause::Definition(msg)))
}

fn collect_selected_curves(definition: &SketchPrismDefinition) -> Vec<SketchDirectedCurve> {
    let mut out = Vec::new();
    let mut push_sel = |sel: &super::SketchPrismSelection| {
        out.extend(sel.outer.iter().copied());
        for hole in &sel.holes {
            out.extend(hole.iter().copied());
        }
    };
    push_sel(definition.selection());
    for extra in definition.additional_outputs() {
        push_sel(&extra.selection);
    }
    out
}

fn certify_coplanar_plane(
    spatial: &SpatialSketch,
    curves: &[SketchDirectedCurve],
) -> Result<SketchPlane, String> {
    let samples = collect_loop_sample_points(spatial, curves)?;
    let recipe = derive_plane_recipe(spatial, curves, &samples)?;
    let plane = SketchPlane::from_recipe(recipe, SketchPlaneOptions::default())
        .map_err(|e| e.to_string())?;
    verify_points_coplanar(spatial.id(), &samples, plane)?;
    Ok(plane)
}

fn collect_loop_sample_points(
    spatial: &SpatialSketch,
    curves: &[SketchDirectedCurve],
) -> Result<Vec<[f64; 3]>, String> {
    let mut points = Vec::new();
    for member in curves {
        append_curve_samples(spatial, member.curve, &mut points)?;
    }
    Ok(points)
}

fn append_curve_samples(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    points: &mut Vec<[f64; 3]>,
) -> Result<(), String> {
    if spatial.line(id).is_some() {
        return append_line_samples(spatial, id, points);
    }
    if let Some(arc_idx) = spatial.arcs().iter().position(|arc| arc.id == id) {
        return append_arc_samples(spatial, arc_idx, points);
    }
    if spatial.circle(id).is_some() {
        return append_circle_samples(spatial, id, points);
    }
    Err(format!(
        "spatial sketch {:?} entity {id:?}: expected a non-construction 3D line, arc, or circle",
        spatial.id()
    ))
}

fn append_line_samples(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    points: &mut Vec<[f64; 3]>,
) -> Result<(), String> {
    let Some(line) = spatial.line(id) else {
        return Err(format!("spatial sketch line {id:?}: missing line"));
    };
    if line.construction {
        return Err(format!(
            "spatial sketch line {id:?}: expected non-construction curve"
        ));
    }
    let (a, b) = spatial
        .line_endpoints(line)
        .ok_or_else(|| format!("spatial sketch line {id:?}: missing 3D endpoints"))?;
    points.extend([a, b]);
    Ok(())
}

fn append_circle_samples(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    points: &mut Vec<[f64; 3]>,
) -> Result<(), String> {
    let Some(circle) = spatial.circle(id) else {
        return Err(format!("spatial sketch circle {id:?}: missing circle"));
    };
    if circle.construction {
        return Err(format!(
            "spatial sketch circle {id:?}: expected non-construction circle"
        ));
    }
    points.extend(circle.sample_points(8));
    Ok(())
}

fn append_arc_samples(
    spatial: &SpatialSketch,
    arc_idx: usize,
    points: &mut Vec<[f64; 3]>,
) -> Result<(), String> {
    let arc = &spatial.arcs()[arc_idx];
    if arc.construction {
        return Err(format!(
            "spatial sketch arc {:?}: expected non-construction arc",
            arc.id
        ));
    }
    let center = require_pt(spatial, arc.center, arc.id)?;
    let start = require_pt(spatial, arc.start, arc.id)?;
    let end = require_pt(spatial, arc.end, arc.id)?;
    points.extend([center, start, end]);
    points.extend(arc.sample_points(center, start, 4));
    Ok(())
}

fn derive_plane_recipe(
    spatial: &SpatialSketch,
    curves: &[SketchDirectedCurve],
    samples: &[[f64; 3]],
) -> Result<SketchPlaneRecipe, String> {
    for member in curves {
        if let Some(circle) = spatial.circle(member.curve) {
            let y_axis = cross(circle.normal, circle.x_axis);
            return Ok(SketchPlaneRecipe {
                origin: circle.center,
                x_axis: circle.x_axis,
                y_axis,
            });
        }
    }
    derive_plane_from_points(spatial.id(), samples)
}

fn derive_plane_from_points(
    sketch_id: DocumentSketchId,
    samples: &[[f64; 3]],
) -> Result<SketchPlaneRecipe, String> {
    let origin = *samples
        .first()
        .ok_or_else(|| format!("spatial sketch {sketch_id:?}: expected at least 3 loop points"))?;
    let x_axis = find_first_span_axis(sketch_id, origin, samples)?;
    let normal = find_max_normal_axis(sketch_id, origin, x_axis, samples)?;
    Ok(SketchPlaneRecipe {
        origin,
        x_axis,
        y_axis: cross(normal, x_axis),
    })
}

fn find_first_span_axis(
    sketch_id: DocumentSketchId,
    origin: [f64; 3],
    samples: &[[f64; 3]],
) -> Result<[f64; 3], String> {
    let x_raw = samples
        .iter()
        .map(|&p| sub(p, origin))
        .find(|v| norm(*v) > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        .ok_or_else(|| format!("spatial sketch {sketch_id:?}: degenerate zero-length 3D loop"))?;
    normalize(x_raw)
}

fn find_max_normal_axis(
    sketch_id: DocumentSketchId,
    origin: [f64; 3],
    x_axis: [f64; 3],
    samples: &[[f64; 3]],
) -> Result<[f64; 3], String> {
    let best = samples
        .iter()
        .map(|&p| cross(x_axis, sub(p, origin)))
        .max_by(|a, b| norm(*a).total_cmp(&norm(*b)))
        .filter(|n| norm(*n) > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        .ok_or_else(|| format!("spatial sketch {sketch_id:?}: collinear 3D loop has no plane"))?;
    normalize(best)
}

fn verify_points_coplanar(
    sketch_id: DocumentSketchId,
    samples: &[[f64; 3]],
    plane: SketchPlane,
) -> Result<(), String> {
    let origin = plane.recipe().origin;
    let normal = plane.normal();
    let max_dev = samples
        .iter()
        .map(|&p| dot(sub(p, origin), normal).abs())
        .fold(0.0_f64, f64::max);
    if max_dev > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "spatial sketch {sketch_id:?} extrusion: non-coplanar 3D loop (max plane deviation {max_dev:.6e} > {:.1e})",
            crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        ));
    }
    Ok(())
}

struct ProjectedSketchState {
    plane: SketchPlane,
    sketch: Sketch2D,
    added_pts: BTreeSet<u64>,
    next_synth_id: u64,
}

fn build_projected_sketch2d(
    spatial: &SpatialSketch,
    curves: &[SketchDirectedCurve],
    plane: SketchPlane,
) -> Result<Sketch2D, String> {
    let mut state = ProjectedSketchState {
        plane,
        sketch: Sketch2D::default(),
        added_pts: BTreeSet::new(),
        next_synth_id: max_entity_id(spatial) + 1,
    };
    let mut seen = BTreeSet::new();
    for member in curves.iter().filter(|m| seen.insert(m.curve)) {
        add_projected_curve(spatial, member.curve, &mut state)?;
    }
    Ok(state.sketch)
}

fn add_projected_curve(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    state: &mut ProjectedSketchState,
) -> Result<(), String> {
    if let Some(line) = spatial.line(id) {
        return add_projected_line(spatial, id, line.endpoints, state);
    }
    if let Some(arc_idx) = spatial.arcs().iter().position(|arc| arc.id == id) {
        return add_projected_arc(spatial, arc_idx, state);
    }
    if spatial.circle(id).is_some() {
        return add_projected_circle(spatial, id, state);
    }
    Err(format!(
        "spatial sketch curve {id:?}: unsupported coplanar curve"
    ))
}

fn add_projected_circle(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    state: &mut ProjectedSketchState,
) -> Result<(), String> {
    let Some(circle) = spatial.circle(id) else {
        return Err(format!("spatial sketch circle {id:?}: missing circle"));
    };
    let center_id = SketchEntityId(state.next_synth_id);
    state.next_synth_id += 1;
    state
        .sketch
        .add_point(center_id, project_2d(circle.center, state.plane))
        .map_err(|e| e.to_string())?;
    state
        .sketch
        .add_circle(id, center_id, circle.radius)
        .map_err(|e| e.to_string())
}

fn add_projected_line(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    [a, b]: [SketchEntityId; 2],
    state: &mut ProjectedSketchState,
) -> Result<(), String> {
    ensure_pt(spatial, a, state)?;
    ensure_pt(spatial, b, state)?;
    state.sketch.add_line(id, [a, b]).map_err(|e| e.to_string())
}

fn add_projected_arc(
    spatial: &SpatialSketch,
    arc_idx: usize,
    state: &mut ProjectedSketchState,
) -> Result<(), String> {
    let Some(arc) = spatial.arcs().get(arc_idx) else {
        return Err(format!("spatial sketch arc index {arc_idx} out of range"));
    };
    ensure_pt(spatial, arc.center, state)?;
    ensure_pt(spatial, arc.start, state)?;
    ensure_pt(spatial, arc.end, state)?;
    let ccw = dot(arc.normal, state.plane.normal()) >= 0.0;
    state
        .sketch
        .add_arc(arc.id, arc.center, [arc.start, arc.end], ccw)
        .map_err(|e| e.to_string())
}

fn ensure_pt(
    spatial: &SpatialSketch,
    id: SketchEntityId,
    state: &mut ProjectedSketchState,
) -> Result<(), String> {
    if !state.added_pts.insert(id.0) {
        return Ok(());
    }
    let pos = require_pt(spatial, id, id)?;
    state
        .sketch
        .add_point(id, project_2d(pos, state.plane))
        .map_err(|e| e.to_string())
}

fn replace_spatial_with_projected_planar(
    snapshot: &DocumentSnapshot,
    sketch_id: DocumentSketchId,
    name: Option<&str>,
    plane: SketchPlane,
    sketch2d: Sketch2D,
) -> Result<DocumentSnapshot, String> {
    let mut projected = snapshot.clone();
    projected
        .sketches
        .remove_spatial(sketch_id)
        .map_err(|e| e.to_string())?;
    let label = name.unwrap_or("3D Sketch");
    projected
        .sketches
        .add(sketch_id, label, plane, sketch2d)
        .map_err(|e| e.to_string())?;
    solve_projected_sketch(&mut projected, sketch_id)?;
    Ok(projected)
}

fn solve_projected_sketch(
    projected: &mut DocumentSnapshot,
    sketch_id: DocumentSketchId,
) -> Result<(), String> {
    let limits = crate::eval_source::SketchSolveLimits::default();
    let datums = crate::feature::work_geometry::WorkGeometryEvaluation::default();
    let solved = projected
        .solve_one_document_sketch_with_datums(sketch_id, limits, || false, &datums)
        .map_err(|e| e.to_string())?;
    projected.sketches = solved.candidate;
    Ok(())
}

fn max_entity_id(spatial: &SpatialSketch) -> u64 {
    spatial
        .points()
        .iter()
        .map(|p| p.id.0)
        .chain(spatial.lines().iter().map(|l| l.id.0))
        .chain(spatial.arcs().iter().map(|a| a.id.0))
        .chain(spatial.circles().iter().map(|c| c.id.0))
        .max()
        .unwrap_or(0)
}

fn project_2d(p: [f64; 3], plane: SketchPlane) -> [f64; 2] {
    let d = sub(p, plane.recipe().origin);
    [dot(d, plane.recipe().x_axis), dot(d, plane.recipe().y_axis)]
}

fn require_pt(
    spatial: &SpatialSketch,
    pt_id: SketchEntityId,
    curve_id: SketchEntityId,
) -> Result<[f64; 3], String> {
    spatial
        .point(pt_id)
        .map(|pt| pt.position)
        .ok_or_else(|| format!("spatial curve {curve_id:?}: missing 3D point {pt_id:?}"))
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

fn normalize(v: [f64; 3]) -> Result<[f64; 3], String> {
    let len = norm(v);
    if !len.is_finite() || len <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("coplanar 3D sketch plane: expected a nonzero direction vector".into());
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}
