// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Cylinder preview mesh (capped solid or open tube), subdivision lines, and blue symmetry indicators (#3918).
use super::mesh::{
    FREEFORM_PURPLE, SUBDIVISION_LINE_COLOR, local_to_world, push_ribbon_segment, push_world_quad,
};
use oblikovati_model::{
    feature::freeform::{FreeformCylinderDirection, FreeformCylinderSpec},
    sketch::SketchPlane,
};
use oblikovati_viewport::ViewportTriangle;
use std::f64::consts::TAU;

/// Blue translucent symmetry plane indicator color matching Freeform Cylinder visual notes.
pub(crate) const CYLINDER_SYMMETRY_BLUE: [f32; 4] = [0.20, 0.56, 0.96, 0.52];

/// Build triangles for a Freeform Cylinder preview, its subdivision lines, and symmetry planes.
pub(crate) fn build_freeform_cylinder_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformCylinderSpec,
) -> Vec<ViewportTriangle> {
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let (z0, z1) = z_bounds(spec);
    let r = spec.radius_cm;
    let d_faces = spec.diameter_faces.clamp(3, 32) as usize;
    let h_faces = spec.height_faces.clamp(1, 32) as usize;
    let circ_steps = (d_faces * 4).clamp(16, 64);
    let height_steps = (h_faces * 2).clamp(2, 32);

    let mut triangles = Vec::with_capacity(circ_steps * height_steps * 2 + 256);
    push_lateral_surface(
        &mut triangles,
        r,
        (z0, z1),
        circ_steps,
        height_steps,
        &to_world,
    );
    if spec.capped {
        push_cap_disks(&mut triangles, r, (z0, z1), circ_steps, &to_world);
    }
    push_cylinder_subdivision_lines(
        &mut triangles,
        r,
        (z0, z1),
        d_faces,
        h_faces,
        spec.capped,
        &to_world,
    );
    push_cylinder_symmetry_planes(&mut triangles, r, (z0, z1), spec, &to_world);
    triangles
}

fn z_bounds(spec: &FreeformCylinderSpec) -> (f64, f64) {
    match spec.direction {
        FreeformCylinderDirection::OneSide => (0.0, spec.height_cm),
        FreeformCylinderDirection::Symmetric => (-spec.height_cm * 0.5, spec.height_cm * 0.5),
    }
}

fn push_lateral_surface<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    r: f64,
    (z0, z1): (f64, f64),
    circ_steps: usize,
    height_steps: usize,
    to_world: &F,
) {
    for iz in 0..height_steps {
        let za = z0 + (z1 - z0) * (iz as f64 / height_steps as f64);
        let zb = z0 + (z1 - z0) * ((iz + 1) as f64 / height_steps as f64);
        for ic in 0..circ_steps {
            let a0 = TAU * (ic as f64 / circ_steps as f64);
            let a1 = TAU * ((ic + 1) as f64 / circ_steps as f64);
            let p00 = to_world([r * a0.cos(), r * a0.sin(), za]);
            let p10 = to_world([r * a1.cos(), r * a1.sin(), za]);
            let p11 = to_world([r * a1.cos(), r * a1.sin(), zb]);
            let p01 = to_world([r * a0.cos(), r * a0.sin(), zb]);
            push_world_quad(out, [p00, p10, p11, p01], FREEFORM_PURPLE);
        }
    }
}

fn push_cap_disks<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    r: f64,
    (z0, z1): (f64, f64),
    circ_steps: usize,
    to_world: &F,
) {
    let top_center = to_world([0.0, 0.0, z1]);
    let bot_center = to_world([0.0, 0.0, z0]);
    for ic in 0..circ_steps {
        let a0 = TAU * (ic as f64 / circ_steps as f64);
        let a1 = TAU * ((ic + 1) as f64 / circ_steps as f64);
        let t0 = to_world([r * a0.cos(), r * a0.sin(), z1]);
        let t1 = to_world([r * a1.cos(), r * a1.sin(), z1]);
        push_world_tri(out, [top_center, t0, t1], FREEFORM_PURPLE);
        let b0 = to_world([r * a0.cos(), r * a0.sin(), z0]);
        let b1 = to_world([r * a1.cos(), r * a1.sin(), z0]);
        push_world_tri(out, [bot_center, b1, b0], FREEFORM_PURPLE);
    }
}

