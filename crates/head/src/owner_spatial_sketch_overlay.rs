// SPDX-License-Identifier: GPL-2.0-only
//! Viewport overlays for 3D Sketch Line triad, plane markers, Ortho guides, and segments.
use super::line::SpatialLineToolState;
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::work_plane::WorkPlaneResolver,
    history::DocumentSnapshot, theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const LINE_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const LINE_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const LINE_PREVIEW_WHITE: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.98,
    a: 0.95,
};
const MARKER_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const PLANAR_GRAY: Rgba = Rgba {
    r: 0.55,
    g: 0.72,
    b: 0.92,
    a: 0.9,
};
const TRIAD_X_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.22,
    b: 0.22,
    a: 1.0,
};
const TRIAD_Y_GREEN: Rgba = Rgba {
    r: 0.22,
    g: 0.82,
    b: 0.28,
    a: 1.0,
};
const TRIAD_Z_BLUE: Rgba = Rgba {
    r: 0.22,
    g: 0.48,
    b: 0.95,
    a: 1.0,
};
const ORTHO_GUIDE_COLOR: Rgba = Rgba {
    r: 0.78,
    g: 0.80,
    b: 0.86,
    a: 0.72,
};
const PLANE_GRAY_FILL: Rgba = Rgba {
    r: 0.62,
    g: 0.66,
    b: 0.72,
    a: 0.24,
};
const PLANE_GRAY_BORDER: Rgba = Rgba {
    r: 0.72,
    g: 0.76,
    b: 0.82,
    a: 0.65,
};
const PLANE_AMBER_FILL: Rgba = Rgba {
    r: 0.95,
    g: 0.68,
    b: 0.15,
    a: 0.42,
};
const PLANE_AMBER_BORDER: Rgba = Rgba {
    r: 0.98,
    g: 0.76,
    b: 0.22,
    a: 0.95,
};
const CONSTRAINT_GOLD: Rgba = Rgba {
    r: 0.95,
    g: 0.82,
    b: 0.20,
    a: 1.0,
};

pub(in crate::owner) fn append_spatial_line_overlays(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    snapshot: &DocumentSnapshot,
    plane_resolver: Option<&dyn WorkPlaneResolver>,
    active_spatial: Option<DocumentSketchId>,
    state: &SpatialLineToolState,
) {
    append_saved_spatial_lines(axes, snapshot, active_spatial, state);
    if active_spatial.is_some() {
        append_visible_planar_sketches(axes, snapshot, plane_resolver, state);
        super::mirror::append_mirror_plane_overlay(planes, state);
        super::parallel::append_parallel_plane_overlay(planes, state);
        super::line::transform::append_transform_gizmo_overlay(axes, planes, state);
        super::line::curve_on_face::append_curve_on_face_preview(axes, planes, state);
        super::line::include_geometry::append_include_geometry_preview(axes, state);
        super::line::intersection::append_intersection_curve_overlay(planes, state);
        super::line::project_to_surface::append_project_to_surface_preview(axes, planes, state);
        super::line::silhouette::append_silhouette_preview(axes, planes, state);
        super::line::equation_curve::append_equation_curve_preview(axes, state);
    }
    if active_spatial.is_none()
        || !(state.active || state.arc.mode.is_some() || state.point.active || state.spline.active)
    {
        return;
    }
    append_triad_and_planes(axes, planes, state);
    super::spline::ops::append_spline_placement_preview(axes, state);
    if let Some((start, _, _)) = state.first_point
        && let Some(end) = state.preview_endpoint()
    {
        push_segment(axes, start, end, LINE_PREVIEW_WHITE, 2.0, false);
    }
    if let Some((arc, center, start)) = state.arc.preview_arc(state.hover_point, state.plane_index)
    {
        let pts = arc.sample_points(center, start, 24);
        for seg in pts.windows(2) {
            push_segment(axes, seg[0], seg[1], LINE_PREVIEW_WHITE, 2.0, false);
        }
    }
}

