// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn directional_spans_cover_only_the_selected_side_of_the_sketch() {
    let bounds = [-1., -1., -3., 1., 1., 5.];
    let plane = SketchPlane::xy();
    let positive = normal_span(bounds, plane, ThroughAllDirection::Positive, 1e-6).unwrap();
    assert_eq!(positive.0, 0.);
    assert!(positive.1 > 5. && positive.1 < 5.01);
    let negative = normal_span(bounds, plane, ThroughAllDirection::Negative, 1e-6).unwrap();
    assert_eq!(negative.0, 0.);
    assert!(negative.1 < -3. && negative.1 > -3.01);
    let both = normal_span(bounds, plane, ThroughAllDirection::Symmetric, 1e-6).unwrap();
    assert!(both.0 < -3.);
    assert!(both.0 + both.1 > 5.);
    assert!(
        normal_span(
            [-1., -1., -3., 1., 1., -1.],
            plane,
            ThroughAllDirection::Positive,
            1e-6,
        )
        .is_err()
    );
}
