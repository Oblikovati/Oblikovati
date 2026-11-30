// SPDX-License-Identifier: GPL-2.0-only
//! 3D manipulator geometry and coordinate-frame helpers for Freeform Edit Form (#3918).
use super::bridge_mesh::FreeformQuadFace;
use super::mesh::push_ribbon_segment;
use oblikovati_gui::GuiFreeformEditFormTransformMode;
use oblikovati_viewport::ViewportTriangle;
use std::f64::consts::FRAC_PI_2;

/// Highlight color for the selected Edit Form face (#3918).
pub(crate) const EDIT_FORM_FACE_HIGHLIGHT_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
/// Triad X-axis color (red).
pub(crate) const MANIP_X_COLOR: [f32; 4] = [0.94, 0.27, 0.27, 1.0];
/// Triad Y-axis color (green).
pub(crate) const MANIP_Y_COLOR: [f32; 4] = [0.13, 0.77, 0.37, 1.0];
/// Triad Z-axis color (blue).
pub(crate) const MANIP_Z_COLOR: [f32; 4] = [0.23, 0.51, 0.96, 1.0];
/// Center scale/origin cube color (gold).
pub(crate) const MANIP_CENTER_COLOR: [f32; 4] = [0.98, 0.85, 0.25, 1.0];

/// Canonical World coordinate frame axes.
pub(crate) fn world_axes() -> [[f64; 3]; 3] {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}

/// Local coordinate frame derived from a quad face's edge tangent, bitangent, and outward normal.
pub(crate) fn face_local_axes(face: &FreeformQuadFace) -> [[f64; 3]; 3] {
    let n = normalize3(face.normal);
    let u_raw = sub3(face.corners[1], face.corners[0]);
    let u = normalize3(sub3(u_raw, scale3(n, dot3(u_raw, n))));
    let v = normalize3(cross3(n, u));
    [u, v, n]
}