fn append_saved_spatial_lines(
    axes: &mut Vec<ViewportDatumAxis>,
    snapshot: &DocumentSnapshot,
    active_spatial: Option<DocumentSketchId>,
    state: &SpatialLineToolState,
) {
    for sketch in snapshot.sketches.spatial_sketches() {
        if !sketch.visible() && active_spatial != Some(sketch.id()) {
            continue;
        }
        for line in sketch.lines() {
            let Some((a, b)) = sketch.line_endpoints(line) else {
                continue;
            };
            let axis_selected = state
                .bend
                .selected_axis_constraint
                .filter(|(sid, _)| *sid == sketch.id())
                .and_then(|(_, cid)| sketch.axis_constraints().iter().find(|c| c.id == cid))
                .is_some_and(|c| c.line == line.id);
            let colinear_first = state.colinear.first_line == Some((sketch.id(), line.id));
            let equal_first = state.equal.is_first_line(sketch.id(), line.id);
            let parallel_hl =
                super::parallel::is_line_highlighted_by_parallel(sketch, line.id, state);
            let perp_hl = super::perpendicular::is_line_highlighted_green_by_perpendicular(
                sketch, line.id, state,
            ) || super::perpendicular::is_line_highlighted_blue_by_perpendicular(
                sketch, line.id, state,
            );
            let selected = state.selected_line == Some((sketch.id(), line.id))
                || axis_selected
                || colinear_first
                || equal_first
                || parallel_hl
                || perp_hl
                || state.mirror.is_selected_line(sketch.id(), line.id)
                || state
                    .project_to_surface
                    .is_selected_curve(sketch.id(), line.id)
                || state.transform.is_selected_line(sketch.id(), line.id)
                || state.dimension.is_selected_line(sketch.id(), line.id);
            let axis_hovered = state
                .hovered_axis_constraint
                .filter(|(sid, _)| *sid == sketch.id())
                .and_then(|(_, cid)| sketch.axis_constraints().iter().find(|c| c.id == cid))
                .is_some_and(|c| c.line == line.id);
            let hovered =
                !selected && (state.hovered_line == Some((sketch.id(), line.id)) || axis_hovered);
            let color = if hovered {
                MARKER_GREEN
            } else {
                super::fix::spatial_line_color(sketch, line, state, selected, axis_selected)
            };
            let width = if selected { 2.6 } else { 2.0 };
            if line.construction {
                super::spline::append_dashed_segment(axes, a, b, color, width, selected);
            } else {
                push_segment(axes, a, b, color, width, selected);
            }
            if state.selected_line == Some((sketch.id(), line.id)) && state.reposition_preview {
                push_cross_marker(axes, a, 0.22, MARKER_GREEN);
                push_cross_marker(axes, b, 0.22, MARKER_GREEN);
            }
        }
        for arc in sketch.arcs() {
            let Some((center, start, end)) = sketch.arc_points(arc) else {
                continue;
            };
            let key = (sketch.id(), arc.id);
            let selected = state.arc.selected_arc == Some(key)
                || state.equal.is_first_arc(sketch.id(), arc.id)
                || state.dimension.is_selected_arc(sketch.id(), arc.id);
            let hovered = !selected && state.arc.hovered_arc == Some(key);
            let color = super::fix::spatial_arc_color(sketch, arc, state, selected, hovered);
            let width = if selected {
                2.6
            } else if hovered {
                2.4
            } else {
                2.0
            };
            let pts = arc.sample_points(center, start, 24);
            for (idx, seg) in pts.windows(2).enumerate() {
                if arc.construction && idx % 2 == 1 {
                    continue;
                }
                push_segment(axes, seg[0], seg[1], color.clone(), width, selected);
            }
            if state
                .arc
                .curvature_arcs
                .contains(&(sketch.id().0, arc.id.0))
            {
                for pt in pts.iter().step_by(4) {
                    let radial = [pt[0] - center[0], pt[1] - center[1], pt[2] - center[2]];
                    let len =
                        (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2])
                            .sqrt();
                    if len > 1e-6 {
                        let tip = add(*pt, scale(radial, 0.3 / len));
                        push_segment(axes, *pt, tip, CONSTRAINT_GOLD, 1.4, false);
                    }
                }
            }
            for (pt_id, pos) in [(arc.center, center), (arc.start, start), (arc.end, end)] {
                let pkey = (sketch.id(), pt_id);
                let pt_sel = state.arc.selected_point == Some(pkey);
                let pt_hov = !pt_sel && state.arc.hovered_point == Some(pkey);
                let pt_color = if pt_sel {
                    LINE_SELECTED_BLUE
                } else if pt_hov {
                    MARKER_GREEN
                } else {
                    LINE_PURPLE
                };
                push_cross_marker_selected(axes, pos, 0.14, pt_color, pt_sel);
            }
        }
        super::spline::append_spatial_splines(axes, sketch, state);
        super::line::curve_on_face::append_spatial_curves_on_face(axes, sketch, state);
        super::line::include_geometry::append_spatial_included_curves(axes, sketch, state);
        super::line::intersection::append_spatial_intersection_curves(axes, sketch);
        super::line::project_to_surface::append_spatial_projected_curves(axes, sketch, state);
        super::line::silhouette::append_spatial_silhouette_curves(axes, sketch, state);
        super::line::equation_curve::append_spatial_equation_curves(axes, sketch, state);
        super::coincident::append_free_points_and_fix_glyphs(axes, sketch, state, active_spatial);
        super::parallel::append_parallel_glyphs(axes, sketch, state, active_spatial);
        super::perpendicular::append_perpendicular_glyphs(axes, sketch, state, active_spatial);
        super::tangent::append_tangent_glyphs(axes, sketch, state, active_spatial);
        super::dimension::append_dimension_overlays(axes, sketch, state);
        for ann in sketch.radius_annotations() {
            let Some((mid, text_pos)) = super::bend::bend_leader_segment(sketch, ann) else {
                continue;
            };
            let sel = state.bend.selected_annotation == Some((sketch.id(), ann.id));
            let color = if sel {
                LINE_SELECTED_BLUE
            } else {
                MARKER_GREEN
            };
            push_segment(axes, mid, text_pos, color, if sel { 2.4 } else { 1.8 }, sel);
        }
        super::line::visibility::append_coincident_axis_and_on_face_glyphs(
            axes,
            sketch,
            state,
            active_spatial,
        );
    }
}

