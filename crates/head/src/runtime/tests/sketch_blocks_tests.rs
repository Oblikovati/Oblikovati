// SPDX-License-Identifier: GPL-2.0-only

//! Create Block, its browser rows, and Edit Block in the window (#4430).

use super::{
    sketch_tool_input_tests::{Runtime, click, entities, frame},
    sketch_transform_tests::{started, switch},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_gui::{
    GuiBrowserChoice, GuiConstraintDialogKind, GuiModelBrowser, GuiShellAction, GuiSketchLineStyle,
};

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    frame(rt);
    rt.build_frame_commands().browser.expect("a browser")
}

fn field(rt: &Runtime, wanted: &str) -> String {
    let spec = rt.active_tool_panel_spec().expect("an open tool");
    let mut controls = crate::runtime::sketch_tool_input::panel_controls(spec);
    let text = controls.find_map(|control| match control {
        PanelControlSpec::TextInput { label, value, .. } if label == wanted => Some(value),
        _ => None,
    });
    text.expect("the text field")
}

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = rt.workspace.active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

/// The line at the height 0 is in the block Block1, with its left end as the insertion point.
fn with_block() -> Runtime {
    let mut rt = started("Sketch.CreateBlock");
    assert_eq!(field(&rt, "Block Name"), "Block1");
    click(&mut rt, [1.0, 0.0]);
    assert_eq!(rt.workspace.selected_sketch_entities().len(), 1);
    switch(&mut rt, "insert_point", true);
    click(&mut rt, [0.0, 0.0]);
    rt.finish_sketch_tool(true);
    rt
}

#[test]
fn apply_makes_a_block_and_the_tool_proposes_the_next_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    assert_eq!(field(&rt, "Block Name"), "Block2");
    let rows = browser(&mut rt);
    assert!(rt.workspace.selected_sketch_entities().is_empty());
    assert_eq!(rows.block_definitions, ["Block1"]);
    assert_eq!(
        (rows.block_instances.len(), rows.block_instances[0].ordinal),
        (1, 1)
    );
    assert_eq!(entities(&mut rt, "line").len(), 1);
    rt.run_command_or_status("Edit.Undo");
    assert!(browser(&mut rt).block_definitions.is_empty());
    assert_eq!(entities(&mut rt, "line").len(), 2);
}

#[test]
fn a_used_name_opens_the_failure_window_and_the_tool_starts_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    click(&mut rt, [1.0, 1.0]);
    rt.apply_panel_field_change("text", PanelValue::Text("Block1".into()));
    rt.finish_sketch_tool(true);
    let shown = rt
        .build_frame_commands()
        .constraint_dialog
        .map(|it| it.kind);
    assert_eq!(shown, Some(GuiConstraintDialogKind::BlockNameUsed));
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    frame(&mut rt);
    assert_eq!(field(&rt, "Block Name"), "Block2");
    assert!(rt.workspace.selected_sketch_entities().is_empty());
    assert_eq!(browser(&mut rt).block_definitions, ["Block1"]);
}

#[test]
fn an_edited_block_returns_to_its_definition_before_the_sketch_closes() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    let block = browser(&mut rt).block_instances[0].id;
    choose(&mut rt, GuiBrowserChoice::EditBlock(block));
    assert!(rt.build_frame_commands().edits_sketch_block);
    assert_eq!(entities(&mut rt, "line").len(), 2);
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    assert!(!rt.build_frame_commands().edits_sketch_block);
    assert!(rt.active_sketch().is_some(), "the sketch stays open");
    assert_eq!(entities(&mut rt, "line").len(), 1);
    choose(&mut rt, GuiBrowserChoice::Block(block));
    assert_eq!(browser(&mut rt).selected_block_instances, [block]);
}

#[test]
fn a_block_that_the_user_selects_in_the_browser_has_the_selection_color() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    rt.escape_active_interaction();
    let block = browser(&mut rt).block_instances[0].id;
    choose(&mut rt, GuiBrowserChoice::Block(block));
    assert!(has_selected_curve(&rt));
    rt.workspace.clear_selection();
    assert!(!has_selected_curve(&rt));
}

/// The strokes at the cursor show a curve in the selection color.
fn has_selected_curve(rt: &Runtime) -> bool {
    let plane = oblikovati_command_core::SketchRenderPlane::XY;
    let strokes = rt.workspace.preview_sketch_click(None, plane, &[]);
    let palette = oblikovati_command_core::SketchOverlayPalette::default();
    let batch = strokes.expect("strokes").sample(0.001, &palette);
    batch.expect("samples").items.iter().any(|item| {
        use oblikovati_command_core::SketchRenderPrimitive as P;
        matches!(&item.primitive, P::Paths2D { color, .. } if *color == palette.selected)
    })
}

#[test]
fn the_properties_of_a_definition_are_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    let style = GuiSketchLineStyle {
        color: Some([0, 255, 255]),
        ..Default::default()
    };
    let document = rt.workspace.active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::SetBlockDefinitionStyle {
        document,
        name: "Block1".into(),
        style: style.clone(),
    });
    assert_eq!(browser(&mut rt).block_definition_styles["Block1"], style);
    rt.run_command_or_status("Edit.Undo");
    let styles = browser(&mut rt).block_definition_styles;
    assert_eq!(styles["Block1"], GuiSketchLineStyle::default());
}
