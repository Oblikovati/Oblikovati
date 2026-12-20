// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `StandalonePanelTool` validation, editing, picking, and cancellation (#4304).

use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
    ToolPick, ToolStepOutcome,
};

fn zebra_controls() -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::Selector {
            id: "surfaces".into(),
            label: "Surfaces".into(),
            kind: SelectorKind::Body,
            min_count: 1,
            max_count: None,
            selected_count: 0,
        },
        PanelControlSpec::Toggle {
            id: "vertical".into(),
            label: "Vertical".into(),
            checked: true,
        },
    ]
}

fn sample_diagnostic_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.ZebraAnalysis", "Zebra Analysis");
    spec.sections.push(PanelSection {
        id: "zebra".into(),
        title: "Zebra".into(),
        collapsed: false,
        controls: zebra_controls(),
    });
    spec
}

#[test]
fn standalone_tool_on_enter_reports_offending_diagnostics_until_valid() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let spec = sample_diagnostic_spec();
    ws.install_panel_spec_tool(spec, "Select bodies", ToolLaunchMode::Create);
    let tool = ws.state.repl.active_tool_mut().expect("active tool");
    let ToolStepOutcome::Rejected { reason } = tool.on_enter() else {
        panic!("expected Rejected when surfaces selector is empty");
    };
    assert!(
        reason.contains("Zebra Analysis") && reason.contains("surfaces"),
        "{reason}"
    );
    assert!(reason.contains("at least 1 selection(s)"), "{reason}");
    let pick = ToolPick::Entity {
        id: "body:0".into(),
        role: "body".into(),
    };
    let _ = tool.on_viewport_pick(pick);
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

#[test]
fn standalone_tool_edits_merge_defaults_reject_unknown_fields_and_cancel() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let spec = sample_diagnostic_spec();
    ws.install_panel_spec_tool(spec, "Select bodies", ToolLaunchMode::Create);
    let bad = ws.edit_active_tool_field("missingField", PanelValue::Toggle(false));
    assert!(bad.error.contains("missingField"), "{bad:?}");
    let ok = ws.edit_active_tool_field("vertical", PanelValue::Toggle(false));
    assert!(ok.error.is_empty(), "{ok:?}");
    let vals = ws.state.repl.active_tool().unwrap().commit_values();
    assert_eq!(vals.get("vertical"), Some(&PanelValue::Toggle(false)));
    let esc = ws.state.repl.escape();
    assert!(esc.error.is_empty(), "{esc:?}");
    assert!(ws.state.repl.active_tool().is_none());
}

#[test]
fn expr_value_preserves_canonical_units_for_quantity_values() {
    use crate::standalone_panel_tool::expr_value;
    use oblikovati_foundation::{Dimension, Quantity};
    use std::collections::BTreeMap;

    let mut values = BTreeMap::new();
    values.insert(
        "dist".into(),
        PanelValue::Quantity(Quantity::new(2.5, Dimension::Length)),
    );
    values.insert(
        "ang".into(),
        PanelValue::Quantity(Quantity::new(1.5, Dimension::Angle)),
    );
    values.insert(
        "cnt".into(),
        PanelValue::Quantity(Quantity::new(6.0, Dimension::Unitless)),
    );
    values.insert("raw".into(), PanelValue::Expression("12 mm".into()));
    assert_eq!(expr_value(&values, "dist").as_deref(), Some("2.5 cm"));
    assert_eq!(expr_value(&values, "ang").as_deref(), Some("1.5 rad"));
    assert_eq!(expr_value(&values, "cnt").as_deref(), Some("6"));
    assert_eq!(expr_value(&values, "raw").as_deref(), Some("12 mm"));
}