fn append_visible_planar_sketches(
    axes: &mut Vec<ViewportDatumAxis>,
    snapshot: &DocumentSnapshot,
    plane_resolver: Option<&dyn WorkPlaneResolver>,
    state: &SpatialLineToolState,
) {
    for sketch in snapshot.sketches.sketches() {
        if !sketch.visible() {
            continue;
        }
        let Ok(plane) = sketch.plane(plane_resolver) else {
            continue;
        };
        let geom = sketch.geometry();
        for line in geom.lines() {
            if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1]))
                && let (Ok(a3), Ok(b3)) = (plane.to_model(a.position), plane.to_model(b.position))
            {
                let key = (
                    sketch.id(),
                    line.id.0,
                    oblikovati_gui::GuiSpatialPlanarSelectionKind::Line,
                );
                let sel = state.selected_line == Some((sketch.id(), line.id))
                    || state.planar_selection == Some(key);
                let hov = !sel && state.hovered_planar == Some(key);
                let color = if sel {
                    LINE_SELECTED_BLUE
                } else if hov {
                    MARKER_GREEN
                } else {
                    PLANAR_GRAY
                };
                push_segment(axes, a3, b3, color, if sel { 2.6 } else { 1.8 }, sel);
            }
        }
        super::planar_pick::append_visible_planar_extras(axes, sketch, &plane, state);
        for pt in geom.points() {
            if let Ok(p3) = plane.to_model(pt.position) {
                push_cross_marker(axes, p3, 0.16, PLANAR_GRAY);
            }
        }
    }
}