fn push_cylinder_subdivision_lines<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    r: f64,
    (z0, z1): (f64, f64),
    d_faces: usize,
    h_faces: usize,
    capped: bool,
    to_world: &F,
) {
    let r_line = r * 1.003;
    let half_w = 0.025;
    // Vertical meridian lines for each circumferential face boundary.
    for ic in 0..d_faces {
        let angle = TAU * (ic as f64 / d_faces as f64);
        let x = r_line * angle.cos();
        let y = r_line * angle.sin();
        for iz in 0..h_faces {
            let za = z0 + (z1 - z0) * (iz as f64 / h_faces as f64);
            let zb = z0 + (z1 - z0) * ((iz + 1) as f64 / h_faces as f64);
            push_ribbon_segment(
                out,
                to_world([x, y, za]),
                to_world([x, y, zb]),
                half_w,
                SUBDIVISION_LINE_COLOR,
            );
        }
        if capped {
            push_ribbon_segment(
                out,
                to_world([0.0, 0.0, z1]),
                to_world([x, y, z1]),
                half_w,
                SUBDIVISION_LINE_COLOR,
            );
            push_ribbon_segment(
                out,
                to_world([0.0, 0.0, z0]),
                to_world([x, y, z0]),
                half_w,
                SUBDIVISION_LINE_COLOR,
            );
        }
    }
    // Horizontal latitude rings at each height subdivision boundary.
    let ring_segs = (d_faces * 4).clamp(16, 64);
    for iz in 0..=h_faces {
        let z = z0 + (z1 - z0) * (iz as f64 / h_faces as f64);
        for s in 0..ring_segs {
            let a0 = TAU * (s as f64 / ring_segs as f64);
            let a1 = TAU * ((s + 1) as f64 / ring_segs as f64);
            push_ribbon_segment(
                out,
                to_world([r_line * a0.cos(), r_line * a0.sin(), z]),
                to_world([r_line * a1.cos(), r_line * a1.sin(), z]),
                half_w,
                SUBDIVISION_LINE_COLOR,
            );
        }
    }
}

fn push_cylinder_symmetry_planes<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    r: f64,
    (z0, z1): (f64, f64),
    spec: &FreeformCylinderSpec,
    to_world: &F,
) {
    let span = r * 1.3;
    let margin = (z1 - z0) * 0.15;
    let zp0 = z0 - margin;
    let zp1 = z1 + margin;
    let z_mid = (z0 + z1) * 0.5;
    if spec.symmetry_x {
        push_world_quad(
            out,
            [
                to_world([0.0, -span, zp0]),
                to_world([0.0, span, zp0]),
                to_world([0.0, span, zp1]),
                to_world([0.0, -span, zp1]),
            ],
            CYLINDER_SYMMETRY_BLUE,
        );
    }
    if spec.symmetry_y {
        push_world_quad(
            out,
            [
                to_world([-span, 0.0, zp0]),
                to_world([span, 0.0, zp0]),
                to_world([span, 0.0, zp1]),
                to_world([-span, 0.0, zp1]),
            ],
            CYLINDER_SYMMETRY_BLUE,
        );
    }
    if spec.symmetry_z {
        push_world_quad(
            out,
            [
                to_world([-span, -span, z_mid]),
                to_world([span, -span, z_mid]),
                to_world([span, span, z_mid]),
                to_world([-span, span, z_mid]),
            ],
            CYLINDER_SYMMETRY_BLUE,
        );
    }
}

fn push_world_tri(out: &mut Vec<ViewportTriangle>, pts: [[f64; 3]; 3], color: [f32; 4]) {
    let p = pts.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]);
    out.push(ViewportTriangle {
        positions: p,
        normals: None,
        color,
        face_index: None,
    });
}
