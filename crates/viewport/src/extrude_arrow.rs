// SPDX-License-Identifier: GPL-2.0-only
//! 3D direction arrow gizmo mesh for active Extrude previews (#4193).
use crate::ViewportTriangle;
use std::f64::consts::TAU;

/// Bright gold/amber gizmo color that contrasts cleanly against preview solids.
pub const EXTRUDE_ARROW_COLOR: [f32; 4] = [0.98, 0.75, 0.14, 1.0];

const SEGMENTS: usize = 12;

/// Build 3D arrow gizmo triangles for the primary (and optional secondary) extrusion direction(s).
/// Example: `extrude_direction_arrow_triangles([[0., 0., 0.], [0., 0., 2.]], None)`.
pub fn extrude_direction_arrow_triangles(
    primary: [[f64; 3]; 2],
    secondary: Option<[[f64; 3]; 2]>,
) -> Vec<ViewportTriangle> {
    let mut triangles = arrow_mesh_for_segment(primary, EXTRUDE_ARROW_COLOR);
    if let Some(other) = secondary {
        triangles.extend(arrow_mesh_for_segment(other, EXTRUDE_ARROW_COLOR));
    }
    triangles
}

fn arrow_mesh_for_segment(segment: [[f64; 3]; 2], color: [f32; 4]) -> Vec<ViewportTriangle> {
    let [origin, tip] = segment;
    if !origin.into_iter().chain(tip).all(f64::is_finite) {
        return Vec::new();
    }
    let delta = sub(tip, origin);
    let len = norm(delta);
    if !len.is_finite() || len <= 1e-6 {
        return Vec::new();
    }
    let dir = scale(delta, 1.0 / len);
    let (u, w) = orthonormal_basis(dir);
    let head_len = (len * 0.28).clamp(0.15, (len * 0.65).max(0.15));
    let shaft_radius = (head_len * 0.14).max(0.02);
    let head_radius = shaft_radius * 2.6;
    let cone_tip = add(tip, scale(dir, head_len));

    let mut triangles = Vec::with_capacity(SEGMENTS * 4);
    append_cylinder_shaft(&mut triangles, origin, tip, u, w, shaft_radius, color);
    append_cone_head(&mut triangles, tip, cone_tip, dir, u, w, head_radius, color);
    triangles
}

