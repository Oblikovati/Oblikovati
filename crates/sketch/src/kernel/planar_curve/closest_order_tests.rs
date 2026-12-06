// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn identical_roots_use_origin_and_residuals_as_total_tie_breaks() {
    let first = PlanarPickPoint {
        parameter: 0.,
        position: [0.; 2],
        distance: 1.,
        position_residual: 0.,
        stationarity_residual: None,
        origin: PlanarPickOrigin::Boundary,
    };
    let mut second = first;
    second.position_residual = precision::confusion();
    assert!(candidate_order(&first, &second).is_lt());
    second = first;
    second.stationarity_residual = Some(0.);
    assert!(candidate_order(&first, &second).is_lt());
    assert!(optional_residual_order(Some(0.), Some(precision::confusion())).is_lt());
    assert!(candidate_order(&first, &first).is_eq());
}
