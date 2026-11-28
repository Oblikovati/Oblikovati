// SPDX-License-Identifier: GPL-2.0-only
//! Planar Freeform Plane preview mesh, subdivision grid lines, symmetry plane, and center indicator (#3918).
use super::mesh::{FREEFORM_PURPLE, SUBDIVISION_LINE_COLOR, SYMMETRY_PLANE_COLOR};
use oblikovati_model::{feature::freeform::FreeformPlaneSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;

/// Distinct gold/amber colored center indicator tint for Freeform Plane Width Symmetry.
pub(crate) const CENTER_INDICATOR_COLOR: [f32; 4] = [0.95, 0.76, 0.18, 1.0];

/// Build triangles for a planar Freeform Plane sheet, its subdivision lines, and symmetry indicators.
pub(crate) fn build_freeform_plane_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformPlaneSpec,
) -> Vec<ViewportTriangle> {
    let nx = spec.length_faces.clamp(1, 32) as usize;
    let ny = spec.width_faces.clamp(1, 32) as usize;
    let hx = spec.length_cm * 0.5;
    let hy = spec.width_cm * 0.5;
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);

    let mut triangles = Vec::with_capacity(nx * ny * 4 + (nx + ny + 2) * 4 + 12);
    // Planar quad patch (double-sided so it stays visible from either side of the plane).
    for ix in 0..nx {
        let x0 = -hx + spec.length_cm * (ix as f64 / nx as f64);
        let x1 = -hx + spec.length_cm * ((ix + 1) as f64 / nx as f64);
        for iy in 0..ny {
            let y0 = -hy + spec.width_cm * (iy as f64 / ny as f64);
            let y1 = -hy + spec.width_cm * ((iy + 1) as f64 / ny as f64);
            let pts = [
                to_world([x0, y0, 0.0]),
                to_world([x1, y0, 0.0]),
                to_world([x1, y1, 0.0]),
                to_world([x0, y1, 0.0]),
            ];
            push_world_quad(&mut triangles, pts, FREEFORM_PURPLE);
        }
    }

    // Subdivision grid lines slightly lifted along +normal so they stay crisp over the sheet.
    let lift = 0.015;
    let half_w = 0.025;
    for ix in 0..=nx {
        let x = -hx + spec.length_cm * (ix as f64 / nx as f64);
        let a = to_world([x, -hy, lift]);
        let b = to_world([x, hy, lift]);
        push_plane_ribbon(
            &mut triangles,
            a,
            b,
            plane.recipe().x_axis,
            half_w,
            SUBDIVISION_LINE_COLOR,
        );
    }
    for iy in 0..=ny {
        let y = -hy + spec.width_cm * (iy as f64 / ny as f64);
        let a = to_world([-hx, y, lift]);
        let b = to_world([hx, y, lift]);
        push_plane_ribbon(
            &mut triangles,
            a,
            b,
            plane.recipe().y_axis,
            half_w,
            SUBDIVISION_LINE_COLOR,
        );
    }

    let z_span = spec.length_cm.max(spec.width_cm) * 0.25;
    if spec.symmetry_length {
        push_world_quad(
            &mut triangles,
            [
                to_world([0.0, -hy * 1.15, -z_span]),
                to_world([0.0, hy * 1.15, -z_span]),
                to_world([0.0, hy * 1.15, z_span]),
                to_world([0.0, -hy * 1.15, z_span]),
            ],
            SYMMETRY_PLANE_COLOR,
        );
    }
    if spec.symmetry_width {
        push_world_quad(
            &mut triangles,
            [
                to_world([-hx * 1.15, 0.0, -z_span]),
                to_world([hx * 1.15, 0.0, -z_span]),
                to_world([hx * 1.15, 0.0, z_span]),
                to_world([-hx * 1.15, 0.0, z_span]),
            ],
            SYMMETRY_PLANE_COLOR,
        );
        // Colored center axis indicator along the width-symmetry centerline.
        let a = to_world([-hx, 0.0, lift * 2.0]);
        let b = to_world([hx, 0.0, lift * 2.0]);
        push_plane_ribbon(
            &mut triangles,
            a,
            b,
            plane.recipe().y_axis,
            half_w * 2.2,
            CENTER_INDICATOR_COLOR,
        );
    }
    triangles
}

fn local_to_world(plane: &SketchPlane, center_cm: [f64; 2], local: [f64; 3]) -> [f64; 3] {
    let recipe = plane.recipe();
    let o = recipe.origin;
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    let lx = local[0] + center_cm[0];
    let ly = local[1] + center_cm[1];
    let lz = local[2];
    [
        o[0] + x[0] * lx + y[0] * ly + n[0] * lz,
        o[1] + x[1] * lx + y[1] * ly + n[1] * lz,
        o[2] + x[2] * lx + y[2] * ly + n[2] * lz,
    ]
}

fn push_plane_ribbon(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    side_axis: [f64; 3],
    half_w: f64,
    color: [f32; 4],
) {
    let off = [
        side_axis[0] * half_w,
        side_axis[1] * half_w,
        side_axis[2] * half_w,
    ];
    let add = |p: [f64; 3], q: [f64; 3]| [p[0] + q[0], p[1] + q[1], p[2] + q[2]];
    let sub = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    push_world_quad(
        out,
        [add(a, off), add(b, off), sub(b, off), sub(a, off)],
        color,
    );
}

fn push_world_quad(out: &mut Vec<ViewportTriangle>, pts: [[f64; 3]; 4], color: [f32; 4]) {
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
