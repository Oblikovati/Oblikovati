// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 05 (Edit Block), 06 (Definition Properties), and 12 (Circle variant in Edit Block).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};

// Scenario 05
#[given("the sketch has a created block and a separate circle")]
fn given_block_and_circle(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[when("the user enter Edit Block, add an inner Center Point circle and finish")]
fn when_edit_block_add_circle_and_finish(world: &mut ApplicationWorld) {
    let row = world.run("Block1:1").center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.click_text("Edit Block");
    world.pump(Vec::new());
    assert_eq!(
        world.state().sketch_block.editing_block.as_deref(),
        Some("Block1")
    );
    world.click_text("Circle");
    world.pump(Vec::new());
    let center = world.sketch_pixel_of([0.6, 0.4]);
    let edge = world.sketch_pixel_of([0.8, 0.4]);
    world.click(center);
    world.pump(Vec::new());
    world.click(edge);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.click_text("Finish Sketch");
    world.pump(Vec::new());
    assert_eq!(world.state().sketch_block.editing_block, None);
}

#[then("selecting Block1:1 highlights its rectangle and new circle together")]
fn then_selecting_block1_highlights_both(world: &mut ApplicationWorld) {
    let row = world.run("Block1:1").center();
    world.click(diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    let browser = world.state().browser.expect("browser");
    let block_id = browser.block_instances[0].id;
    let selected = world.state().sketch_selection.entities;
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].1, block_id);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let def = session
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == "Block1")
        .unwrap();
    assert_eq!(def.geometry().lines().len(), 4);
    assert_eq!(def.geometry().circles().len(), 1);
}

#[then("the separate upper circle remains unselected")]
fn then_upper_circle_unselected(world: &mut ApplicationWorld) {
    let circle_id = world.edited_geometry().circles()[0].id;
    let selected = world.state().sketch_selection.entities;
    assert!(!selected.iter().any(|(_, id)| *id == circle_id));
}

// Scenario 06: Definition Properties
#[given("the Block1 definition and retained red Block1:2 instance are present")]
fn given_block1_and_red_instance(world: &mut ApplicationWorld) {
    world.expect_text("Blocks");
    world.expect_text("Block1:2");
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let placed = session.snapshot().sketches.get(edit.sketch).unwrap();
    let inst2 = placed
        .block_instances()
        .iter()
        .find(|b| b.ordinal() == Some(2))
        .expect("Block1:2");
    let color = inst2.color().expect("red override on Block1:2");
    assert_eq!((color.r, color.g, color.b), (255, 0, 0));
}

fn open_block1_definition_properties(world: &mut ApplicationWorld) {
    // Blocks branch is default-open; right-click the "Block1" definition row (not "Block1:1").
    let def_run = world.run("Block1");
    world.right_click(diagnostics::pointer_pixels(def_run.center()));
    world.pump(Vec::new());
    world.click_text("Properties");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Geometry Properties").is_some(),
        "expected Geometry Properties dialog"
    );
}

#[when("the user expand Blocks and open Properties on the Block1 definition")]
fn when_expand_blocks_open_properties(world: &mut ApplicationWorld) {
    world.expect_text("Blocks");
    open_block1_definition_properties(world);
}

#[then("Geometry Properties shows Varies... color and disabled Varies... scale")]
fn then_properties_shows_varies(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(
        text.matches("Varies...").count() >= 2,
        "expected Varies... for color and scale in {text:?}"
    );
}

#[then("Line Type and Line Weight are Default and Apply is disabled")]
fn then_type_weight_default_apply_disabled(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(text.contains("Default"), "got {text:?}");
    assert!(!button_enabled(world, "Geometry Properties", "Apply"));
}

#[when("the user select Cyan and click Apply")]
fn when_select_cyan_and_apply(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Geometry Properties", "LineColor");
    let combo = diagnostics::pointer_pixels([label.minimum[0] - 40., label.center()[1]]);
    world.click(combo);
    world.pump(Vec::new());
    world.click_text("Cyan");
    world.pump(Vec::new());
    assert!(button_enabled(world, "Geometry Properties", "Apply"));
    click_dialog_button(world, "Geometry Properties", "Apply");
}

#[then("the dialog stays open with Apply disabled")]
fn then_dialog_stays_open_apply_disabled(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Geometry Properties").is_some());
    assert!(!button_enabled(world, "Geometry Properties", "Apply"));
}

#[when("the user click Cancel and reopen Properties on the definition")]
fn when_cancel_and_reopen_definition_properties(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Geometry Properties", "Cancel");
    assert!(diagnostics::window_geometry("Geometry Properties").is_none());
    open_block1_definition_properties(world);
}

#[then("Line Color is Cyan")]
fn then_line_color_cyan(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(text.contains("Cyan"), "got {text:?}");
}

