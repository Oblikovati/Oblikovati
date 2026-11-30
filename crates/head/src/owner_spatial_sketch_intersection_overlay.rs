// SPDX-License-Identifier: GPL-2.0-only
//! Viewport overlays and face quad helpers for 3D Sketch Intersection Curve.
use super::super::SpatialLineToolState;
use super::SelectedIntersectionFace;
use oblikovati_gui::GuiOriginPlaneKind;
use oblikovati_model::{spatial_sketch::SpatialSketch, theme::Rgba};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const FACE_VIOLET_FILL: Rgba = Rgba {
    r: 0.56,
    g: 0.34,
    b: 0.86,
    a: 0.42,
};
const FACE_BLUE_BORDER: Rgba = Rgba {
    r: 0.16,
    g: 0.48,
    b: 1.0,
    a: 0.98,
};
const PLANE_BLUE_FILL: Rgba = Rgba {
    r: 0.20,
    g: 0.56,
    b: 0.96,
    a: 0.30,
};
const PLANE_BLUE_BORDER: Rgba = Rgba {
    r: 0.24,
    g: 0.64,
    b: 1.0,
    a: 0.92,
};
const INTERSECTION_YELLOW: Rgba = Rgba {
    r: 0.98,
    g: 0.88,
    b: 0.16,
    a: 1.0,
};

pub(in crate::owner) fn append_intersection_curve_overlay(
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    let ic = &state.intersection_curve;
    if !ic.active {
        return;
    }
    if let Some(face) = &ic.first_face {
        push_face_highlight(planes, face);
    }
    if let Some(plane_kind) = ic.second_plane {
        push_origin_plane_highlight(planes, plane_kind);
    }
}

fn push_face_highlight(planes: &mut Vec<ViewportDatumPlane>, face: &SelectedIntersectionFace) {
    let overlay = ViewportDatumPlane {
        corners: face.quad_corners,
        fill: FACE_VIOLET_FILL,
        border: FACE_BLUE_BORDER,
    };
    if overlay.validate().is_ok() {
        planes.push(overlay);
    }
}

fn push_origin_plane_highlight(
    planes: &mut Vec<ViewportDatumPlane>,
    plane_kind: GuiOriginPlaneKind,
) {
    let (u, v) = match plane_kind {
        GuiOriginPlaneKind::Xy => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        GuiOriginPlaneKind::Xz => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        GuiOriginPlaneKind::Yz => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    };
    let span = 6.0;
    let corner = |su: f64, sv: f64| -> [f64; 3] {
        [
            (u[0] * su + v[0] * sv) * span,
            (u[1] * su + v[1] * sv) * span,
            (u[2] * su + v[2] * sv) * span,
        ]
    };
    let datum = ViewportDatumPlane {
        corners: [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        fill: PLANE_BLUE_FILL,
        border: PLANE_BLUE_BORDER,
    };
    if datum.validate().is_ok() {
        planes.push(datum);
    }
}

pub(in crate::owner) fn append_spatial_intersection_curves(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
) {
    for curve in sketch.intersection_curves() {
        let Some((a, b)) = sketch.intersection_curve_endpoints(curve) else {
            continue;
        };
        axes.push(ViewportDatumAxis {
            endpoints: [a, b],
            color: INTERSECTION_YELLOW,
            width: 2.4,
            selected: false,
        });
    }
}

pub(super) fn face_quad_corners(
    origin: [f64; 3],
    x_axis: [f64; 3],
    y_axis: [f64; 3],
    normal: [f64; 3],
    segments: &[[[f64; 3]; 2]],
) -> [[f64; 3]; 4] {
    let mut min_u = f64::INFINITY;
    let mut max_u = f64::NEG_INFINITY;
    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for &[a, b] in segments {
        for p in [a, b] {
            let rel = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
            let u = dot3(rel, x_axis);
            let v = dot3(rel, y_axis);
            min_u = min_u.min(u);
            max_u = max_u.max(u);
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
    }
    if !min_u.is_finite() || !max_u.is_finite() || !min_v.is_finite() || !max_v.is_finite() {
        min_u = -2.0;
        max_u = 2.0;
        min_v = -2.0;
        max_v = 2.0;
    }
    let lift = 0.002;
    let pt = |u: f64, v: f64| -> [f64; 3] {
        [
            origin[0] + x_axis[0] * u + y_axis[0] * v + normal[0] * lift,
            origin[1] + x_axis[1] * u + y_axis[1] * v + normal[1] * lift,
            origin[2] + x_axis[2] * u + y_axis[2] * v + normal[2] * lift,
        ]
    };
    [
        pt(min_u, min_v),
        pt(max_u, min_v),
        pt(max_u, max_v),
        pt(min_u, max_v),
    ]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
