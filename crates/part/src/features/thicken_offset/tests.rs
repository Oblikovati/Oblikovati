// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the Thicken / Offset vertical slice (#4432).

use super::*;
use crate::features::shown_fields::refusal;

#[test]
fn hydrate_approx_formats_specified_percent_with_percent_sign_and_triggers_refusal() {
    let mut recipe = base_thicken_recipe(
        (vec![1], vec![vec![2]]),
        (
            ThickenOutputMode::Surface,
            0.1,
            ThickenDirection::Positive,
            ThickenBoolean::Join,
        ),
    );
    recipe.allow_approximation = true;
    recipe.approximation_tolerance = ThickenApproximationTolerance::Specified;
    recipe.approximation_percent = Some(1.0);
    let values = hydrate_approx(&recipe);
    assert_eq!(
        values.get("approx_tolerance"),
        Some(&PanelValue::Choice("Specified".into()))
    );
    assert_eq!(
        values.get("approx_percent"),
        Some(&PanelValue::Expression("1.0 %".into()))
    );
    let params = ParameterSheet::new(Default::default());
    assert!(refusal(COMMAND, "approx_percent", &values, &params).is_some());
}