#[then("Scale is checked with enabled 1,00")]
fn then_scale_checked_enabled_one(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(
        text.contains("1.00") || text.contains("1,00"),
        "got {text:?}"
    );
    let state = world.state();
    let props = state
        .sketch_block
        .definition_properties
        .iter()
        .find(|p| p.name == "Block1")
        .expect("Block1 props");
    assert_eq!(props.scale, Some(1.0));
}

#[then("the placed block is still visibly red in the parent sketch view")]
fn then_placed_block_still_red(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let placed = session.snapshot().sketches.get(edit.sketch).unwrap();
    let inst2 = placed
        .block_instances()
        .iter()
        .find(|b| b.ordinal() == Some(2))
        .unwrap();
    let color = inst2.color().unwrap();
    assert_eq!((color.r, color.g, color.b), (255, 0, 0));
}

#[when("the user click Cancel, press Ctrl+Z and reopen definition Properties")]
fn when_cancel_undo_reopen_properties(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Geometry Properties", "Cancel");
    world.undo();
    world.pump(Vec::new());
    open_block1_definition_properties(world);
}

#[then("color and disabled scale show Varies... again")]
fn then_color_and_scale_varies_again(world: &mut ApplicationWorld) {
    then_properties_shows_varies(world);
}

#[then("the restored mixed properties dialog closes")]
fn then_mixed_properties_dialog_closes(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Geometry Properties").is_none());
}

fn open_circle_dropdown_and_choose(world: &mut ApplicationWorld, choice: &str) {
    let caption = world.run("Circle").clone();
    let arrow = if caption.text.ends_with('▼') {
        diagnostics::pointer_pixels([caption.maximum[0] - 2., caption.center()[1]])
    } else {
        let center = world
            .frame
            .runs
            .iter()
            .find(|r| {
                r.text == "▼"
                    && r.minimum[0] > caption.maximum[0]
                    && (r.center()[1] - caption.center()[1]).abs() < 6.
            })
            .expect("expected Circle dropdown arrow")
            .center();
        diagnostics::pointer_pixels(center)
    };
    world.click(arrow);
    world.pump(Vec::new());
    world.click_text(choice);
    world.pump(Vec::new());
}

// Scenario 12: Explicitly choose Center Point while editing a block
#[given("the user selects Tangent Circle, exits the command and opens Block1 in Edit Block")]
fn given_tangent_circle_then_edit_block(world: &mut ApplicationWorld) {
    open_circle_dropdown_and_choose(world, "Tangent Circle");
    assert_eq!(
        world.state().sketch_block.last_circle_tool,
        Some(oblikovati_gui::GuiSketchTool::TangentCircle)
    );
    world.escape();
    world.pump(Vec::new());
    let def_run = world.run("Block1");
    world.right_click(diagnostics::pointer_pixels(def_run.center()));
    world.pump(Vec::new());
    world.click_text("Edit Block");
    world.pump(Vec::new());
    assert!(world.app().owner.active_sketch_edit().is_some());
}

#[when("the user invoke the current Circle command and attempt a center click")]
fn when_invoke_current_circle_and_click_center(world: &mut ApplicationWorld) {
    world.click_text("Circle");
    world.pump(Vec::new());
    let center = world.sketch_pixel_of([0.6, 0.4]);
    world.click(center);
    world.pump(Vec::new());
}

#[then("the command requests a first line and no circle is created by that click")]
fn then_requests_first_line_no_circle(world: &mut ApplicationWorld) {
    let status = world.status_text();
    assert!(
        status.contains("firstline") || status.contains("line"),
        "expected first-line prompt in status {status:?}"
    );
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let def = session
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == "Block1")
        .unwrap();
    assert_eq!(def.geometry().circles().len(), 0);
}

#[when("the user press Escape and choose Circle then Center Point")]
fn when_escape_and_choose_center_point_circle(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_circle_dropdown_and_choose(world, "Center Point Circle");
}

#[when("the user click a center and circumference point inside the block")]
fn when_click_center_and_circumference(world: &mut ApplicationWorld) {
    let center = world.sketch_pixel_of([0.6, 0.4]);
    let edge = world.sketch_pixel_of([0.8, 0.4]);
    world.click(center);
    world.pump(Vec::new());
    world.click(edge);
    world.pump(Vec::new());
}

#[when("the user press Escape and Finish")]
fn when_escape_and_finish(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.click_text("Finish Sketch");
    world.pump(Vec::new());
}

#[then("the added circle remains in the block editing result")]
fn then_added_circle_remains_in_block(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_block.editing_block, None);
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap();
    let def = session
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == "Block1")
        .unwrap();
    assert_eq!(def.geometry().lines().len(), 4);
    assert_eq!(def.geometry().circles().len(), 1);
}
