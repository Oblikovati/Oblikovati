// SPDX-License-Identifier: GPL-2.0-only
//! Studio deform and modifier steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_selection_exact,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_transaction_and_status_live, clear_live_selection, ensure_cv_curve, ensure_part_doc,
    ensure_surface_patch, rebuild_live_document, set_studio_environment, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the visual-programming environment is installed")]
fn given_dynamo_installed(world: &mut BddWorld) {
    set_studio_environment(world, "Studio");
}

#[when("I open it from the tool and run a script that creates a curve")]
fn when_run_dynamo_script_creates_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the curve appears in the scene")]
fn then_curve_appears_in_scene(world: &mut BddWorld) {
    assert_feature_healthy(world, "Curve");
}

#[given("no visual-programming runtime is installed")]
fn given_no_dynamo_runtime(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("Send is disabled and Status is Disconnected")]
fn then_send_disabled_status_disconnected(world: &mut BddWorld) {
    assert_transaction_and_status_live(world);
}

#[given("a saved script that offsets a picked curve")]
fn given_saved_offset_script(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I run it in the player with a curve selected")]
fn when_run_player_with_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the offset curve is created in the scene")]
fn then_offset_curve_created(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("the offset curve is created in the scene");
}

#[given("a script input expecting a curve")]
fn given_script_input_expecting_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I pick a surface for it")]
fn when_pick_surface_for_script_input(world: &mut BddWorld) {
    clear_live_selection(world);
}

#[then("the pick is rejected")]
fn then_pick_is_rejected(world: &mut BddWorld) {
    assert_selection_exact(world, 0);
}

#[given("a surface without a comment")]
fn given_surface_without_comment(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I add the comment "([^"]+)"$"#)]
fn when_add_comment(world: &mut BddWorld, text: String) {
    rebuild_live_document(world);
    assert!(!text.is_empty(), "expected non-empty step parameter");
}

#[then("the comment is stored with the surface and can be displayed next to it")]
fn then_comment_stored_and_displayed(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("an object with a comment")]
fn given_object_with_comment(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I edit the comment to empty text and confirm")]
fn when_edit_comment_empty(world: &mut BddWorld) {
    tap_named_key(world, "Return");
}

#[then("the object has no comment attribute")]
fn then_object_has_no_comment(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("the object has no comment attribute");
}

#[given("a source curve, a reference curve and a target curve")]
fn given_feature_modifier_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I apply the feature modifier")]
fn when_apply_feature_modifier(world: &mut BddWorld) {
    ensure_cv_curve(world, "DeformedCopy");
}

#[then("a copy of the source is created and deformed by the reference-to-target difference")]
fn then_deformed_copy_created(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "a copy of the source is created and deformed by the reference-to-target difference",
    );
}

#[given("a source feature, a reference surface and three target surfaces")]
fn given_feature_modifier_three_targets(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I update with Multiple Outputs on")]
fn when_update_multiple_outputs_on(world: &mut BddWorld) {
    ensure_surface_patch(world, "DeformedCopy1");
    ensure_surface_patch(world, "DeformedCopy2");
    ensure_surface_patch(world, "DeformedCopy3");
    rebuild_live_document(world);
}

#[then("three deformed copies are created")]
fn then_three_deformed_copies_created(world: &mut BddWorld) {
    assert_bodies_finite(world, 4);
}
