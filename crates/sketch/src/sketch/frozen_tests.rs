// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn absent_fixed_points_are_refused_and_conflict_classification_is_order_independent() {
    assert!(
        fixed_point_column(&Sketch2D::default(), SketchEntityId(9))
            .unwrap_err()
            .to_string()
            .contains("SketchEntityId(9)")
    );
    for values in [[2., 3., 2.], [3., 2., 2.], [2., 2., 3.]] {
        let mut targets = CoordinateTargets::new();
        for value in values {
            record_coordinate(&mut targets, 0, value);
        }
        assert_eq!(targets[&0], None);
    }
}
