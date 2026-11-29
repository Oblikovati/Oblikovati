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
        append_visible_planar_sketches(axes, snapshot, plane_resolver);
    }
    if active_spatial.is_none() || !state.active {
        return;
    }
    append_triad_and_planes(axes, planes, state);
    if let Some((start, _, _)) = state.first_point
        && let Some(end) = state.preview_endpoint()
    {
        push_segment(axes, start, end, LINE_PREVIEW_WHITE, 2.0, false);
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
            let selected = state.selected_line == Some((sketch.id(), line.id));
            let color = if selected {
                LINE_SELECTED_BLUE
            } else {
                LINE_PURPLE
            };
            push_segment(
                axes,
                a,
                b,
                color,
                if selected { 2.6 } else { 2.0 },
                selected,
            );
            if selected && state.reposition_preview {
                push_cross_marker(axes, a, 0.22, MARKER_GREEN);
                push_cross_marker(axes, b, 0.22, MARKER_GREEN);
            }
        }
        if state.show_constraints && active_spatial == Some(sketch.id()) {
            for constraint in sketch.constraints() {
                if constraint.hidden {
                    continue;
                }
                if let Some(pt) = sketch.point(constraint.point) {
                    push_cross_marker(axes, pt.position, 0.28, CONSTRAINT_GOLD);
                }
            }
        }
    }
}

fn append_visible_planar_sketches(
    axes: &mut Vec<ViewportDatumAxis>,
    snapshot: &DocumentSnapshot,
    plane_resolver: Option<&dyn WorkPlaneResolver>,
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
                push_segment(axes, a3, b3, PLANAR_GRAY, 1.8, false);
            }
        }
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
    for dir in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
        push_segment(
            axes,
            add(center, scale(dir, -1.0)),
            add(center, dir),
            color.clone(),
            2.2,
            false,
        );
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
