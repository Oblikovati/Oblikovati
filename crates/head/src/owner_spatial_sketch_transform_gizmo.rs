// SPDX-License-Identifier: GPL-2.0-only
//! Gizmo overlay and handle hit-testing for 3D Sketch `3D Transform`.
use super::super::super::pick::ray_distance_to_point;
use super::super::SpatialLineToolState;
use oblikovati_model::theme::Rgba;
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const GIZMO_ARM: f64 = 1.6;
const GIZMO_ARC_RADIUS: f64 = 1.25;
const GIZMO_SQUARE_MIN: f64 = 0.45;
const GIZMO_SQUARE_MAX: f64 = 0.95;
const HANDLE_HIT_TOL: f64 = 0.42;

const X_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.22,
    b: 0.22,
    a: 1.0,
};
const Y_GREEN: Rgba = Rgba {
    r: 0.22,
    g: 0.82,
    b: 0.28,
    a: 1.0,
};
const Z_BLUE: Rgba = Rgba {
    r: 0.22,
    g: 0.48,
    b: 0.95,
    a: 1.0,
};
const SQUARE_FILL: Rgba = Rgba {
    r: 0.95,
    g: 0.72,
    b: 0.20,
    a: 0.36,
};
const SQUARE_BORDER: Rgba = Rgba {
    r: 0.98,
    g: 0.80,
    b: 0.26,
    a: 0.92,
};

pub(super) fn rotation_y_handle_point(origin: [f64; 3], axes: [[f64; 3]; 3]) -> [f64; 3] {
    let (s, c) = std::f64::consts::FRAC_PI_4.sin_cos();
    add(
        origin,
        add(
            scale(axes[0], GIZMO_ARC_RADIUS * c),
            scale(axes[2], GIZMO_ARC_RADIUS * s),
        ),
    )
}

pub(super) fn plane_xy_handle_point(origin: [f64; 3], axes: [[f64; 3]; 3]) -> [f64; 3] {
    let mid = 0.5 * (GIZMO_SQUARE_MIN + GIZMO_SQUARE_MAX);
    add(origin, add(scale(axes[0], mid), scale(axes[1], mid)))
}

pub(super) fn hit_rotation_y_handle(
    ray: [[f64; 3]; 2],
    origin: [f64; 3],
    axes: [[f64; 3]; 3],
) -> bool {
    ray_distance_to_point(ray, rotation_y_handle_point(origin, axes)) <= HANDLE_HIT_TOL
}

pub(super) fn hit_plane_xy_handle(
    ray: [[f64; 3]; 2],
    origin: [f64; 3],
    axes: [[f64; 3]; 3],
) -> bool {
    ray_distance_to_point(ray, plane_xy_handle_point(origin, axes)) <= HANDLE_HIT_TOL
}

pub(in crate::owner) fn append_transform_gizmo_overlay(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    if !state.transform.gizmo_visible() {
        return;
    }
    let origin = state.transform.triad_origin;
    let basis = state.transform.triad_axes;
    for (idx, color) in [X_RED, Y_GREEN, Z_BLUE].iter().enumerate() {
        push_axis(
            axes,
            origin,
            add(origin, scale(basis[idx], GIZMO_ARM)),
            color.clone(),
            2.6,
        );
    }

    let square_pairs = [
        (basis[0], basis[1]),
        (basis[0], basis[2]),
        (basis[1], basis[2]),
    ];
    for (u, v) in square_pairs {
        let p00 = add(
            origin,
            add(scale(u, GIZMO_SQUARE_MIN), scale(v, GIZMO_SQUARE_MIN)),
        );
        let p10 = add(
            origin,
            add(scale(u, GIZMO_SQUARE_MAX), scale(v, GIZMO_SQUARE_MIN)),
        );
        let p11 = add(
            origin,
            add(scale(u, GIZMO_SQUARE_MAX), scale(v, GIZMO_SQUARE_MAX)),
        );
        let p01 = add(
            origin,
            add(scale(u, GIZMO_SQUARE_MIN), scale(v, GIZMO_SQUARE_MAX)),
        );
        let datum = ViewportDatumPlane {
            corners: [p00, p10, p11, p01],
            fill: SQUARE_FILL,
            border: SQUARE_BORDER,
        };
        if datum.validate().is_ok() {
            planes.push(datum);
        }
    }

    let arc_defs = [
        (basis[1], basis[2], X_RED),
        (basis[0], basis[2], Y_GREEN),
        (basis[0], basis[1], Z_BLUE),
    ];
    let steps = 8usize;
    for (u, v, color) in arc_defs {
        for i in 0..steps {
            let a0 = (i as f64 / steps as f64) * std::f64::consts::FRAC_PI_2;
            let a1 = ((i + 1) as f64 / steps as f64) * std::f64::consts::FRAC_PI_2;
            let p0 = add(
                origin,
                add(
                    scale(u, GIZMO_ARC_RADIUS * a0.cos()),
                    scale(v, GIZMO_ARC_RADIUS * a0.sin()),
                ),
            );
            let p1 = add(
                origin,
                add(
                    scale(u, GIZMO_ARC_RADIUS * a1.cos()),
                    scale(v, GIZMO_ARC_RADIUS * a1.sin()),
                ),
            );
            push_axis(axes, p0, p1, color.clone(), 2.2);
        }
    }
}

fn push_axis(axes: &mut Vec<ViewportDatumAxis>, a: [f64; 3], b: [f64; 3], color: Rgba, width: f32) {
    let item = ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width,
        selected: false,
    };
    if item.validate().is_ok() {
        axes.push(item);
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
