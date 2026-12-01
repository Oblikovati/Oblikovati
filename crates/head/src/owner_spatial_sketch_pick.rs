// SPDX-License-Identifier: GPL-2.0-only
//! Ray-based snapping, candidate collection, and geometry helpers for 3D Sketch Line.
use super::intersect_ray_with_xy_or_fallback;
#[derive(Clone, Debug)]
pub(in crate::owner) struct SpatialCandidateEntry {
    pub label: String,
    pub kind: GuiSpatialCandidateKind,
    pub position: [f64; 3],
    pub sketch_id: DocumentSketchId,
    pub point_id: Option<SketchEntityId>,
    pub line_id: Option<SketchEntityId>,
    pub arc_id: Option<SketchEntityId>,
    pub equation_curve_id: Option<SketchEntityId>,
    pub spline_id: Option<SketchEntityId>,
    pub spline_polygon_segment: Option<(SketchEntityId, usize)>,
    pub helix_id: Option<SketchEntityId>,
    pub helix_axis_id: Option<SketchEntityId>,
    pub constraint_id: Option<SketchEntityId>,
    pub dimension_id: Option<SketchEntityId>,
}
use super::overlay::plane_normal;
use oblikovati_gui::GuiSpatialCandidateKind;
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::work_plane::WorkPlaneResolver,
    history::DocumentSnapshot, sketch::SketchEntityId,
};

