// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D spatial-sketch constraint solver joint alignment.

use crate::sketch::SketchEntityId;
use crate::spatial_sketch::solve::{align_one_spline_to_line, get_pt, spline_joint_cvs};
use crate::spatial_sketch::{
    SpatialSketchControlVertexSpline, SpatialSketchLine, SpatialSketchPoint, SpatialSketchRecipe,
};
use std::collections::BTreeSet;

fn pt(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}

/// Spline CVs 1..=3 with a line from CV 3 (the spline end) to point 4.
fn end_connected_recipe() -> SpatialSketchRecipe {
    SpatialSketchRecipe {
        points: vec![
            pt(1, [0.0, 3.0, 0.0]),
            pt(2, [1.0, 1.0, 0.0]),
            pt(3, [2.0, 0.0, 0.0]),
            pt(4, [4.0, 0.0, 0.0]),
        ],
        splines: vec![SpatialSketchControlVertexSpline {
            id: SketchEntityId(10),
            control_vertices: vec![SketchEntityId(1), SketchEntityId(2), SketchEntityId(3)],
            construction: false,
            polygon_visible: true,
            kind: Default::default(),
        }],
        lines: vec![SpatialSketchLine {
            id: SketchEntityId(20),
            endpoints: [SketchEntityId(3), SketchEntityId(4)],
            construction: false,
        }],
        ..Default::default()
    }
}

#[test]
fn spline_joint_uses_the_end_cv_the_line_shares() {
    let recipe = end_connected_recipe();
    let ends = [SketchEntityId(3), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
    let start_ends = [SketchEntityId(1), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), start_ends),
        Some((SketchEntityId(1), SketchEntityId(2)))
    );
}

/// Regression (PR #4371 review): an end-connected tangent moved the spline's first
/// interior CV and left the joint at the spline end untouched.
#[test]
fn end_connected_tangent_moves_the_cv_next_to_the_shared_end() {
    let mut recipe = end_connected_recipe();
    let fixed = BTreeSet::new();
    let moved =
        align_one_spline_to_line(&mut recipe, &fixed, SketchEntityId(10), SketchEntityId(20));
    assert!(moved > 0.0, "expected the CV next to the joint to move");
    let cv2 = get_pt(&recipe, SketchEntityId(2)).expect("cv 2");
    assert!(
        cv2[1].abs() < 1e-12,
        "CV 2 must lie on the line through the joint, got {cv2:?}"
    );
    assert_eq!(get_pt(&recipe, SketchEntityId(1)), Some([0.0, 3.0, 0.0]));
}