/// Camera-aligned View coordinate frame derived from the viewport pick ray.
pub(crate) fn view_axes_from_ray(line: [[f64; 3]; 2]) -> [[f64; 3]; 3] {
    let forward = normalize3(sub3(line[1], line[0]));
    let up_hint = if forward[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let right = normalize3(cross3(forward, up_hint));
    let up = normalize3(cross3(right, forward));
    let out = scale3(forward, -1.0);
    [right, up, out]
}

/// Emit 3D manipulator triangles at `origin` oriented by `axes` for `mode`.
pub(crate) fn push_edit_form_manipulator(
    out: &mut Vec<ViewportTriangle>,
    origin: [f64; 3],
    axes: [[f64; 3]; 3],
    mode: GuiFreeformEditFormTransformMode,
    scale: f64,
) {
    let colors = [MANIP_X_COLOR, MANIP_Y_COLOR, MANIP_Z_COLOR];
    match mode {
        GuiFreeformEditFormTransformMode::Translation => {
            push_translation_handles(out, origin, axes, colors, scale);
        }
        GuiFreeformEditFormTransformMode::Rotation => {
            push_rotation_handles(out, origin, axes, colors, scale);
        }
        GuiFreeformEditFormTransformMode::Scale => {
            push_scale_handles(out, origin, axes, colors, scale);
        }
        GuiFreeformEditFormTransformMode::All => {
            push_translation_handles(out, origin, axes, colors, scale);
            push_rotation_handles(out, origin, axes, colors, scale * 0.72);
            push_scale_handles(out, origin, axes, colors, scale * 0.52);
        }
    }
}

fn push_translation_handles(
    out: &mut Vec<ViewportTriangle>,
    origin: [f64; 3],
    axes: [[f64; 3]; 3],
    colors: [[f32; 4]; 3],
    scale: f64,
) {
    let shaft_len = scale * 0.82;
    let tip_len = scale;
    let cone_r = scale * 0.11;
    let thickness = scale * 0.04;
    for i in 0..3 {
        let dir = axes[i];
        let u = axes[(i + 1) % 3];
        let v = axes[(i + 2) % 3];
        let shaft_end = add3(origin, scale3(dir, shaft_len));
        let tip = add3(origin, scale3(dir, tip_len));
        push_ribbon_segment(out, origin, shaft_end, thickness, colors[i]);
        let base = [
            add3(shaft_end, scale3(u, cone_r)),
            add3(shaft_end, scale3(v, cone_r)),
            add3(shaft_end, scale3(u, -cone_r)),
            add3(shaft_end, scale3(v, -cone_r)),
        ];
        for k in 0..4 {
            push_tri(out, tip, base[k], base[(k + 1) % 4], colors[i]);
        }
    }
}

fn push_rotation_handles(
    out: &mut Vec<ViewportTriangle>,
    origin: [f64; 3],
    axes: [[f64; 3]; 3],
    colors: [[f32; 4]; 3],
    scale: f64,
) {
    let radius = scale * 0.78;
    let thickness = scale * 0.035;
    let segments = 8usize;
    for i in 0..3 {
        let u = axes[(i + 1) % 3];
        let v = axes[(i + 2) % 3];
        let mut prev = add3(origin, scale3(u, radius));
        for s in 1..=segments {
            let theta = FRAC_PI_2 * (s as f64 / segments as f64);
            let next = add3(
                origin,
                add3(
                    scale3(u, radius * theta.cos()),
                    scale3(v, radius * theta.sin()),
                ),
            );
            push_ribbon_segment(out, prev, next, thickness, colors[i]);
            prev = next;
        }
    }
}

fn push_scale_handles(
    out: &mut Vec<ViewportTriangle>,
    origin: [f64; 3],
    axes: [[f64; 3]; 3],
    colors: [[f32; 4]; 3],
    scale: f64,
) {
    let stem_len = scale * 0.74;
    let thickness = scale * 0.035;
    let cube_half = scale * 0.09;
    push_oriented_cube(out, origin, axes, cube_half * 0.9, MANIP_CENTER_COLOR);
    for i in 0..3 {
        let end = add3(origin, scale3(axes[i], stem_len));
        push_ribbon_segment(out, origin, end, thickness, colors[i]);
        push_oriented_cube(out, end, axes, cube_half, colors[i]);
    }
}

fn push_oriented_cube(
    out: &mut Vec<ViewportTriangle>,
    center: [f64; 3],
    axes: [[f64; 3]; 3],
    half: f64,
    color: [f32; 4],
) {
    let [ux, uy, uz] = [
        scale3(axes[0], half),
        scale3(axes[1], half),
        scale3(axes[2], half),
    ];
    let c = |sx: f64, sy: f64, sz: f64| {
        add3(
            center,
            add3(add3(scale3(ux, sx), scale3(uy, sy)), scale3(uz, sz)),
        )
    };
    let faces = [
        [
            c(1.0, -1.0, -1.0),
            c(1.0, 1.0, -1.0),
            c(1.0, 1.0, 1.0),
            c(1.0, -1.0, 1.0),
        ],
        [
            c(-1.0, 1.0, -1.0),
            c(-1.0, -1.0, -1.0),
            c(-1.0, -1.0, 1.0),
            c(-1.0, 1.0, 1.0),
        ],
        [
            c(-1.0, 1.0, -1.0),
            c(1.0, 1.0, -1.0),
            c(1.0, 1.0, 1.0),
            c(-1.0, 1.0, 1.0),
        ],
        [
            c(1.0, -1.0, -1.0),
            c(-1.0, -1.0, -1.0),
            c(-1.0, -1.0, 1.0),
            c(1.0, -1.0, 1.0),
        ],
        [
            c(-1.0, -1.0, 1.0),
            c(1.0, -1.0, 1.0),
            c(1.0, 1.0, 1.0),
            c(-1.0, 1.0, 1.0),
        ],
        [
            c(-1.0, 1.0, -1.0),
            c(1.0, 1.0, -1.0),
            c(1.0, -1.0, -1.0),
            c(-1.0, -1.0, -1.0),
        ],
    ];
    for q in faces {
        push_tri(out, q[0], q[1], q[2], color);
        push_tri(out, q[0], q[2], q[3], color);
    }
}

fn push_tri(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    color: [f32; 4],
) {
    let n = normalize3(cross3(sub3(b, a), sub3(c, a)));
    let nf = [n[0] as f32, n[1] as f32, n[2] as f32];
    out.push(ViewportTriangle {
        positions: [
            [a[0] as f32, a[1] as f32, a[2] as f32],
            [b[0] as f32, b[1] as f32, b[2] as f32],
            [c[0] as f32, c[1] as f32, c[2] as f32],
        ],
        normals: Some([nf, nf, nf]),
        color,
        face_index: None,
    });
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(a: [f64; 3]) -> [f64; 3] {
    let len = dot3(a, a).sqrt();
    if len > 1e-12 {
        scale3(a, 1.0 / len)
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_modes_emit_distinct_manipulator_geometry() {
        let origin = [0.0, 0.0, 2.5];
        let axes = world_axes();
        let count_for = |mode| {
            let mut tris = Vec::new();
            push_edit_form_manipulator(&mut tris, origin, axes, mode, 1.5);
            tris.len()
        };
        let t = count_for(GuiFreeformEditFormTransformMode::Translation);
        let r = count_for(GuiFreeformEditFormTransformMode::Rotation);
        let s = count_for(GuiFreeformEditFormTransformMode::Scale);
        let a = count_for(GuiFreeformEditFormTransformMode::All);
        assert!(t > 0 && r > 0 && s > 0);
        assert_ne!(t, r);
        assert_ne!(r, s);
        assert_ne!(t, s);
        assert_eq!(a, t + r + s);
    }

    #[test]
    fn view_and_local_spaces_produce_distinct_orientations_from_world() {
        let world = world_axes();
        let view = view_axes_from_ray([[10.0, -10.0, 10.0], [0.0, 0.0, 0.0]]);
        let side_face = FreeformQuadFace {
            id: (0, 0),
            corners: [
                [3.75, -2.5, 0.0],
                [3.75, 0.0, 0.0],
                [3.75, 0.0, 1.25],
                [3.75, -2.5, 1.25],
            ],
            center: [3.75, -1.25, 0.625],
            normal: [1.0, 0.0, 0.0],
        };
        let local = face_local_axes(&side_face);
        assert_ne!(world[2], local[2]);
        assert!((view[2][0] - world[2][0]).abs() > 0.2);
        assert!((view[2][2] - local[2][2]).abs() > 0.2);
    }
}