fn append_triad_and_planes(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    let origin = state.triad_origin;
    let arm = 1.6;
    let x_end = add(origin, [arm, 0.0, 0.0]);
    let y_end = add(origin, [0.0, arm, 0.0]);
    let z_end = add(origin, [0.0, 0.0, arm]);
    push_segment(axes, origin, x_end, TRIAD_X_RED, 2.2, false);
    if state.ortho_guides {
        push_segment(axes, origin, y_end, TRIAD_Y_GREEN, 2.2, false);
    } else {
        push_dashed_segment(axes, origin, y_end, TRIAD_Y_GREEN, 2.2, 6);
    }
    push_segment(axes, origin, z_end, TRIAD_Z_BLUE, 2.2, false);

    let (u, v) = plane_basis(state.plane_index);
    if state.ortho_guides {
        let span = 12.0;
        push_segment(
            axes,
            add(origin, scale(u, -span)),
            add(origin, scale(u, span)),
            ORTHO_GUIDE_COLOR,
            1.2,
            false,
        );
        push_segment(
            axes,
            add(origin, scale(v, -span)),
            add(origin, scale(v, span)),
            ORTHO_GUIDE_COLOR,
            1.2,
            false,
        );
    }

    let marker_size = 0.85;
    let plane_defs: [([f64; 3], [f64; 3], u8); 3] = [
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1),
        ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2),
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 3),
    ];
    for (du, dv, idx) in plane_defs {
        let amber = state.plane_index == idx;
        let corners = [
            origin,
            add(origin, scale(du, marker_size)),
            add(add(origin, scale(du, marker_size)), scale(dv, marker_size)),
            add(origin, scale(dv, marker_size)),
        ];
        let plane = ViewportDatumPlane {
            corners,
            fill: if amber {
                PLANE_AMBER_FILL
            } else {
                PLANE_GRAY_FILL
            },
            border: if amber {
                PLANE_AMBER_BORDER
            } else {
                PLANE_GRAY_BORDER
            },
        };
        if plane.validate().is_ok() {
            planes.push(plane);
        }
    }
}

pub(in crate::owner) fn plane_basis(plane_index: u8) -> ([f64; 3], [f64; 3]) {
    match plane_index % 4 {
        0 | 1 => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        2 => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        _ => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    }
}

pub(in crate::owner) fn plane_normal(plane_index: u8) -> [f64; 3] {
    match plane_index % 4 {
        0 | 1 => [0.0, 0.0, 1.0],
        2 => [0.0, 1.0, 0.0],
        _ => [1.0, 0.0, 0.0],
    }
}

fn push_segment(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
) {
    let item = ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width,
        selected,
    };
    if item.validate().is_ok() {
        axes.push(item);
    }
}

fn push_dashed_segment(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    dashes: usize,
) {
    let steps = dashes.max(1) * 2;
    for idx in (0..steps).step_by(2) {
        let t0 = idx as f64 / steps as f64;
        let t1 = (idx + 1) as f64 / steps as f64;
        let p0 = [
            a[0] + (b[0] - a[0]) * t0,
            a[1] + (b[1] - a[1]) * t0,
            a[2] + (b[2] - a[2]) * t0,
        ];
        let p1 = [
            a[0] + (b[0] - a[0]) * t1,
            a[1] + (b[1] - a[1]) * t1,
            a[2] + (b[2] - a[2]) * t1,
        ];
        push_segment(axes, p0, p1, color.clone(), width, false);
    }
}

fn push_cross_marker(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], half: f64, color: Rgba) {
    push_cross_marker_selected(axes, center, half, color, false);
}

fn push_cross_marker_selected(
    axes: &mut Vec<ViewportDatumAxis>,
    center: [f64; 3],
    half: f64,
    color: Rgba,
    selected: bool,
) {
    for dir in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
        push_segment(
            axes,
            add(center, scale(dir, -1.0)),
            add(center, dir),
            color.clone(),
            2.2,
            selected,
        );
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
