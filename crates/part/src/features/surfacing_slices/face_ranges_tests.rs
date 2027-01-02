// SPDX-License-Identifier: GPL-2.0-only
//! Numbers of faces outside their limits in the panels of the freeform primitives (#4405).
use crate::features::{PartFeatureKind as Kind, registry::spec_for, tool::PartInteractiveTool};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode, ToolStepOutcome};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// The value that the panel has after the user typed a text.
fn after_edit(kind: Kind, field: &str, typed: &str) -> PanelValue {
    let sheet = ParameterSheet::new(UnitsOfMeasure::default());
    let create = ToolLaunchMode::Create;
    let mut tool = PartInteractiveTool::new(spec_for(kind), create, BTreeMap::new(), sheet);
    let done = tool.on_panel_edit(field, PanelValue::Expression(typed.into()));
    let is_refused = matches!(done, ToolStepOutcome::Rejected { .. });
    assert_eq!(is_refused, typed == "many", "{done:?}");
    tool.commit_values()[field].clone()
}

#[test]
fn a_number_outside_the_limits_goes_to_the_nearest_limit() {
    for (kind, field, typed, expected) in [
        (Kind::FreeformCylinder, "around", "2", "3"),
        (Kind::FreeformCylinder, "around", "12", "12"),
        (Kind::FreeformCylinder, "along", "0", "1"),
        (Kind::FreeformTorus, "along", "1", "3"),
        (Kind::FreeformSphere, "along", "100", "64"),
        (Kind::FreeformBox, "faces", "-4", "1"),
        (Kind::FreeformPlane, "faces", "65", "64"),
        (Kind::FreeformPlane, "faces", "many", "many"),
    ] {
        let expected = PanelValue::Expression(expected.into());
        assert_eq!(after_edit(kind, field, typed), expected, "{kind:?} {field}");
    }
}
