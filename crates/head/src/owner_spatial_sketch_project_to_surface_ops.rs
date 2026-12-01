// SPDX-License-Identifier: GPL-2.0-only
//! Viewport overlays, browser rows, and conversion helpers for 3D Sketch Project to Surface.
use super::super::super::parallel::reset_constraint_tools;
use super::super::SpatialLineToolState;
use oblikovati_gui::{GuiBrowserProjectedCurve, GuiSpatialProjectOutputMode};
use oblikovati_model::{
    feature::work_axis::WorkAxisReference,
    history::DocumentSnapshot,
    spatial_sketch::{SpatialProjectDirection, SpatialProjectOutputMode, SpatialSketch},
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const FACE_BLUE_FILL: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 0.30,
};
const FACE_BLUE_BORDER: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 0.95,
};
const AXIS_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const ENDPOINT_YELLOW: Rgba = Rgba {
    r: 0.98,
    g: 0.88,
    b: 0.12,
    a: 1.0,
};
const DIRECTION_ARROW_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const PROJECTED_YELLOW: Rgba = Rgba {
    r: 0.98,
    g: 0.88,
    b: 0.12,
    a: 1.0,
};

pub(in crate::owner) fn append_spatial_projected_curves(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for curve in sketch.projected_curves() {
        for seg in curve.projected_points.windows(2) {
            push_axis(axes, seg[0], seg[1], PROJECTED_YELLOW, 2.4, false);
        }
    }
    crate::owner::sketch_interaction::sketch_project_geometry::project_to_3d::append_spatial_circles(
        axes,
        sketch,
        state.project_to_surface.selected_projected_2d,
    );
}

pub(in crate::owner) fn append_project_to_surface_preview(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    let pts = &state.project_to_surface;
    if !pts.active {
        return;
    }
    if let Some(face) = pts.target_face {
        let half = 2.4;
        let o = face.origin;
        let u = scale3(face.x_axis, half);
        let v = scale3(face.y_axis, half);
        let plane = ViewportDatumPlane {
            corners: [
                sub3(sub3(o, u), v),
                sub3(add3(o, u), v),
                add3(add3(o, u), v),
                add3(sub3(o, u), v),
            ],
            fill: FACE_BLUE_FILL,
            border: FACE_BLUE_BORDER,
        };
        if plane.validate().is_ok() {
            planes.push(plane);
        }
    }
    if pts.direction_enabled()
        && let Some(dir) = pts.direction
    {
        let center = pts.target_face.map_or([0.0, 0.0, 0.0], |f| f.origin);
        let u = dir.unit_vector();
        let perp = perpendicular_unit(u);
        let span = 3.2;
        let p0 = sub3(center, scale3(u, span));
        let p1 = add3(center, scale3(u, span));
        push_axis(axes, p0, p1, AXIS_BLUE, 2.4, true);
        push_marker(axes, p0, 0.18, ENDPOINT_YELLOW);
        push_marker(axes, p1, 0.18, ENDPOINT_YELLOW);
        for offset in [-1.2, 1.2] {
            let base = add3(center, scale3(u, offset));
            let tip = add3(base, scale3(u, 0.75));
            let wing_a = add3(sub3(tip, scale3(u, 0.22)), scale3(perp, 0.18));
            let wing_b = sub3(sub3(tip, scale3(u, 0.22)), scale3(perp, 0.18));
            push_axis(axes, base, tip, DIRECTION_ARROW_GREEN, 2.2, false);
            push_axis(axes, tip, wing_a, DIRECTION_ARROW_GREEN, 2.2, false);
            push_axis(axes, tip, wing_b, DIRECTION_ARROW_GREEN, 2.2, false);
        }
    }
}

pub(in crate::owner) fn browser_projected_curves(
    snapshot: &DocumentSnapshot,
) -> Vec<GuiBrowserProjectedCurve> {
    let mut rows = Vec::new();
    for spatial in snapshot.sketches.spatial_sketches() {
        for curve in spatial.projected_curves() {
            rows.push(GuiBrowserProjectedCurve {
                sketch: spatial.id(),
                id: curve.id,
                ordinal: curve.ordinal,
            });
        }
    }
    rows
}

pub(super) fn clear_other_tools_for_project(st: &mut SpatialLineToolState) {
    st.active = false;
    st.point.active = false;
    st.point.clear_coords();
    st.arc.mode = None;
    st.arc.points.clear();
    st.arc.clear_selection();
    st.bend.active = false;
    st.bend.clear_selection();
    reset_constraint_tools(st);
    st.spline.clear_selection();
    st.clear_pending_input();
    st.selected_line = None;
    st.reposition_preview = false;
    st.selected_constraint = None;
    st.coincident_error = false;
    st.candidates.clear();
    st.pick_cue = None;
}

pub(super) fn work_axis_to_direction(axis: WorkAxisReference) -> Option<SpatialProjectDirection> {
    match axis {
        WorkAxisReference::OriginX => Some(SpatialProjectDirection::OriginX),
        WorkAxisReference::OriginY => Some(SpatialProjectDirection::OriginY),
        WorkAxisReference::OriginZ => Some(SpatialProjectDirection::OriginZ),
        _ => None,
    }
}

pub(super) fn to_model_output_mode(mode: GuiSpatialProjectOutputMode) -> SpatialProjectOutputMode {
    match mode {
        GuiSpatialProjectOutputMode::AlongVector => SpatialProjectOutputMode::AlongVector,
        GuiSpatialProjectOutputMode::ClosestPoint => SpatialProjectOutputMode::ClosestPoint,
        GuiSpatialProjectOutputMode::WrapToSurface => SpatialProjectOutputMode::WrapToSurface,
    }
}

pub(super) fn to_gui_output_mode(mode: SpatialProjectOutputMode) -> GuiSpatialProjectOutputMode {
    match mode {
        SpatialProjectOutputMode::AlongVector => GuiSpatialProjectOutputMode::AlongVector,
        SpatialProjectOutputMode::ClosestPoint => GuiSpatialProjectOutputMode::ClosestPoint,
        SpatialProjectOutputMode::WrapToSurface => GuiSpatialProjectOutputMode::WrapToSurface,
    }
}

pub(super) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn push_axis(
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

fn push_marker(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], half: f64, color: Rgba) {
    for axis in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
        push_axis(
            axes,
            sub3(center, axis),
            add3(center, axis),
            color.clone(),
            2.2,
            false,
        );
    }
}

fn perpendicular_unit(u: [f64; 3]) -> [f64; 3] {
    if u[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    }
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
