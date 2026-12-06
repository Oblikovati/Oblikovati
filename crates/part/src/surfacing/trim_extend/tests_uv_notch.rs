// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Gap 15 (boundary-touching UV notch cutouts), Gap 16 (UV loop domain clipping),
//! and Gap 25 (`TrimReport` area & loop summary) (#4253).

use super::{
    TrimKeepRegion, clip_uv_polygon_to_unit_square, compute_trim_report, trim_body_with_uv_loop,
    trim_surface_with_uv_loop,
};
use crate::surfacing::primary_surfaces::primitive_plane;
use crate::surfacing::trim_extend::trim::signed_area_2d;

fn plane_100x100() -> crate::surfacing::primary_surfaces::NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 100.0, 100.0).expect("100x100 plane")
}

#[test]
fn gap16_overshoot_uv_loop_clips_cleanly_to_unit_square() {
    let overshoot = [[-0.2, 0.25], [0.5, 0.25], [0.5, 0.75], [-0.2, 0.75]];
    let clipped = clip_uv_polygon_to_unit_square(&overshoot);
    assert_eq!(clipped.len(), 4);
    assert!(
        clipped
            .iter()
            .all(|p| (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1])),
        "all clipped vertices must lie in [0, 1]^2: {clipped:?}"
    );
    let area = signed_area_2d(&clipped).abs();
    assert!(
        (area - 0.25).abs() < crate::tolerances::DIRECTION_TOL,
        "clipped [0, 0.5] x [0.25, 0.75] must have UV area 0.25, got {area}"
    );

    let plane = plane_100x100();
    let trimmed = trim_surface_with_uv_loop(&plane, &overshoot, TrimKeepRegion::KeepInside)
        .expect("overshoot uvLoop must clip rather than reject");
    assert_eq!(trimmed.faces.len(), 1);
    assert_eq!(trimmed.faces[0].loops.len(), 1);

    let report = compute_trim_report(&trimmed);
    assert_eq!(report.outer_loop_count, 1);
    assert_eq!(report.hole_loop_count, 0);
    assert!((report.untrimmed_area_mm2 - 10_000.0).abs() < 1.0);
    assert!(
        (report.trimmed_area_mm2 - 2_500.0).abs() < 50.0,
        "expected ~2500 mm², got {}",
        report.trimmed_area_mm2
    );
    assert!((report.kept_fraction - 0.25).abs() < 0.01);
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
    // Wheel-arch notch touching u = 0 (including [0.0, 0.238] from Gap 15 report).
    let arch_notch = [
        [0.0, 0.238],
        [0.25, 0.238],
        [0.4, 0.4],
        [0.4, 0.6],
        [0.25, 0.762],
        [0.0, 0.762],
    ];
    let arch_uv_area = signed_area_2d(&arch_notch).abs();

    let trimmed = trim_surface_with_uv_loop(&plane, &arch_notch, TrimKeepRegion::KeepOutside)
        .expect("boundary-touching arch notch must succeed with keepOutside");
    assert_eq!(trimmed.faces.len(), 1);
    // Subtracted into the outer boundary -> 1 notched outer loop, 0 interior holes.
    assert_eq!(trimmed.faces[0].loops.len(), 1);

    let report = compute_trim_report(&trimmed);
    assert_eq!(report.outer_loop_count, 1);
    assert_eq!(report.hole_loop_count, 0);
    let expected_kept = 1.0 - arch_uv_area;
    assert!(
        (report.kept_fraction - expected_kept).abs() < 0.02,
        "expected kept_fraction ~{expected_kept:.4}, got {:.4}",
        report.kept_fraction
    );
}

#[test]
fn gap15_and_gap16_overshoot_arch_notch_and_chained_double_arch_plus_interior_hole() {
    let plane = plane_100x100();

    // Front wheel arch overshooting v < 0: clips to u in [0.1, 0.3], v in [0.0, 0.25] (area 0.05).
    let front_arch = [[0.1, -0.1], [0.3, -0.1], [0.3, 0.25], [0.1, 0.25]];
    let after_front = trim_surface_with_uv_loop(&plane, &front_arch, TrimKeepRegion::KeepOutside)
        .expect("front arch");
    assert_eq!(after_front.faces.len(), 1);
    assert_eq!(after_front.faces[0].loops.len(), 1);

    // Chained rear wheel arch overshooting v < 0: u in [0.7, 0.9], v in [0.0, 0.25] (area 0.05).
    let rear_arch = [[0.7, -0.05], [0.9, -0.05], [0.9, 0.25], [0.7, 0.25]];
    let after_both =
        trim_body_with_uv_loop(&after_front, &rear_arch, TrimKeepRegion::KeepOutside)
            .expect("chained rear arch");
    assert_eq!(after_both.faces.len(), 1);
    assert_eq!(after_both.faces[0].loops.len(), 1);

    // Chained strictly interior hole (side vent): u in [0.4, 0.6], v in [0.5, 0.75] (area 0.05).
    let vent_hole = [[0.4, 0.5], [0.6, 0.5], [0.6, 0.75], [0.4, 0.75]];
    let after_vent = trim_body_with_uv_loop(&after_both, &vent_hole, TrimKeepRegion::KeepOutside)
        .expect("chained interior vent hole");
    assert_eq!(after_vent.faces.len(), 1);
    assert_eq!(after_vent.faces[0].loops.len(), 2);

    let report = compute_trim_report(&after_vent);
    assert_eq!(report.outer_loop_count, 1);
    assert_eq!(report.hole_loop_count, 1);
    // 1.0 - 0.05 - 0.05 - 0.05 = 0.85
    assert!(
        (report.kept_fraction - 0.85).abs() < 0.025,
        "expected kept_fraction ~0.85, got {}",
        report.kept_fraction
    );
}

#[test]
fn gap15_corner_notch_and_divide_preserve_total_area() {
    let plane = plane_100x100();
    let corner = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
    let divided =
        trim_surface_with_uv_loop(&plane, &corner, TrimKeepRegion::Divide).expect("divide corner");
    assert_eq!(divided.faces.len(), 2);
    let report = compute_trim_report(&divided);
    assert_eq!(report.outer_loop_count, 2);
    assert_eq!(report.hole_loop_count, 0);
    assert!(
        (report.kept_fraction - 1.0).abs() < 0.01,
        "Divide must preserve total surface area, got kept_fraction={}",
        report.kept_fraction
    );
}
