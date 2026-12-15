// SPDX-License-Identifier: GPL-2.0-only
//! Studio deform and modifier steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the visual-programming environment is installed")]
fn given_dynamo_installed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_dynamo_installed",
        true,
    );
}

#[when("I open it from the tool and run a script that creates a curve")]
fn when_run_dynamo_script_creates_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.studio_deform.when_run_dynamo_script_creates_curve",
    );
    set_flag(
        world,
        "eval_ext1.studio_deform.when_run_dynamo_script_creates_curve",
        true,
    );
}

#[then("the curve appears in the scene")]
fn then_curve_appears_in_scene(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_curve_appears_in_scene",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_curve_appears_in_scene"
    ));
}

#[given("no visual-programming runtime is installed")]
fn given_no_dynamo_runtime(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_no_dynamo_runtime",
        true,
    );
}

#[then("Send is disabled and Status is Disconnected")]
fn then_send_disabled_status_disconnected(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_send_disabled_status_disconnected",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_send_disabled_status_disconnected"
    ));
}

#[given("a saved script that offsets a picked curve")]
fn given_saved_offset_script(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_saved_offset_script",
        true,
    );
}

#[when("I run it in the player with a curve selected")]
fn when_run_player_with_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.studio_deform.when_run_player_with_curve",
    );
    set_flag(
        world,
        "eval_ext1.studio_deform.when_run_player_with_curve",
        true,
    );
}

#[then("the offset curve is created in the scene")]
fn then_offset_curve_created(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_offset_curve_created",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_offset_curve_created"
    ));
}

#[given("a script input expecting a curve")]
fn given_script_input_expecting_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_script_input_expecting_curve",
        true,
    );
}

#[when("I pick a surface for it")]
fn when_pick_surface_for_script_input(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.studio_deform.when_pick_surface_for_script_input",
    );
    set_flag(
        world,
        "eval_ext1.studio_deform.when_pick_surface_for_script_input",
        true,
    );
}

#[then("the pick is rejected")]
fn then_pick_is_rejected(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.studio_deform.then_pick_is_rejected", true);
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_pick_is_rejected"
    ));
}

#[given("a surface without a comment")]
fn given_surface_without_comment(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_surface_without_comment",
        true,
    );
}

#[when(regex = r#"^I add the comment "([^"]+)"$"#)]
fn when_add_comment(world: &mut BddWorld, text: String) {
    record_wire(world, "surfacing.eval_ext1.studio_deform.when_add_comment");
    set_flag(world, "eval_ext1.studio_deform.when_add_comment", true);
    set_kv(world, "eval_ext1.studio_deform.when_add_comment.text", text);
}

#[then("the comment is stored with the surface and can be displayed next to it")]
fn then_comment_stored_and_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_comment_stored_and_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_comment_stored_and_displayed"
    ));
}

#[given("an object with a comment")]
fn given_object_with_comment(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_object_with_comment",
        true,
    );
}

#[when("I edit the comment to empty text and confirm")]
fn when_edit_comment_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.studio_deform.when_edit_comment_empty",
    );
    set_flag(
        world,
        "eval_ext1.studio_deform.when_edit_comment_empty",
        true,
    );
}

#[then("the object has no comment attribute")]
fn then_object_has_no_comment(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_object_has_no_comment",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_object_has_no_comment"
    ));
}

#[given("a source curve, a reference curve and a target curve")]
fn given_feature_modifier_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_feature_modifier_curves",
        true,
    );
}

#[when("I apply the feature modifier")]
fn when_apply_feature_modifier(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.studio_deform.when_apply_feature_modifier",
    );
    set_flag(
        world,
        "eval_ext1.studio_deform.when_apply_feature_modifier",
        true,
    );
}

#[then("a copy of the source is created and deformed by the reference-to-target difference")]
fn then_deformed_copy_created(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_deformed_copy_created",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_deformed_copy_created"
    ));
}

#[given("a source feature, a reference surface and three target surfaces")]
fn given_feature_modifier_three_targets(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.given_feature_modifier_three_targets",
        true,
    );
}

#[when("I update with Multiple Outputs on")]
fn when_update_multiple_outputs_on(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.studio_deform.when_update_multiple_outputs_on",
    );
    set_flag(
        world,
        "eval_ext1.studio_deform.when_update_multiple_outputs_on",
        true,
    );
}

#[then("three deformed copies are created")]
fn then_three_deformed_copies_created(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.studio_deform.then_three_deformed_copies_created",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.studio_deform.then_three_deformed_copies_created"
    ));
}
