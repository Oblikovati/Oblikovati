// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Rotate for a copied line, its cancelled preview, and its angle limits in the live window (rotate-06 to rotate-08) (#4430).

use super::{ops, rotate_picks, rotate_state, rotate_tool};
use crate::{
    steps::{
        expect,
        sketch::pick::{self, Target},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the standalone diagonal line is visible")]
fn standalone_diagonal_visible(world: &mut BddWorld) {
    ops::assert_entity_kind_count(world, "line", 1);
}

#[when("the user open Rotate, select that line and choose the origin region as center")]
fn open_rotate_select_line_origin(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_picks::source_about_origin(world);
}

#[when("enter 9 followed by 0 into Angle")]
fn enter_9_0_into_angle(world: &mut BddWorld) {
    rotate_tool::enter_angle(world, &["9", "0"]);
}

#[then("the dialog previews the rotated line")]
fn dialog_previews_rotated_line(world: &mut BddWorld) {
    rotate_tool::preview_is_at(world, 90.0);
}

#[when("the user enable Copy and click Apply")]
fn enable_copy_and_apply(world: &mut BddWorld) {
    rotate_tool::set_option(world, "Copy", true);
    rotate_tool::apply(world);
}

#[then("Angle clears and Apply is disabled while Rotate remains open")]
fn angle_clears_apply_disabled_open(world: &mut BddWorld) {
    rotate_tool::is_blank(world);
}

#[then(
    "the source diagonal remains and a new interrupted blue line appears above-left of the origin"
)]
fn source_remains_new_above_left(world: &mut BddWorld) {
    rotate_state::is_copied(world, 90.0);
    rotate_picks::copy_is_above_left(world);
}

#[when("the user press Escape before Apply")]
fn user_press_escape(world: &mut BddWorld) {
    rotate_tool::escape(world);
}

#[then("Rotate closes and both source and copied result remain")]
fn rotate_closes_source_and_copy_remain(world: &mut BddWorld) {
    rotate_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[when("the user undo and inspect the settled state")]
fn user_undo_inspect(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the new line disappears and the source remains")]
fn new_line_disappears_source_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[when("the user immediately redo and inspect the settled state")]
fn user_redo_inspect(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the copied line returns")]
fn copied_line_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given(
    "the user has enabled Precise Input, applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn applied_precise_copy(world: &mut BddWorld) {
    rotate_picks::copy_quarter_turn(world, true);
}

#[given("the source line and committed copy are visible")]
#[given("the source and copied line are visible")]
fn source_and_copy_visible(world: &mut BddWorld) {
    ops::assert_entity_kind_count(world, "line", 2);
    rotate_state::is_at(world, 0);
}

#[when("the user reopen Rotate")]
fn user_reopen_rotate(world: &mut BddWorld) {
    rotate_tool::open(world);
}

#[then("Copy is unchecked and Precise Input is checked")]
fn copy_unchecked_precise_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Copy"], false);
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], true);
}

#[when("the user select the original diagonal and recorded origin region as center")]
fn select_original_diagonal_origin(world: &mut BddWorld) {
    rotate_picks::source_about_origin(world);
}

#[then("Rotate and its coordinate toolbar close")]
fn rotate_and_toolbar_close(world: &mut BddWorld) {
    rotate_tool::is_closed(world);
    expect::dialog_absent(world, rotate_tool::PRECISE);
}

#[then("the preview disappears while the source and earlier copy remain at their prior locations")]
fn preview_disappears_prior_locations(world: &mut BddWorld) {
    rotate_tool::preview_is_drawn(world, 45.0, false);
    rotate_state::is_at(world, 0);
}

#[when("the user click the empty canvas location")]
fn click_empty_canvas(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[then("the candidate selector clears")]
fn candidate_selector_clears(world: &mut BddWorld) {
    expect::text_absent(world, &["Show candidates"]);
    expect::selected(world, 0);
}

#[when("the user open Rotate with Copy unchecked and select the line and recorded origin region")]
fn open_rotate_copy_off_select_line(world: &mut BddWorld) {
    rotate_tool::open(world);
    expect::widget_checked(world, &["Copy"], false);
    rotate_picks::source_about_origin(world);
}

#[when("the user click disabled Apply")]
fn click_disabled_apply_user(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    ops::click_ui(world, "Apply");
}

#[then("Rotate stays open with the red value and no validation popup")]
fn rotate_stays_open_red_no_popup(world: &mut BddWorld) {
    rotate_tool::stays_without_message(world, "360");
}

#[then("Angle clears and Apply becomes disabled without visible line displacement")]
fn angle_clears_apply_disabled_no_move(world: &mut BddWorld) {
    rotate_tool::is_blank(world);
    rotate_state::is_at(world, 0);
}

#[then("Rotate closes and Ready returns")]
fn rotate_closes_ready_returns(world: &mut BddWorld) {
    rotate_tool::is_closed(world);
}

#[then("the source and earlier copied line remain in their recorded locations")]
fn source_and_copy_recorded(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
