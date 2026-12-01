// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 07, 08, 09, and 10 (custom name, duplicate failure, empty name + 259/262 DOF).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};

// Scenario 07
#[given("Create Block is open and proposes Block2 with an empty Description")]
fn given_create_block_proposes_block2(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    let text = world.window_text("Create Block");
    assert!(text.contains("Block2"), "got {text:?}");
}

#[when("the user select the separate circle")]
fn when_select_separate_circle(world: &mut ApplicationWorld) {
    click_circle(world, 0);
}

#[when("the user replace Block Name with a and enter Description x")]
fn when_replace_name_a_desc_x(world: &mut ApplicationWorld) {
    type_into_field_left_of_label(world, "Create Block", "BlockName", "a");
    type_into_field_left_of_label(world, "Create Block", "Description", "x");
}

#[when("the user clicks Cancel and reopen Create Block")]
fn when_clicks_cancel_and_reopen(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Create Block", "Cancel");
    assert!(diagnostics::window_geometry("Create Block").is_none());
    open_create_block_dialog(world);
}

#[then("Block Name is Block2 and Description is empty")]
fn then_name_block2_desc_empty(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Block");
    assert!(text.contains("Block2"), "got {text:?}");
    assert!(!text.contains("Descriptionx"), "got {text:?}");
}

#[then("no geometry is selected and OK and Apply are disabled")]
fn then_no_geometry_ok_apply_disabled(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
    assert!(!button_enabled(world, "Create Block", "OK"));
    assert!(!button_enabled(world, "Create Block", "Apply"));
}

#[then("no a definition or a:1 instance was created")]
fn then_no_a_created(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_block_names.iter().any(|n| n == "a"));
    world.expect_no_text("a:1");
}

// Scenario 08
#[given("Create Block is open with the separate circle selected")]
fn given_create_block_open_circle_selected(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    click_circle(world, 0);
    assert!(button_enabled(world, "Create Block", "OK"));
}

#[then("definition a appears under Blocks and a:1 appears under Sketch1")]
fn then_def_a_and_a_1_appear(world: &mut ApplicationWorld) {
    world.expect_text("Blocks");
    world.expect_text("a:1");
    assert!(world.state().sketch_block_names.iter().any(|n| n == "a"));
}

#[then("both a browser entries disappear and the parent circle remains visible")]
fn then_a_entries_disappear_circle_visible(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_block_names.iter().any(|n| n == "a"));
    world.expect_no_text("a:1");
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("definition a and instance a:1 return")]
fn then_a_and_a_1_return(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_block_names.iter().any(|n| n == "a"));
    world.expect_text("a:1");
}

#[then("the accepted circle appearance returns")]
fn then_accepted_circle_returns(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 0);
}

// Scenario 09: Duplicate name failure
#[given("definitions Block1 and a and their instances already exist")]
fn given_block1_and_a_exist(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_block_names, ["Block1", "a"]);
    world.expect_text("Block1:1");
    world.expect_text("a:1");
}

#[when("the user open Create Block and select the lower-right circle")]
fn when_open_create_block_select_lower_right(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    click_circle(world, 0);
}

#[when("the user replaces the Block3 proposal with a and click Apply")]
fn when_replace_block3_with_a_apply(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Block");
    assert!(
        text.contains("Block3"),
        "expected Block3 proposal in {text:?}"
    );
    type_into_field_left_of_label(world, "Create Block", "BlockName", "a");
    click_dialog_button(world, "Create Block", "Apply");
}

#[then("an owned failure window says Failed to create a block from sketch entities")]
fn then_failure_window_says_failed(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Block Failure").is_some(),
        "expected Create Block Failure window"
    );
    let text = world.window_text("Create Block Failure");
    assert!(
        text.contains("Failedtocreateablockfromsketchentities"),
        "got {text:?}"
    );
}

#[when("the user expand the failure tree")]
fn when_expand_failure_tree(world: &mut ApplicationWorld) {
    let node = world.run_in_window("Create Block Failure", "Details");
    world.click(diagnostics::pointer_pixels(node.center()));
    world.pump(Vec::new());
}

