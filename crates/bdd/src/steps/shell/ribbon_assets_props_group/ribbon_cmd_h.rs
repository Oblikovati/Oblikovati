// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_h` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the reopened second fraction shows g")]
#[given("the user reopens the second fraction with preset g selected")]
fn reopen_second_fraction_with_preset(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens preset settings and choose Delete Current")]
fn delete_current_preset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("No Preset replaces g without an additional application confirmation window")]
fn preset_is_deleted_immediately(_world: &mut BddWorld) {
    expect::not_implemented(
        "No Preset replaces g without an additional application confirmation window",
    );
}

#[then("the fraction content remains in the editor")]
fn expect_stacked_preview(_world: &mut BddWorld) {
    expect::not_implemented("the fraction content remains in the editor");
}

#[then("g is absent and No Preset and Last Used remain")]
fn deleted_preset_is_absent_from_list(_world: &mut BddWorld) {
    expect::not_implemented("g is absent and No Preset and Last Used remain");
}

#[when("the user dismisses the list and cancel the unchanged editor")]
fn cancel_edit_after_removing_preset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("both accepted fractions and the other text remain")]
fn accepted_geometry_is_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("both accepted fractions and the other text remain");
}

#[given("Format Text shows No Preset")]
#[given("the user creates and accepts lowercase ab Text, then reopens its Format Text editor")]
fn start_text_without_a_preset(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("No Preset and Last Used are offered")]
fn default_choices_are_offered(_world: &mut BddWorld) {
    expect::not_implemented("No Preset and Last Used are offered");
}

#[when("the user dismisses it, click plus and press Escape")]
fn discard_inline_preset_name(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("proposed inline name ab is canceled and No Preset returns")]
fn name_was_discarded(_world: &mut BddWorld) {
    expect::not_implemented("proposed inline name ab is canceled and No Preset returns");
}

#[when("the user opens preset settings")]
fn open_preset_settings(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("current-preset save, rename and delete are disabled")]
fn current_actions_are_disabled(_world: &mut BddWorld) {
    expect::not_implemented("current-preset save, rename and delete are disabled");
}

#[then("Recently Used sort order and No Preset new-text default are checked")]
fn defaults_are_checked(_world: &mut BddWorld) {
    expect::not_implemented("Recently Used sort order and No Preset new-text default are checked");
}

#[given("reopened preset-derived Text shows *f")]
#[given("the reopened preset-derived Text shows *f")]
fn reopen_modified_preset_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user chooses Rename Current and replace the inline name with g")]
fn rename_current_preset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user confirms the name")]
fn confirm_preset_name(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the selector shows *g")]
fn expect_renamed_dirty_preset(_world: &mut BddWorld) {
    expect::not_implemented("the selector shows *g");
}

#[when("the user chooses Save Current")]
fn save_modified_preset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the selector shows g without the leading asterisk")]
fn expect_saved_renamed_preset(_world: &mut BddWorld) {
    expect::not_implemented("the selector shows g without the leading asterisk");
}
