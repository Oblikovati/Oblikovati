// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_h` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the reopened second fraction shows g")]
#[given("the user reopens the second fraction with preset g selected")]
fn reopen_second_fraction_with_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "reopen_second_fraction_with_preset");
}

#[when("the user opens preset settings and choose Delete Current")]
fn delete_current_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "delete_current_preset");
}

#[then("No Preset replaces g without an additional application confirmation window")]
fn preset_is_deleted_immediately(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "preset_is_deleted_immediately");
}

#[then("the fraction content remains in the editor")]
fn expect_stacked_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_stacked_preview");
}

#[then("g is absent and No Preset and Last Used remain")]
fn deleted_preset_is_absent_from_list(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "deleted_preset_is_absent_from_list");
}

#[when("the user dismisses the list and cancel the unchanged editor")]
fn cancel_edit_after_removing_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "cancel_edit_after_removing_preset");
}

#[then("both accepted fractions and the other text remain")]
fn accepted_geometry_is_unchanged(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "accepted_geometry_is_unchanged");
}

#[given("Format Text shows No Preset")]
#[given("the user creates and accepts lowercase ab Text, then reopens its Format Text editor")]
fn start_text_without_a_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_text_without_a_preset");
}

#[when("the user opens the preset list")]
fn open_preset_list(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_preset_list");
}

#[then("No Preset and Last Used are offered")]
fn default_choices_are_offered(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "default_choices_are_offered");
}

#[when("the user dismisses it, click plus and press Escape")]
fn discard_inline_preset_name(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "discard_inline_preset_name");
}

#[then("proposed inline name ab is canceled and No Preset returns")]
fn name_was_discarded(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "name_was_discarded");
}

#[when("the user opens preset settings")]
fn open_preset_settings(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_preset_settings");
}

#[then("current-preset save, rename and delete are disabled")]
fn current_actions_are_disabled(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "current_actions_are_disabled");
}

#[then("Recently Used sort order and No Preset new-text default are checked")]
fn defaults_are_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "defaults_are_checked");
}

#[given("reopened preset-derived Text shows *f")]
#[given("the reopened preset-derived Text shows *f")]
fn reopen_modified_preset_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "reopen_modified_preset_text");
}

#[when("the user chooses Rename Current and replace the inline name with g")]
fn rename_current_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "rename_current_preset");
}

#[when("the user confirms the name")]
fn confirm_preset_name(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "confirm_preset_name");
}

#[then("the selector shows *g")]
fn expect_renamed_dirty_preset(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_renamed_dirty_preset");
}

#[when("the user chooses Save Current")]
fn save_modified_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "save_modified_preset");
}

#[then("the selector shows g without the leading asterisk")]
fn expect_saved_renamed_preset(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_saved_renamed_preset");
}