fn append_cylinder_shaft(
    out: &mut Vec<ViewportTriangle>,
    start: [f64; 3],
    end: [f64; 3],
    u: [f64; 3],
    w: [f64; 3],
    radius: f64,
    color: [f32; 4],
) {
    for i in 0..SEGMENTS {
        let r0 = radial(u, w, i);
        let r1 = radial(u, w, i + 1);
        let a0 = add(start, scale(r0, radius));
        let a1 = add(start, scale(r1, radius));
        let b0 = add(end, scale(r0, radius));
        let b1 = add(end, scale(r1, radius));
        let n0 = to_f32(r0);
        let n1 = to_f32(r1);
        out.push(ViewportTriangle {
            positions: [to_f32(a0), to_f32(a1), to_f32(b1)],
            normals: Some([n0, n1, n1]),
            color,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [to_f32(a0), to_f32(b1), to_f32(b0)],
            normals: Some([n0, n1, n0]),
            color,
            face_index: None,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn append_cone_head(
    out: &mut Vec<ViewportTriangle>,
    base: [f64; 3],
    tip: [f64; 3],
    dir: [f64; 3],
    u: [f64; 3],
    w: [f64; 3],
    radius: f64,
    color: [f32; 4],
) {
    let head_len = norm(sub(tip, base));
    let slant_slope = if head_len > 1e-9 {
        radius / head_len
    } else {
        0.5
    };
    let back_normal = to_f32(scale(dir, -1.0));
    let tip_f32 = to_f32(tip);
    let base_f32 = to_f32(base);
    for i in 0..SEGMENTS {
        let r0 = radial(u, w, i);
        let r1 = radial(u, w, i + 1);
        let p0 = to_f32(add(base, scale(r0, radius)));
        let p1 = to_f32(add(base, scale(r1, radius)));
        let s0 = to_f32(normalize(add(r0, scale(dir, slant_slope))));
        let s1 = to_f32(normalize(add(r1, scale(dir, slant_slope))));
        let sm = to_f32(normalize(add(
            normalize(add(r0, r1)),
            scale(dir, slant_slope),
        )));
        out.push(ViewportTriangle {
            positions: [p0, p1, tip_f32],
            normals: Some([s0, s1, sm]),
            color,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [base_f32, p1, p0],
            normals: Some([back_normal; 3]),
            color,
            face_index: None,
        });
    }
}

fn radial(u: [f64; 3], w: [f64; 3], index: usize) -> [f64; 3] {
    let angle = TAU * (index % SEGMENTS) as f64 / SEGMENTS as f64;
    let (sin, cos) = angle.sin_cos();
    add(scale(u, cos), scale(w, sin))
}

fn orthonormal_basis(dir: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let reference = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = normalize(cross(dir, reference));
    let w = normalize(cross(dir, u));
    (u, w)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], factor: f64) -> [f64; 3] {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn normalize(a: [f64; 3]) -> [f64; 3] {
    let n = norm(a);
    if n > 1e-12 {
        scale(a, 1.0 / n)
    } else {
        [0., 0., 1.]
    }
}
fn to_f32(a: [f64; 3]) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn z_extents(triangles: &[ViewportTriangle]) -> (f32, f32) {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for tri in triangles {
            for pt in tri.positions {
                assert!(pt.iter().all(|v| v.is_finite()));
                lo = lo.min(pt[2]);
                hi = hi.max(pt[2]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn single_arrow_points_along_positive_and_flipped_directions() {
        let pos = extrude_direction_arrow_triangles([[0., 0., 0.], [0., 0., 2.]], None);
        assert_eq!(pos.len(), SEGMENTS * 4);
        let (lo, hi) = z_extents(&pos);
        assert!((lo - 0.0).abs() < 1e-4);
        assert!(
            hi > 2.2,
            "cone tip should protrude past cap at z=2, got {hi}"
        );

        let neg = extrude_direction_arrow_triangles([[0., 0., 0.], [0., 0., -2.]], None);
        assert_eq!(neg.len(), SEGMENTS * 4);
        let (lo, hi) = z_extents(&neg);
        assert!(
            lo < -2.2,
            "flipped cone tip should protrude past z=-2, got {lo}"
        );
        assert!((hi - 0.0).abs() < 1e-4);
    }

    #[test]
    fn symmetric_and_asymmetric_arrows_cover_both_directions() {
        let sym = extrude_direction_arrow_triangles(
            [[0., 0., 0.], [0., 0., 1.]],
            Some([[0., 0., 0.], [0., 0., -1.]]),
        );
        assert_eq!(sym.len(), SEGMENTS * 8);
        let (lo, hi) = z_extents(&sym);
        assert!(lo < -1.1 && hi > 1.1);
        assert!(
            (lo + hi).abs() < 1e-4,
            "symmetric arrows should be balanced"
        );

        let asym = extrude_direction_arrow_triangles(
            [[0., 0., 0.], [0., 0., 3.]],
            Some([[0., 0., 0.], [0., 0., -1.]]),
        );
        let (lo, hi) = z_extents(&asym);
        assert!(hi > 3.2 && lo < -1.1 && hi.abs() > lo.abs() * 2.0);
    }

    #[test]
    fn degenerate_or_non_finite_segments_produce_no_triangles() {
        assert!(extrude_direction_arrow_triangles([[0.; 3], [0.; 3]], None).is_empty());
        assert!(extrude_direction_arrow_triangles([[f64::NAN; 3], [0., 0., 1.]], None).is_empty());
    }
}
