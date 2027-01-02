// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 Step 6B-1 advanced surface tools (`advanced_ops`).

use super::*;
use crate::surfacing::{
    NurbsCurve3D, keypoint_curves::keypoint_circle, primary_surfaces::primitive_plane,
};

#[test]
fn set_planar_accepts_closed_planar_circle_and_rejects_non_planar() {
    let circle = keypoint_circle([1.0, 2.0, 3.0], [0.0, 0.0, 1.0], 2.5).expect("circle");
    let body = set_planar(&[circle], 1e-4).expect("planar circle body");
    assert_eq!(body.faces.len(), 1);
    assert_eq!(body.faces[0].loops.len(), 1);
    assert!(!body.faces[0].loops[0].uses.is_empty());

    // Non-planar closed loop should fail.
    let warped = NurbsCurve3D::from_cvs(
        1,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.5],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("warped");
    assert!(set_planar(&[warped], 1e-3).is_err());

    // Open curve should fail.
    let open = NurbsCurve3D::line([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    assert!(set_planar(&[open], 1e-3).is_err());
}

#[test]
fn offset_surface_preserves_degrees_knots_and_distances() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0).expect("plane");
    let off = offset_surface(&plane, 1.75).expect("offset plane");
    assert_eq!(off.u_degree, plane.u_degree);
    assert_eq!(off.v_degree, plane.v_degree);
    assert_eq!(off.u_knots, plane.u_knots);
    assert_eq!(off.v_knots, plane.v_knots);
    for &u in &[0.0, 0.5, 1.0] {
        for &v in &[0.0, 0.5, 1.0] {
            let p0 = plane.eval(u, v);
            let p1 = off.eval(u, v);
            assert!((p1[2] - p0[2] - 1.75).abs() < 1e-11);
        }
    }
}
