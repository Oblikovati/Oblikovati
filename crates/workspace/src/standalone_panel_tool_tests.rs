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
    use oblikovati_foundation::{Dimension as D, Quantity as Q};
    let pairs = [
        ("dist", PanelValue::Quantity(Q::new(2.5, D::Length))),
        ("ang", PanelValue::Quantity(Q::new(1.5, D::Angle))),
        ("cnt", PanelValue::Quantity(Q::new(6.0, D::Unitless))),
        ("raw", PanelValue::Expression("12 mm".into())),
    ];
    let map: std::collections::BTreeMap<String, PanelValue> =
        pairs.into_iter().map(|(k, v)| (k.into(), v)).collect();
    assert_eq!(expr_value(&map, "dist").as_deref(), Some("2.5 cm"));
    assert_eq!(expr_value(&map, "ang").as_deref(), Some("1.5 rad"));
    assert_eq!(expr_value(&map, "cnt").as_deref(), Some("6"));
    assert_eq!(expr_value(&map, "raw").as_deref(), Some("12 mm"));
}

#[derive(Default)]
struct ReplTestGuids(u64);

impl oblikovati_foundation::GuidSource for ReplTestGuids {
    fn generate(
        &mut self,
    ) -> Result<oblikovati_foundation::DocumentGuid, oblikovati_foundation::IdentityTransitionError>
    {
        self.0 += 1;
        let hex = format!("00000000-0000-4000-8000-{:012x}", self.0);
        let guid = hex.parse().unwrap();
        Ok(guid)
    }
}

#[test]
fn workspace_repl_mut_refreshes_live_part_tool_factories() {
    use oblikovati_api::wire::SubmitCommandLineArgs;
    use oblikovati_foundation::DocumentKind;
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ReplTestGuids::default();
    let doc_id = ws
        .create_document(DocumentKind::Part, "ReplPart", "0.170.0", &mut guids)
        .unwrap();
    ws.edit_part(doc_id, "AddParam", |doc| {
        doc.add_user_parameter("my_depth", "25 mm")?;
        Ok(())
    })
    .unwrap();
    let res = ws.repl_mut().submit(&SubmitCommandLineArgs {
        line: "EXTRUDE".into(),
    });
    assert!(res.error.is_empty(), "{res:?}");
    let edit = ws.edit_active_tool_field("distance", PanelValue::Expression("my_depth".into()));
    assert!(edit.error.is_empty(), "{edit:?}");
}

#[test]
fn build_edit_args_emits_empty_array_when_selector_cleared() {
    use crate::workspace_tool_commit::build_edit_args;
    let spec = sample_diagnostic_spec();
    let baseline = std::collections::BTreeMap::from([(
        "surfaces".to_owned(),
        PanelValue::Selection(vec!["body/0".into()]),
    )]);
    let values = std::collections::BTreeMap::from([(
        "surfaces".to_owned(),
        PanelValue::Selection(Vec::new()),
    )]);
    let args = build_edit_args(&spec, &values, &baseline);
    let obj = args.0.expect("cleared selector must emit edit args");
    assert_eq!(obj.get("surfaces"), Some(&serde_json::json!([])));
}
