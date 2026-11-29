// SPDX-License-Identifier: GPL-2.0-only
//! Blue preview mesh and ray hit-testing for Part Freeform Thicken (#3918).
use super::mesh::intersect_ray_with_plane;
use oblikovati_model::{feature::freeform::FreeformPlaneSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;

/// Distinct blue tint for the Freeform Thicken live preview (per VISUAL.md).
pub(crate) const THICKEN_PREVIEW_BLUE: [f32; 4] = [0.20, 0.52, 0.92, 0.84];

/// Compute the 3D offset vector (in cm) for a planar Freeform Thicken preview.
pub(crate) fn preview_thicken_vector(
    plane: &SketchPlane,
    axis_direction: Option<[f64; 3]>,
    thickness_cm: f64,
    reverse: bool,
) -> [f64; 3] {
    let normal = plane.normal();
    let sign = if reverse { -1.0 } else { 1.0 };
    match axis_direction {
        None => [
            normal[0] * thickness_cm * sign,
            normal[1] * thickness_cm * sign,
            normal[2] * thickness_cm * sign,
        ],
        Some(raw) => {
            let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
            let dir = if len > 1.0e-9 {
                [raw[0] / len, raw[1] / len, raw[2] / len]
            } else {
                normal
            };
            let dot = dir[0] * normal[0] + dir[1] * normal[1] + dir[2] * normal[2];
            if dot.abs() > 1.0e-3 {
                [
                    dir[0] * thickness_cm * sign,
                    dir[1] * thickness_cm * sign,
                    dir[2] * thickness_cm * sign,
                ]
            } else {
                [
                    (dir[0] + normal[0]) * thickness_cm * sign,
                    (dir[1] + normal[1]) * thickness_cm * sign,
                    (dir[2] + normal[2]) * thickness_cm * sign,
                ]
            }
        }
    }
}

/// Build blue closed-box/sheared-slab preview triangles for a thickened Freeform Plane.
pub(crate) fn build_freeform_thicken_plane_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformPlaneSpec,
    axis_direction: Option<[f64; 3]>,
    thickness_cm: f64,
    reverse: bool,
) -> Vec<ViewportTriangle> {
    let hx = spec.length_cm * 0.5;
    let hy = spec.width_cm * 0.5;
    let recipe = plane.recipe();
    let o = recipe.origin;
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let base_pt = |lx: f64, ly: f64| -> [f64; 3] {
        let u = lx + spec.center_cm[0];
        let v = ly + spec.center_cm[1];
        [
            o[0] + x[0] * u + y[0] * v,
            o[1] + x[1] * u + y[1] * v,
            o[2] + x[2] * u + y[2] * v,
        ]
    };
    let off = preview_thicken_vector(plane, axis_direction, thickness_cm, reverse);
    let b = [
        base_pt(-hx, -hy),
        base_pt(hx, -hy),
        base_pt(hx, hy),
        base_pt(-hx, hy),
    ];
    let t = b.map(|p| [p[0] + off[0], p[1] + off[1], p[2] + off[2]]);

    let mut tris = Vec::with_capacity(12);
    // Base, offset cap, and four side walls.
    push_quad(&mut tris, [b[0], b[1], b[2], b[3]], THICKEN_PREVIEW_BLUE);
    push_quad(&mut tris, [t[0], t[1], t[2], t[3]], THICKEN_PREVIEW_BLUE);
    for i in 0..4 {
        let j = (i + 1) % 4;
        push_quad(&mut tris, [b[i], b[j], t[j], t[i]], THICKEN_PREVIEW_BLUE);
    }
    tris
}

/// Return true if a viewport pick ray intersects the bounded Freeform Plane sheet.
pub(crate) fn ray_hits_plane_body(
    line: [[f64; 3]; 2],
    plane: &SketchPlane,
    spec: &FreeformPlaneSpec,
) -> bool {
    let Some(hit) = intersect_ray_with_plane(line, plane) else {
        return false;
    };
    let hx = spec.length_cm * 0.5 + 0.1;
    let hy = spec.width_cm * 0.5 + 0.1;
    (hit[0] - spec.center_cm[0]).abs() <= hx && (hit[1] - spec.center_cm[1]).abs() <= hy
}

fn push_quad(out: &mut Vec<ViewportTriangle>, pts: [[f64; 3]; 4], color: [f32; 4]) {
    let p = pts.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]);
    out.push(ViewportTriangle {
        positions: [p[0], p[1], p[2]],
        normals: None,
        color,
        face_index: None,
    });
    out.push(ViewportTriangle {
        positions: [p[0], p[2], p[3]],
        normals: None,
        color,
        face_index: None,
    });
}
