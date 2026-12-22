// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for drawing source-parameter unit scaling (#4301).

use super::assembly_drawing::scaled_source_params;
use oblikovati_api::types::USER_PARAM;
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;

fn sheet_at_scale(scale: f64) -> ParameterSheet {
    let units = UnitsOfMeasure::default()
        .with_working_scale(scale)
        .unwrap_or_else(|e| panic!("working scale {scale}: {e}"));
    let mut sheet = ParameterSheet::new(units);
    sheet
        .insert_value(
            1,
            "width",
            USER_PARAM,
            Quantity::new(20.0, Dimension::Length),
        )
        .unwrap();
    sheet
        .insert_value(
            2,
            "count",
            USER_PARAM,
            Quantity::new(4.0, Dimension::Unitless),
        )
        .unwrap();
    sheet
}

fn value_of(params: &[(String, Quantity)], name: &str) -> f64 {
    params
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, q)| q.value)
        .unwrap_or_else(|| panic!("expected source parameter {name:?} in {params:?}"))
}

#[test]
fn length_source_params_are_scaled_by_working_scale() {
    let params = scaled_source_params(&sheet_at_scale(0.1));
    assert!(
        (value_of(&params, "width") - 2.0).abs() < 1e-12,
        "{params:?}"
    );
}

#[test]
fn non_length_source_params_keep_their_value() {
    let params = scaled_source_params(&sheet_at_scale(0.1));
    assert!(
        (value_of(&params, "count") - 4.0).abs() < 1e-12,
        "{params:?}"
    );
}

#[test]
fn unit_working_scale_leaves_lengths_unchanged() {
    let params = scaled_source_params(&sheet_at_scale(1.0));
    assert!(
        (value_of(&params, "width") - 20.0).abs() < 1e-12,
        "{params:?}"
    );
}
