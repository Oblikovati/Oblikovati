// SPDX-License-Identifier: GPL-2.0-only

//! Create Block, its browser rows, and Edit Block in the window (#4430).

use super::{
    sketch_tool_input_tests::{Runtime, click, entities, frame},
    sketch_transform_tests::{started, switch},
};
use crate::runtime::tests::call_wire;
use oblikovati_api::wire::METHOD_SKETCH_GET_ENTITY_FORMAT;
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_gui::{
    GuiBlockTarget, GuiBrowserChoice, GuiConstraintDialogKind, GuiModelBrowser, GuiShellAction,
    GuiSketchLineStyle,
};
use serde_json::json;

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
    rt.handle_shell_action(&GuiShellAction::SetBlockStyle {
        document,
        block: GuiBlockTarget::Definition("Block1".into()),
        style: style.clone(),
    });
    assert_eq!(browser(&mut rt).block_definition_styles["Block1"], style);
    rt.run_command_or_status("Edit.Undo");
    let styles = browser(&mut rt).block_definition_styles;
    assert_eq!(styles["Block1"], GuiSketchLineStyle::default());
}

fn style_block(rt: &mut Runtime, block: GuiBlockTarget, style: &GuiSketchLineStyle) {
    let document = rt.workspace.active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::SetBlockStyle {
        document,
        block,
        style: style.clone(),
    });
}

#[test]
fn the_properties_of_one_placed_block_do_not_change_its_definition() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    let id = browser(&mut rt).block_instances[0].id;
    let style = GuiSketchLineStyle {
        color: Some([255, 128, 64]),
        line_type: Some("Dashed".into()),
        weight: Some(1.19),
        scale: Some(0.0),
    };
    style_block(&mut rt, GuiBlockTarget::Instance(id), &style);
    let rows = browser(&mut rt);
    assert_eq!(rows.block_instances[0].style, style);
    assert_eq!(rows.block_definition_styles["Block1"].line_type, None);
    rt.run_command_or_status("Edit.Undo");
    let style = GuiSketchLineStyle::default();
    assert_eq!(browser(&mut rt).block_instances[0].style, style);
}

/// The row of a definition has the name, thus no window asks for it, and each click adds a block.
#[test]
fn place_block_from_a_definition_has_no_window_and_repeats() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    choose(&mut rt, GuiBrowserChoice::PlaceBlock("Block1".into()));
    assert!(!rt.shell().property_panel().is_open());
    assert!(rt.status_message.contains("block placement point"));
    for at in [[3.0, 3.0], [6.0, 3.0]] {
        click(&mut rt, at);
    }
    let ordinals = browser(&mut rt).block_instances.into_iter();
    assert_eq!(ordinals.map(|it| it.ordinal).collect::<Vec<_>>(), [1, 2, 3]);
    assert!(!rt.shell().property_panel().is_open());
    rt.escape_active_interaction();
    assert_eq!(rt.status_message, "Ready");
    rt.start_command("Sketch.PlaceBlock").expect("the command");
    assert!(rt.shell().property_panel().is_open());
}

#[test]
fn explode_replaces_the_block_with_its_curves_in_the_look_of_the_definition() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    let cyan = GuiSketchLineStyle {
        color: Some([0, 255, 255]),
        ..Default::default()
    };
    style_block(&mut rt, GuiBlockTarget::Definition("Block1".into()), &cyan);
    let id = browser(&mut rt).block_instances[0].id;
    let lines = entities(&mut rt, "line").len();
    choose(&mut rt, GuiBrowserChoice::ExplodeBlock(id));
    let rows = browser(&mut rt);
    assert!(rows.block_instances.is_empty());
    assert_eq!(rows.block_definitions, ["Block1"]);
    let left = entities(&mut rt, "line");
    assert_eq!(left.len(), lines + 1);
    let line = json!({"entityId": left.last().expect("a line")["id"]});
    let shown = call_wire(&mut rt, METHOD_SKETCH_GET_ENTITY_FORMAT, line);
    let color = &shown["format"]["overrideColor"];
    let channels = ["r", "g", "b"].map(|channel| color[channel].as_u64());
    assert_eq!(channels, [Some(0), Some(255), Some(255)], "{shown}");
    rt.run_command_or_status("Edit.Undo");
    assert_eq!(browser(&mut rt).block_instances.len(), 1);
}

#[test]
fn the_edit_of_a_definition_from_its_row_also_closes_the_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    rt.escape_active_interaction();
    choose(&mut rt, GuiBrowserChoice::EditBlockDefinition("Rib".into()));
    assert!(rt.status_message.contains("expected a placed block"));
    choose(
        &mut rt,
        GuiBrowserChoice::EditBlockDefinition("Block1".into()),
    );
    assert!(rt.edits_sketch_block());
    rt.finish_active_sketch_shell_action();
    assert!(!rt.edits_sketch_block());
    assert!(rt.active_sketch().is_none());
}

/// The entities of the sketch do not have the curves of a block, thus a click asks for the block.
#[test]
fn a_block_is_selected_at_its_curve_and_a_second_click_can_take_it_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    let id = browser(&mut rt).block_instances[0].id.0;
    let workspace = &mut rt.workspace;
    assert!(!workspace.select_sketch_block_at([1.0, 0.7], 0.1, false));
    assert!(workspace.select_sketch_block_at([1.0, 0.0], 0.1, false));
    assert_eq!(workspace.selected_sketch_blocks(), [id]);
    assert!(workspace.select_sketch_block_at([1.0, 0.0], 0.1, true));
    assert!(workspace.selected_sketch_blocks().is_empty());
}

#[test]
fn a_click_in_the_view_selects_the_block_and_a_free_place_clears_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_block();
    rt.escape_active_interaction();
    let id = browser(&mut rt).block_instances[0].id.0;
    click(&mut rt, [1.5, 0.0]);
    assert_eq!(rt.workspace.selected_sketch_blocks(), [id]);
    click(&mut rt, [1.5, -1.5]);
    assert!(rt.workspace.selected_sketch_blocks().is_empty());
}
