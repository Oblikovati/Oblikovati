// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Gap 15 (boundary-touching UV notch cutouts) and Gap 16 (UV loop domain clipping) (#4253).

use super::uv_poly::{is_closed_uv_curve, pop_closing_dup};
use super::{TrimKeepRegion, trim_body_with_uv_loop, trim_surface_with_uv_loop};
use crate::surfacing::primary_surfaces::primitive_plane;

fn plane_100x100() -> crate::surfacing::primary_surfaces::NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 100.0, 100.0)
        .expect("100x100 plane")
}

#[test]
fn gap16_overshoot_uv_loop_clips_cleanly_to_unit_square() {
    let overshoot = [[-0.2, 0.25], [0.5, 0.25], [0.5, 0.75], [-0.2, 0.75]];
    let plane = plane_100x100();
    let trimmed = trim_surface_with_uv_loop(&plane, &overshoot, TrimKeepRegion::KeepInside)
        .expect("overshoot uvLoop must clip rather than reject");
    assert_eq!(trimmed.faces.len(), 1);
    assert_eq!(trimmed.faces[0].loops.len(), 1);
}

#[test]
fn gap16_completely_outside_uv_loop_returns_informative_error() {
    let plane = plane_100x100();
    let outside = [[1.5, 1.5], [2.0, 1.5], [2.0, 2.0], [1.5, 2.0]];
    let err = trim_surface_with_uv_loop(&plane, &outside, TrimKeepRegion::KeepInside)
        .expect_err("completely outside uvLoop must fail");
    let msg = err.to_string();
    assert!(
        msg.contains("does not intersect patch domain"),
        "expected informative domain error, got: {msg}"
    );
}

#[test]
fn gap15_boundary_touching_wheel_arch_notch_with_keep_outside() {
    let plane = plane_100x100();
    let arch_notch = [
        [0.0, 0.238],
        [0.25, 0.238],
        [0.4, 0.4],
        [0.4, 0.6],
        [0.25, 0.762],
        [0.0, 0.762],
    ];
    let trimmed = trim_surface_with_uv_loop(&plane, &arch_notch, TrimKeepRegion::KeepOutside)
        .expect("boundary-touching arch notch must succeed with keepOutside");
    assert_eq!(trimmed.faces.len(), 1);
    assert_eq!(trimmed.faces[0].loops.len(), 1);
}

#[test]
fn gap15_and_gap16_overshoot_arch_notch_and_chained_double_arch_plus_interior_hole() {
    let plane = plane_100x100();
    let front_arch = [[0.1, -0.1], [0.3, -0.1], [0.3, 0.25], [0.1, 0.25]];
    let after_front = trim_surface_with_uv_loop(&plane, &front_arch, TrimKeepRegion::KeepOutside)
        .expect("front arch");
    assert_eq!(after_front.faces.len(), 1);
    assert_eq!(after_front.faces[0].loops.len(), 1);

    let rear_arch = [[0.7, -0.05], [0.9, -0.05], [0.9, 0.25], [0.7, 0.25]];
    let after_both = trim_body_with_uv_loop(&after_front, &rear_arch, TrimKeepRegion::KeepOutside)
        .expect("chained rear arch");
    assert_eq!(after_both.faces.len(), 1);
    assert_eq!(after_both.faces[0].loops.len(), 1);

    let vent_hole = [[0.4, 0.5], [0.6, 0.5], [0.6, 0.75], [0.4, 0.75]];
    let after_vent = trim_body_with_uv_loop(&after_both, &vent_hole, TrimKeepRegion::KeepOutside)
        .expect("chained interior vent hole");
    assert_eq!(after_vent.faces.len(), 1);
    assert_eq!(after_vent.faces[0].loops.len(), 2);
}

#[test]
fn gap15_corner_notch_and_divide_builds_two_faces() {
    let plane = plane_100x100();
    let corner = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
    let divided =
        trim_surface_with_uv_loop(&plane, &corner, TrimKeepRegion::Divide).expect("divide corner");
    assert_eq!(divided.faces.len(), 2);
}

/// Each polygon is safe, also one with no vertex or one vertex (review of #4453).
#[test]
fn only_a_repeated_first_vertex_is_removed() {
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for (given, left) in [
        (vec![], 0),
        (vec![[0.0, 0.0]], 1),
        (vec![[0.0, 0.0], [0.0, 1e-9]], 1),
        (square.to_vec(), 4),
        ([&square[..], &[[1e-9, 0.0]]].concat(), 4),
    ] {
        let mut polygon = given.clone();
        pop_closing_dup(&mut polygon);
        assert_eq!(polygon, given[..left]);
    }
}

#[test]
fn a_closed_curve_has_four_points_or_more_and_equal_ends() {
    let plane = plane_100x100();
    let ring = [[0.2, 0.2], [0.8, 0.2], [0.5, 0.8], [0.2, 0.2]];
    assert!(is_closed_uv_curve(&ring, &plane));
    for open in [&ring[..0], &ring[..1], &ring[..3], &[ring[0]; 3]] {
        assert!(!is_closed_uv_curve(open, &plane), "{open:?}");
    }
}
