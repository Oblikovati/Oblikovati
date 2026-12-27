// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P4 #4259: 3D FFD lattice rig and global space deformers.

use super::{DeformError, LatticeFfdBox, SpaceDeformer, apply_space_deformer_to_surface};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use std::f64::consts::FRAC_PI_2;

fn sample_bicubic_plane_patch() -> NurbsSurfacePatch {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut grid = Vec::new();
    for iu in 0..4 {
        let x = iu as f64 * (10.0 / 3.0);
        let mut row = Vec::new();
        for iv in 0..4 {
            let y = iv as f64 * (10.0 / 3.0);
            row.push([x, y, 0.0]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("valid bicubic plane")
}

#[test]
fn ffd_identity_lattice_matches_input_points_within_1e_12() {
    let ffd = LatticeFfdBox::from_bounds([-2.0, 1.0, -5.0], [8.0, 11.0, 5.0], 3, 4, 5)
        .expect("valid lattice");
    let test_points = [
        [-2.0, 1.0, -5.0],
        [8.0, 11.0, 5.0],
        [3.0, 6.0, 0.0],
        [0.5, 3.7, -1.2],
        [7.25, 9.8, 4.1],
    ];
    for p in test_points {
        let q = ffd.eval_point(p);
        let err = vec3::dist(p, q);
        assert!(err < 1e-12, "identity FFD error {err:.3e} for point {p:?}");
        assert_eq!(ffd.deform_point(p), q);
    }
}

#[test]
fn ffd_crown_deformation_lifts_nurbs_patch_center_and_anchors_corners() {
    let patch = sample_bicubic_plane_patch();
    let mut ffd =
        LatticeFfdBox::from_bounds([0.0, 0.0, -1.0], [10.0, 10.0, 1.0], 3, 3, 2).expect("lattice");
    ffd.move_lattice_point(1, 1, 0, [0.0, 0.0, 4.0])
        .expect("move bottom center");
    ffd.move_lattice_point(1, 1, 1, [0.0, 0.0, 4.0])
        .expect("move top center");

    let deformed = ffd.deform_surface(&patch).expect("deform surface");
    assert_eq!(deformed.u_degree, patch.u_degree);
    assert_eq!(deformed.v_degree, patch.v_degree);
    assert_eq!(deformed.u_knots, patch.u_knots);
    assert_eq!(deformed.v_knots, patch.v_knots);
    assert_eq!(deformed.weights, patch.weights);

    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let orig = patch.eval(u, v);
        let def = deformed.eval(u, v);
        assert!(vec3::dist(orig, def) < 1e-12, "corner ({u},{v}) moved");
    }

    let center = deformed.eval(0.5, 0.5);
    assert!(
        (center[2] - 4.0 / 9.0).abs() < 1e-12,
        "expected analytic crown lift 4/9 at patch center, got z={}",
        center[2]
    );
    assert!((center[0] - 5.0).abs() < 1e-12);
    assert!((center[1] - 5.0).abs() < 1e-12);
}

#[test]
fn ffd_rejects_invalid_bounds_orders_and_indices() {
    assert!(matches!(
        LatticeFfdBox::from_bounds([0.0; 3], [0.0, 1.0, 1.0], 2, 2, 2),
        Err(DeformError::InvalidInput(_))
    ));
    assert!(matches!(
        LatticeFfdBox::from_bounds([0.0; 3], [1.0; 3], 1, 2, 2),
        Err(DeformError::InvalidInput(_))
    ));
    let mut ffd = LatticeFfdBox::from_bounds([0.0; 3], [1.0; 3], 2, 2, 2).expect("lattice");
    assert!(matches!(
        ffd.move_lattice_point(2, 0, 0, [0.0; 3]),
        Err(DeformError::IndexOutOfBounds { .. })
    ));
}

#[test]
fn space_deformers_bend_twist_taper_stretch_preserve_nurbs_structure() {
    let patch = sample_bicubic_plane_patch();

    let bend = SpaceDeformer::Bend {
        axis: [1.0, 0.0, 0.0],
        bend_dir: [0.0, 0.0, 1.0],
        origin: [0.0, 0.0, 0.0],
        angle_rad: FRAC_PI_2 / 10.0,
    };
    let bent_patch = apply_space_deformer_to_surface(&patch, &bend).expect("bend surface");
    assert_eq!(bent_patch.u_knots, patch.u_knots);
    assert_eq!(bent_patch.v_knots, patch.v_knots);
    assert!(bent_patch.eval(1.0, 0.5)[2] > 1.0);

    let twist = SpaceDeformer::Twist {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        rate_rad_per_unit: FRAC_PI_2 / 10.0,
    };
    let twisted_patch = apply_space_deformer_to_surface(&patch, &twist).expect("twist surface");
    assert_eq!(twisted_patch.u_degree, patch.u_degree);
    assert!((twisted_patch.eval(1.0, 1.0)[2] - 10.0).abs() < 1e-12);

    let taper = SpaceDeformer::Taper {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        factor_per_unit: -0.05,
    };
    let tapered_patch = apply_space_deformer_to_surface(&patch, &taper).expect("taper surface");
    assert!((tapered_patch.eval(1.0, 1.0)[1] - 5.0).abs() < 1e-12);

    let stretch = SpaceDeformer::Stretch {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        scale: 2.0,
    };
    let stretched_patch =
        apply_space_deformer_to_surface(&patch, &stretch).expect("stretch surface");
    assert!(vec3::dist(stretched_patch.eval(1.0, 1.0), [20.0, 10.0, 0.0]) < 1e-12);
}
