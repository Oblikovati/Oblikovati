// SPDX-License-Identifier: GPL-2.0-only
//! The angle fields of the assembly panels (#4302).

use super::super::assembly_panels_helpers::spec_scalar_deg;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

fn angle_spec(expression: &str) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Assembly.Test", "Test");
    spec.sections = vec![PanelSection {
        id: "s".into(),
        title: "S".into(),
        collapsed: false,
        controls: vec![PanelControlSpec::QuantityInput {
            id: "angle".into(),
            label: "Angle".into(),
            dimension: Dimension::Angle,
            expression: expression.into(),
            parameter_menu: false,
        }],
    }];
    spec
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn spec_scalar_deg_reads_degrees_radians_and_bare_values_as_degrees() {
    assert_close(
        spec_scalar_deg(&angle_spec("30 deg"), "angle").unwrap(),
        30.0,
    );
    let half_pi = format!("{} rad", std::f64::consts::FRAC_PI_2);
    assert_close(
        spec_scalar_deg(&angle_spec(&half_pi), "angle").unwrap(),
        90.0,
    );
    assert_close(spec_scalar_deg(&angle_spec("45"), "angle").unwrap(), 45.0);
    assert_close(
        spec_scalar_deg(&angle_spec(" -12.5deg "), "angle").unwrap(),
        -12.5,
    );
}

#[test]
fn spec_scalar_deg_defaults_missing_controls_and_rejects_garbage() {
    assert_close(
        spec_scalar_deg(&angle_spec("10 deg"), "other").unwrap(),
        0.0,
    );
    let err = spec_scalar_deg(&angle_spec("ten deg"), "angle").unwrap_err();
    assert!(err.contains("\"ten deg\""), "error must quote input: {err}");
}
