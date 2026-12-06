// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn planes_include_only_evaluated_plane_results_in_identity_order() {
    let mut result = WorkGeometryEvaluation::default();
    result
        .datums
        .insert(FeatureId(9), WorkGeometryResult::Plane(SketchPlane::xz()));
    result
        .datums
        .insert(FeatureId(3), WorkGeometryResult::Point([0.; 3]));
    result
        .datums
        .insert(FeatureId(2), WorkGeometryResult::Plane(SketchPlane::xy()));
    let planes: Vec<_> = result.planes().collect();
    assert_eq!(
        planes,
        vec![
            (FeatureId(2), SketchPlane::xy()),
            (FeatureId(9), SketchPlane::xz())
        ]
    );
}
