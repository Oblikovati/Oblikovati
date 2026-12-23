// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for angle parsing and Assembly Constraint panel wire requests (#4302).

use super::super::{
    assembly_constraint_requests::{constraint_request, linear_constraint_request},
    assembly_panels_helpers::spec_scalar_deg,
};
use oblikovati_api::wire::{
    ConstraintGeomRef, METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
};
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

fn geom(occurrence: u64) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence,
        entity: format!("face:{occurrence}"),
    }
}

#[test]
fn an_angle_in_degrees_goes_to_the_api_in_radians() {
    let mut spec = oblikovati_gui::AssemblyPanelKind::constraint_panel_spec(
        "Angle",
        oblikovati_command_core::ToolLaunchMode::Create,
    );
    let controls = spec.sections.iter_mut().flat_map(|s| &mut s.controls);
    for control in controls {
        if let PanelControlSpec::QuantityInput { id, expression, .. } = control
            && id == "offset"
        {
            *expression = "90 deg".into();
        }
    }
    let (method, payload, msg) = constraint_request(&spec, geom(1), geom(2)).unwrap();
    assert_eq!(method, METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE);
    assert_eq!(msg, "Placed Angle constraint");
    assert_close(
        payload["angle"].as_f64().unwrap(),
        std::f64::consts::FRAC_PI_2,
    );
}

#[test]
fn linear_constraint_requests_route_each_kind_to_its_wire_method() {
    let cases = [
        ("Mate", METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE),
        ("Flush", METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH),
        ("Tangent", METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT),
        ("Insert", METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT),
    ];
    for (kind, expected) in cases {
        let (method, payload, msg) =
            linear_constraint_request(kind, geom(1), geom(2), 0.5).unwrap();
        assert_eq!(method, expected, "{kind}");
        assert!(msg.contains(kind), "{kind}: {msg}");
        assert_eq!(payload["a"]["occurrence"], serde_json::json!(1));
    }
}
