// SPDX-License-Identifier: GPL-2.0-only
//! The moves, turns and flips of a section plane (#4429).

use super::*;

fn on_top() -> SectionPlaneDraft {
    SectionPlaneDraft::on_axes([[1.0, 2.0, 3.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]])
}

fn assert_near(found: [f64; 3], expected: [f64; 3]) {
    let apart = Vec3::norm(Vec3::sub(found, expected));
    assert!(apart < 1.0e-12, "expected {expected:?}, got {found:?}");
}

#[test]
fn a_larger_offset_goes_into_the_shown_part() {
    let moved = SectionPlaneDraft {
        offset_mm: 5.0,
        ..on_top()
    };
    let [origin, normal, _] = moved.to_transformed_axes();
    assert_near(origin, [1.0, 2.0, 2.5]);
    assert_near(normal, [0.0, 0.0, 1.0]);
}

/// Flip moved a plane with an offset to the other side of the picked face.
#[test]
fn flip_changes_the_side_and_keeps_the_place() {
    let plain = SectionPlaneDraft {
        offset_mm: 5.0,
        angle_deg: 30.0,
        ..on_top()
    };
    let flipped = SectionPlaneDraft {
        flipped: true,
        ..plain
    };
    let [[origin, normal, u_axis], flipped] =
        [plain.to_transformed_axes(), flipped.to_transformed_axes()];
    assert_near(flipped[0], origin);
    assert_near(flipped[1], normal.map(|cell| -cell));
    assert_near(flipped[2], u_axis);
}

#[test]
fn the_outline_is_in_the_plane_and_the_ring_is_around_the_turn_axis() {
    let turned = SectionPlaneDraft {
        angle_deg: 30.0,
        ..on_top()
    };
    let [origin, normal, u_axis] = turned.to_transformed_axes();
    for corner in turned.outline([4.0, 4.0, 4.0], 2.0) {
        assert!(Vec3::dot(Vec3::sub(corner, origin), normal).abs() < 1.0e-12);
    }
    let axis = Vec3::cross(normal, u_axis);
    for point in turned.turn_ring(2.0) {
        let arm = Vec3::sub(point, origin);
        assert!(Vec3::dot(arm, axis).abs() < 1.0e-12);
        assert!((Vec3::norm(arm) - 2.0).abs() < 1.0e-12);
    }
}
