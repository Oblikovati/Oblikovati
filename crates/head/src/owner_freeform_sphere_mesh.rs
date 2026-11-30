// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Sphere preview mesh, longitude/latitude subdivision curves, and blue symmetry planes (#3918).
use super::mesh::{
    FREEFORM_PURPLE, SUBDIVISION_LINE_COLOR, local_to_world, push_ribbon_segment, push_world_quad,
};
use oblikovati_model::{feature::freeform::FreeformSphereSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::f64::consts::{PI, TAU};

/// Translucent blue symmetry plane indicator color for Freeform Sphere.
pub(crate) const SPHERE_SYMMETRY_BLUE: [f32; 4] = [0.20, 0.52, 0.94, 0.52];

const SURFACE_LON_STEPS: usize = 24;
const SURFACE_LAT_STEPS: usize = 16;
const CURVE_SAMPLES: usize = 24;

/// Build triangles for a smooth purple Freeform Sphere, its subdivision lines, and blue symmetry planes.
pub(crate) fn build_freeform_sphere_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformSphereSpec,
) -> Vec<ViewportTriangle> {
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let r = spec.radius_cm;
    let mut out = Vec::with_capacity(SURFACE_LON_STEPS * SURFACE_LAT_STEPS * 2 + 512);
    push_sphere_surface(&mut out, r, to_world);
    push_sphere_subdivision_lines(&mut out, r, spec.longitude, spec.latitude, to_world);
    push_sphere_symmetry_planes(&mut out, spec, to_world);
    out
}

fn sphere_point(r: f64, theta: f64, phi: f64) -> [f64; 3] {
    let sin_phi = phi.sin();
    [
        r * sin_phi * theta.cos(),
        r * sin_phi * theta.sin(),
        r * phi.cos(),
    ]
}

fn push_sphere_surface<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    r: f64,
    to_world: F,
) {
    for ilat in 0..SURFACE_LAT_STEPS {
        let phi0 = PI * (ilat as f64 / SURFACE_LAT_STEPS as f64);
        let phi1 = PI * ((ilat + 1) as f64 / SURFACE_LAT_STEPS as f64);
        for ilon in 0..SURFACE_LON_STEPS {
            let th0 = TAU * (ilon as f64 / SURFACE_LON_STEPS as f64);
            let th1 = TAU * ((ilon + 1) as f64 / SURFACE_LON_STEPS as f64);
            let p00 = to_world(sphere_point(r, th0, phi0));
            let p10 = to_world(sphere_point(r, th1, phi0));
            let p11 = to_world(sphere_point(r, th1, phi1));
            let p01 = to_world(sphere_point(r, th0, phi1));
            push_world_quad(out, [p00, p01, p11, p10], FREEFORM_PURPLE);
        }
    }
}

fn push_sphere_subdivision_lines<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    r: f64,
    longitude: u32,
    latitude: u32,
    to_world: F,
) {
    let r_line = r * 1.003;
    let half_w = (r * 0.008).clamp(0.02, 0.06);
    let lon_count = longitude.clamp(1, 32) as usize;
    for k in 0..lon_count {
        let theta = TAU * (k as f64 / lon_count as f64);
        for s in 0..CURVE_SAMPLES {
            let phi0 = PI * (s as f64 / CURVE_SAMPLES as f64);
            let phi1 = PI * ((s + 1) as f64 / CURVE_SAMPLES as f64);
            let a = to_world(sphere_point(r_line, theta, phi0));
            let b = to_world(sphere_point(r_line, theta, phi1));
            push_ribbon_segment(out, a, b, half_w, SUBDIVISION_LINE_COLOR);
        }
    }
    let lat_count = latitude.clamp(1, 32) as usize;
    for k in 1..lat_count {
        let phi = PI * (k as f64 / lat_count as f64);
        for s in 0..CURVE_SAMPLES {
            let th0 = TAU * (s as f64 / CURVE_SAMPLES as f64);
            let th1 = TAU * ((s + 1) as f64 / CURVE_SAMPLES as f64);
            let a = to_world(sphere_point(r_line, th0, phi));
            let b = to_world(sphere_point(r_line, th1, phi));
            push_ribbon_segment(out, a, b, half_w, SUBDIVISION_LINE_COLOR);
        }
    }
}

fn push_sphere_symmetry_planes<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    spec: &FreeformSphereSpec,
    to_world: F,
) {
    let ext = spec.radius_cm * 1.25;
    if spec.symmetry_x {
        push_world_quad(
            out,
            [
                to_world([0.0, -ext, -ext]),
                to_world([0.0, ext, -ext]),
                to_world([0.0, ext, ext]),
                to_world([0.0, -ext, ext]),
            ],
            SPHERE_SYMMETRY_BLUE,
        );
    }
    if spec.symmetry_y {
        push_world_quad(
            out,
            [
                to_world([-ext, 0.0, -ext]),
                to_world([ext, 0.0, -ext]),
                to_world([ext, 0.0, ext]),
                to_world([-ext, 0.0, ext]),
            ],
            SPHERE_SYMMETRY_BLUE,
        );
    }
    if spec.symmetry_z {
        push_world_quad(
            out,
            [
                to_world([-ext, -ext, 0.0]),
                to_world([ext, -ext, 0.0]),
                to_world([ext, ext, 0.0]),
                to_world([-ext, ext, 0.0]),
            ],
            SPHERE_SYMMETRY_BLUE,
        );
    }
}