#[then("the detail says The new name is already used")]
fn then_detail_says_name_used(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Block Failure");
    assert!(text.contains("Thenewnameisalreadyused"), "got {text:?}");
}

#[when("the user click Cancel in the failure window")]
fn when_cancel_failure_window(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Create Block Failure", "Cancel");
    assert!(diagnostics::window_geometry("Create Block Failure").is_none());
}

#[then("Create Block resets to Block3 with empty Description and no selection")]
fn then_create_block_resets_block3(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Block");
    assert!(text.contains("Block3"), "got {text:?}");
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[then("OK and Apply are disabled and existing a and a:1 remain")]
fn then_disabled_and_a_remains(world: &mut ApplicationWorld) {
    assert!(!button_enabled(world, "Create Block", "OK"));
    assert!(!button_enabled(world, "Create Block", "Apply"));
    assert_eq!(world.state().sketch_block_names, ["Block1", "a"]);
    world.expect_text("a:1");
}

// Scenario 10: Empty name through Apply + 259/262 DOF
#[given("the user sets the separate lower-right circle color to red")]
fn given_set_lower_right_circle_red(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let circle_id = world.edited_geometry().circles()[0].id;
    world
        .app()
        .owner
        .document_commands(edit.document)
        .run("Color lower-right circle red", |snapshot, _| {
            let format = oblikovati_api::types::SketchEntityFormat {
                override_color: oblikovati_api::types::Color {
                    r: 255,
                    g: 0,
                    b: 0,
                    opacity: 1.0,
                    source: oblikovati_api::types::OVERRIDE_COLOR_SOURCE,
                },
                ..Default::default()
            };
            snapshot
                .sketches
                .set_entity_format(edit.sketch, circle_id, format)
        })
        .unwrap();
    world.pump(Vec::new());
    world.expect_dimensions_needed(259);
}

#[given("the user opens Create Block and selects that circle")]
fn given_open_create_block_select_that_circle(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    click_circle(world, 0);
}

#[when("the user select all Block Name text and press BackSpace")]
fn when_clear_block_name(world: &mut ApplicationWorld) {
    type_into_field_left_of_label(world, "Create Block", "BlockName", "");
}

#[then("Block Name is empty and OK and Apply remain enabled")]
fn then_name_empty_ok_apply_enabled(world: &mut ApplicationWorld) {
    assert!(button_enabled(world, "Create Block", "OK"));
    assert!(button_enabled(world, "Create Block", "Apply"));
}

#[then("a blank-labeled definition and an instance labeled :1 appear")]
fn then_blank_def_and_colon_1_appear(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_block_names
            .iter()
            .any(|n| n.is_empty())
    );
    world.expect_text(":1");
}

#[then("the dialog stays open proposing Block4 with cleared selection and Description")]
fn then_dialog_open_proposing_block4(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Block").is_some());
    let text = world.window_text("Create Block");
    assert!(text.contains("Block4"), "got {text:?}");
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[then("the status shows 262 dimensions needed")]
fn then_status_262(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(262);
}

#[then("the dialog closes and the blank definition and :1 instance remain")]
fn then_dialog_closes_blank_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Block").is_none());
    assert!(
        world
            .state()
            .sketch_block_names
            .iter()
            .any(|n| n.is_empty())
    );
    world.expect_text(":1");
}

#[then("those entries disappear and the parent red circle and 259 count return")]
fn then_blank_disappears_259_returns(world: &mut ApplicationWorld) {
    assert!(
        !world
            .state()
            .sketch_block_names
            .iter()
            .any(|n| n.is_empty())
    );
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.expect_dimensions_needed(259);
}

#[then("those entries and the blue interrupted circle and 262 count return")]
fn then_blank_returns_262(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_block_names
            .iter()
            .any(|n| n.is_empty())
    );
    assert_eq!(world.edited_geometry().circles().len(), 0);
    world.expect_dimensions_needed(262);
}

#[then("the empty-name trial is removed")]
fn then_empty_name_trial_removed(world: &mut ApplicationWorld) {
    assert!(
        !world
            .state()
            .sketch_block_names
            .iter()
            .any(|n| n.is_empty())
    );
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.expect_dimensions_needed(259);
}