pub(in crate::owner) struct ResolvedLinePick {
    pub position: [f64; 3],
    pub existing_point: Option<SketchEntityId>,
    pub coincident_curve: Option<SketchEntityId>,
    pub external_sketch_point: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_cue: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub(in crate::owner) fn resolve_line_pick(
    snapshot: &DocumentSnapshot,
    planes: Option<&dyn WorkPlaneResolver>,
    active_id: DocumentSketchId,
    ray: [[f64; 3]; 2],
    tol: f64,
    snap: bool,
    infer: bool,
    plane_index: u8,
    triad_origin: [f64; 3],
) -> ResolvedLinePick {
    if snap {
        if let Some(active) = snapshot.sketches.spatial(active_id) {
            let name = active.name().unwrap_or("3D Sketch").to_owned();
            for pt in active.points() {
                if active.is_hidden_spline_interior_vertex(pt.id) {
                    continue;
                }
                if ray_distance_to_point(ray, pt.position) <= tol {
                    return ResolvedLinePick {
                        position: pt.position,
                        existing_point: Some(pt.id),
                        coincident_curve: None,
                        external_sketch_point: None,
                        pick_cue: Some(format!("1. Point ({name})")),
                    };
                }
            }
        }
        for sketch in snapshot.sketches.spatial_sketches() {
            if sketch.id() == active_id || !sketch.visible() {
                continue;
            }
            let name = sketch.name().unwrap_or("3D Sketch").to_owned();
            for pt in sketch.points() {
                if ray_distance_to_point(ray, pt.position) <= tol {
                    return ResolvedLinePick {
                        position: pt.position,
                        existing_point: None,
                        coincident_curve: None,
                        external_sketch_point: None,
                        pick_cue: Some(format!("1. Point ({name})")),
                    };
                }
            }
        }
        for sketch in snapshot.sketches.sketches() {
            if !sketch.visible() {
                continue;
            }
            let Ok(plane) = sketch.plane(planes) else {
                continue;
            };
            for pt in sketch.geometry().points() {
                if let Ok(pos3) = plane.to_model(pt.position)
                    && ray_distance_to_point(ray, pos3) <= tol
                {
                    return ResolvedLinePick {
                        position: pos3,
                        existing_point: None,
                        coincident_curve: None,
                        external_sketch_point: Some((sketch.id(), pt.id)),
                        pick_cue: Some(format!("1. Point ({})", sketch.name())),
                    };
                }
            }
        }
        if let Some(active) = snapshot.sketches.spatial(active_id) {
            for line in active.lines() {
                if let Some((a, b)) = active.line_endpoints(line)
                    && let Some(hit) = closest_point_on_segment_to_ray(ray, a, b, tol)
                {
                    return ResolvedLinePick {
                        position: hit,
                        existing_point: None,
                        coincident_curve: infer.then_some(line.id),
                        external_sketch_point: None,
                        pick_cue: None,
                    };
                }
            }
        }
    }
    let pos = intersect_ray_with_plane(ray, triad_origin, plane_normal(plane_index));
    ResolvedLinePick {
        position: pos,
        existing_point: None,
        coincident_curve: None,
        external_sketch_point: None,
        pick_cue: None,
    }
}

pub(in crate::owner) fn collect_candidates_near(
    snapshot: &DocumentSnapshot,
    planes: Option<&dyn WorkPlaneResolver>,
    active_id: DocumentSketchId,
    target: [f64; 3],
    tol: f64,
    tool_active: bool,
    show_constraints: bool,
) -> Vec<SpatialCandidateEntry> {
    let mut entries = Vec::new();
    if !tool_active {
        if let Some(active) = snapshot.sketches.spatial(active_id) {
            let name = active.name().unwrap_or("3D Sketch");
            if show_constraints {
                for constraint in active.constraints() {
                    if constraint.hidden {
                        continue;
                    }
                    if let Some(pt) = active.point(constraint.point)
                        && distance3(pt.position, target) <= tol
                    {
                        entries.push(SpatialCandidateEntry {
                            label: "Constraint (3D Coincident)".into(),
                            kind: GuiSpatialCandidateKind::Constraint,
                            position: pt.position,
                            sketch_id: active_id,
                            point_id: Some(pt.id),
                            line_id: Some(constraint.curve),
                            arc_id: None,
                            equation_curve_id: None,
                            spline_id: None,
                            spline_polygon_segment: None,
                            helix_id: None,
                            helix_axis_id: None,
                            constraint_id: Some(constraint.id),
                            dimension_id: None,
                        });
                    }
                }
            }
            for pt in active.points() {
                if active.is_hidden_spline_interior_vertex(pt.id) {
                    continue;
                }
                if distance3(pt.position, target) <= tol {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Point ({name})"),
                        kind: GuiSpatialCandidateKind::Point,
                        position: pt.position,
                        sketch_id: active_id,
                        point_id: Some(pt.id),
                        line_id: None,
                        arc_id: None,
                        equation_curve_id: None,
                        spline_id: None,
                        spline_polygon_segment: None,
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
            }
            for spline in active.splines() {
                if super::spline::ops::point_distance_to_spline(target, active, spline) <= tol {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Curve ({name})"),
                        kind: GuiSpatialCandidateKind::Curve,
                        position: target,
                        sketch_id: active_id,
                        point_id: None,
                        line_id: None,
                        arc_id: None,
                        equation_curve_id: None,
                        spline_id: Some(spline.id),
                        spline_polygon_segment: None,
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
                if let Some((seg_idx, dist)) =
                    super::spline::ops::point_distance_to_spline_polygon(target, active, spline)
                    && dist <= tol
                {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Curve ({name})"),
                        kind: GuiSpatialCandidateKind::Curve,
                        position: target,
                        sketch_id: active_id,
                        point_id: None,
                        line_id: None,
                        arc_id: None,
                        equation_curve_id: None,
                        spline_id: None,
                        spline_polygon_segment: Some((spline.id, seg_idx)),
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
            }
            for arc in active.arcs() {
                if super::select::point_distance_to_arc(target, active, arc) <= tol {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Curve ({name})"),
                        kind: GuiSpatialCandidateKind::Curve,
                        position: target,
                        sketch_id: active_id,
                        point_id: None,
                        line_id: None,
                        arc_id: Some(arc.id),
                        equation_curve_id: None,
                        spline_id: None,
                        spline_polygon_segment: None,
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
            }
            for curve in active.equation_curves() {
                if super::line::equation_curve::point_distance_to_equation_curve(target, curve)
                    <= tol
                {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Curve ({name})"),
                        kind: GuiSpatialCandidateKind::Curve,
                        position: target,
                        sketch_id: active_id,
                        point_id: None,
                        line_id: None,
                        arc_id: None,
                        equation_curve_id: Some(curve.id),
                        spline_id: None,
                        spline_polygon_segment: None,
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
            }
            super::helix::append_helix_candidates_near(
                active,
                active_id,
                target,
                tol,
                &mut entries,
            );
            for line in active.lines().iter().rev() {
                if let Some((a, b)) = active.line_endpoints(line)
                    && point_distance_to_segment(target, a, b) <= tol
                {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Curve ({name})"),
                        kind: GuiSpatialCandidateKind::Curve,
                        position: target,
                        sketch_id: active_id,
                        point_id: None,
                        line_id: Some(line.id),
                        arc_id: None,
                        equation_curve_id: None,
                        spline_id: None,
                        spline_polygon_segment: None,
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
            }
        }
        super::lifecycle::append_dimension_and_cross_3d_candidates(
            snapshot,
            active_id,
            target,
            tol,
            &mut entries,
        );
        for sketch in snapshot.sketches.sketches() {
            if !sketch.visible() {
                continue;
            }
            let Ok(plane) = sketch.plane(planes) else {
                continue;
            };
            let geom = sketch.geometry();
            for line in geom.lines() {
                if let (Ok(a), Ok(b)) =
                    (geom.point(line.endpoints[0]), geom.point(line.endpoints[1]))
                    && let (Ok(a3), Ok(b3)) =
                        (plane.to_model(a.position), plane.to_model(b.position))
                    && point_distance_to_segment(target, a3, b3) <= tol
                {
                    entries.push(SpatialCandidateEntry {
                        label: format!("Curve ({})", sketch.name()),
                        kind: GuiSpatialCandidateKind::Curve,
                        position: target,
                        sketch_id: sketch.id(),
                        point_id: None,
                        line_id: Some(line.id),
                        arc_id: None,
                        equation_curve_id: None,
                        spline_id: None,
                        spline_polygon_segment: None,
                        helix_id: None,
                        helix_axis_id: None,
                        constraint_id: None,
                        dimension_id: None,
                    });
                }
            }
        }
        return entries;
    }
    if let Some(active) = snapshot.sketches.spatial(active_id) {
        let name = active.name().unwrap_or("3D Sketch");
        for pt in active.points() {
            if active.is_hidden_spline_interior_vertex(pt.id) {
                continue;
            }
            if distance3(pt.position, target) <= tol {
                entries.push(SpatialCandidateEntry {
                    label: format!("Curve Point ({name})"),
                    kind: GuiSpatialCandidateKind::CurvePoint,
                    position: pt.position,
                    sketch_id: active_id,
                    point_id: Some(pt.id),
                    line_id: None,
                    arc_id: None,
                    equation_curve_id: None,
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: None,
                });
            }
        }
    }
    for sketch in snapshot.sketches.sketches() {
        if !sketch.visible() {
            continue;
        }
        let Ok(plane) = sketch.plane(planes) else {
            continue;
        };
        for pt in sketch.geometry().points() {
            if let Ok(pos3) = plane.to_model(pt.position)
                && distance3(pos3, target) <= tol
            {
                entries.push(SpatialCandidateEntry {
                    label: format!("Point ({})", sketch.name()),
                    kind: GuiSpatialCandidateKind::Point,
                    position: pos3,
                    sketch_id: sketch.id(),
                    point_id: Some(pt.id),
                    line_id: None,
                    arc_id: None,
                    equation_curve_id: None,
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: None,
                });
            }
        }
    }
    entries
}

pub(in crate::owner) fn append_ray_cross_sketch_candidates(
    snapshot: &DocumentSnapshot,
    planes: Option<&dyn WorkPlaneResolver>,
    active_id: DocumentSketchId,
    ray: [[f64; 3]; 2],
    tol: f64,
    entries: &mut Vec<SpatialCandidateEntry>,
) {
    if let Some(active) = snapshot.sketches.spatial(active_id) {
        let name = active.name().unwrap_or("3D Sketch");
        for curve in active.equation_curves() {
            if !entries
                .iter()
                .any(|e| e.equation_curve_id == Some(curve.id))
                && let Some(pos) =
                    super::line::equation_curve::ray_hits_equation_curve(ray, curve, tol)
            {
                entries.push(SpatialCandidateEntry {
                    label: format!("Curve ({name})"),
                    kind: GuiSpatialCandidateKind::Curve,
                    position: pos,
                    sketch_id: active_id,
                    point_id: None,
                    line_id: None,
                    arc_id: None,
                    equation_curve_id: Some(curve.id),
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: None,
                });
            }
        }
        super::helix::append_ray_helix_candidates(active, active_id, ray, tol, entries);
    }
    for sketch in snapshot.sketches.sketches() {
        if !sketch.visible() {
            continue;
        }
        let Ok(plane) = sketch.plane(planes) else {
            continue;
        };
        let geom = sketch.geometry();
        for line in geom.lines() {
            if entries
                .iter()
                .any(|e| e.sketch_id == sketch.id() && e.line_id == Some(line.id))
            {
                continue;
            }
            if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1]))
                && let (Ok(a3), Ok(b3)) = (plane.to_model(a.position), plane.to_model(b.position))
                && let Some(hit) = closest_point_on_segment_to_ray(ray, a3, b3, tol)
            {
                entries.push(SpatialCandidateEntry {
                    label: format!("Curve ({})", sketch.name()),
                    kind: GuiSpatialCandidateKind::Curve,
                    position: hit,
                    sketch_id: sketch.id(),
                    point_id: None,
                    line_id: Some(line.id),
                    arc_id: None,
                    equation_curve_id: None,
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: None,
                });
            }
        }
    }
}

#[path = "owner_spatial_sketch_pick_math.rs"]
mod math;
use math::closest_point_on_segment_to_ray;
pub(in crate::owner) use math::{
    distance3, intersect_ray_with_plane, numeric_key_char, parse_leading_number,
    point_distance_to_arc, point_distance_to_segment, ray_distance_to_point, ray_hits_arc,
};
