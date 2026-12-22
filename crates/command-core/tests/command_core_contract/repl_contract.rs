// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `CommandRepl`, `InteractiveTool`, and `PropertyPanelSpec`.

use super::mock_tool::MockLineTool;
use oblikovati_api::{types::SKETCH_ENVIRONMENT, wire::SubmitCommandLineArgs};
use oblikovati_command_core::{
    CatalogState, CommandCatalog, CommandRepl, CommandSeverity, CustomViewId, InteractiveTool,
    PanelControlSpec, PanelLifecycleActions, PanelPreset, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{Dimension, Quantity};

#[test]
fn command_repl_drives_inline_tokens_relative_coords_repeat_escape_and_panel_spec() {
    let mut repl = CommandRepl::new(CommandCatalog::with_canonical_defaults());
    repl.register_tool_factory("Sketch.Line", || Box::new(MockLineTool::new()));

    assert!(repl.autocomplete("Sk").contains(&"Sketch.Line".to_owned()));

    // Sketch.Line is disabled until Sketch 2D environment is active, while Part commands work immediately.
    let blocked = repl.submit(&SubmitCommandLineArgs { line: "L".into() });
    assert!(blocked.error.contains("disabled"));
    let surf = repl.submit(&SubmitCommandLineArgs {
        line: "SURFSKIN".into(),
    });
    // The mock host registers no tool for this command, so the command must not report success.
    assert!(surf.error.contains("\"Surface.Skin\" is not available"));

    repl.catalog_mut().set_catalog_state(CatalogState {
        has_active_document: true,
        active_environment: SKETCH_ENVIRONMENT,
        has_selection: false,
        ..CatalogState::default()
    });

    let step1 = repl.submit(&SubmitCommandLineArgs {
        line: "L 0,0 10,0".into(),
    });
    assert!(step1.awaiting);
    assert!(step1.error.is_empty());
    assert!(step1.prompt.contains("Close/Undo"));

    let step2 = repl.submit(&SubmitCommandLineArgs {
        line: "@0,5 12".into(),
    });
    assert!(step2.awaiting);
    let closed = repl.submit(&SubmitCommandLineArgs { line: "C".into() });
    assert!(!closed.awaiting);
    assert!(closed.error.is_empty());
    assert!(repl.is_command_bar_focused());

    let repeated = repl.submit(&SubmitCommandLineArgs { line: "".into() });
    assert!(repeated.awaiting);
    assert_eq!(repl.active_tool().unwrap().command_id(), "Sketch.Line");

    let esc = repl.escape();
    assert!(!esc.awaiting);
    assert!(repl.is_command_bar_focused());
    assert!(
        repl.scrollback()
            .lines()
            .iter()
            .any(|e| e.severity == CommandSeverity::Warning)
    );

    let err = repl.submit(&SubmitCommandLineArgs {
        line: "NOSUCHCMD".into(),
    });
    assert!(!err.error.is_empty());
    assert!(!err.awaiting);

    let mut tool = MockLineTool::new();
    assert!(matches!(
        tool.on_viewport_pick(ToolPick::Point2D([1.0, 2.0])),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit(
            "length",
            PanelValue::Quantity(Quantity::new(5.0, Dimension::Length))
        ),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(tool.panel_spec().is_valid());

    let mut panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    panel.actions = PanelLifecycleActions::default();
    panel.presets.push(PanelPreset {
        name: "Default".into(),
        values: vec![("distance".into(), PanelValue::Expression("10 mm".into()))],
    });
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Shape".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::Selector {
                id: "profiles".into(),
                label: "Profiles".into(),
                kind: SelectorKind::Profile,
                min_count: 1,
                max_count: Some(2),
                selected_count: 0,
            },
            PanelControlSpec::QuantityInput {
                id: "distance".into(),
                label: "Distance".into(),
                dimension: Dimension::Length,
                expression: "".into(),
                parameter_menu: true,
            },
            PanelControlSpec::EnumChoice {
                id: "dir".into(),
                label: "Direction".into(),
                options: vec!["Default".into(), "Flipped".into()],
                selected: "Invalid".into(),
                radio: true,
            },
            PanelControlSpec::Toggle {
                id: "solid".into(),
                label: "Solid".into(),
                checked: true,
            },
            PanelControlSpec::TextInput {
                id: "name".into(),
                label: "Name".into(),
                value: "".into(),
                required: true,
            },
            PanelControlSpec::CustomView {
                id: "notes".into(),
                label: "Rich Text".into(),
                view_id: CustomViewId("RichTextEditor".into()),
            },
        ],
    });
    assert!(!panel.is_valid());
    assert_eq!(panel.validate().len(), 4);
}
