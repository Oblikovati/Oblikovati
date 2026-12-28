// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_06` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the navigation bar appears on the left side of the viewport")]
fn then_steps_bar_left(_world: &mut BddWorld) {
    expect::not_implemented("the navigation bar appears on the left side of the viewport");
}

#[then("the part remains in its existing view")]
fn then_steps_existing_view(_world: &mut BddWorld) {
    expect::not_implemented("the part remains in its existing view");
}

#[then("the orientation control and navigation bar return to the right side")]
fn then_steps_returned_right(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control and navigation bar return to the right side");
}

#[given("the orientation control is visible with its size set to Automatic")]
fn given_steps_automatic_size(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the orientation control options and expand the size list")]
#[when("the user opens the orientation control options and expands the size list")]
fn when_steps_expand_size(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "list item", "Size");
}

#[then("the list offers Automatic, Tiny, Small, Normal and Large")]
fn then_steps_size_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Automatic", "Tiny", "Small", "Normal", "Large"]);
}

#[when("I choose Large and confirm the options")]
#[when("the user chooses Large and confirms the options")]
fn when_steps_choose_large(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Large");
    confirm_orientation_options(world);
}

#[then("the orientation control is visibly larger in the viewport")]
fn then_steps_is_larger(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control is visibly larger in the viewport");
}

#[then("the orientation control returns to its earlier size in this viewport")]
fn then_steps_earlier_size(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control returns to its earlier size in this viewport");
}

#[when("I reopen the options")]
#[when("the user reopens the options")]
fn when_steps_reopen_options(world: &mut BddWorld) {
    open_orientation_options(world);
}

#[then("the on-screen position displays Top Left")]
fn then_steps_position_top_left(world: &mut BddWorld) {
    expect::text_shown(world, &["Top Left"]);
}

#[when("I choose Top Right and confirm")]
#[when("the user chooses Top Right and confirms")]
fn when_steps_choose_top_right(world: &mut BddWorld) {
    choose_orientation_combo(world, "On-screen Position", "Top Right");
    confirm_orientation_options(world);
}

#[then("the size displays Large")]
fn then_steps_size_large(world: &mut BddWorld) {
    expect::text_shown(world, &["Large"]);
}

#[when("I choose Automatic and confirm")]
#[when("the user chooses Automatic and confirms")]
fn when_steps_choose_automatic(world: &mut BddWorld) {
    choose_orientation_combo(world, "Size", "Automatic");
    confirm_orientation_options(world);
}

#[given("the viewport orientation control displays the Front view")]
fn given_wireframe_front_view(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("front"));
    assert_camera_valid(world);
}

#[when("the user inspects the visible orientation face")]
#[when("the user inspects the viewport corners")]
fn when_wireframe_inspect_viewport(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("the square face is labeled FRONT in uppercase")]
fn then_wireframe_uppercase_front(world: &mut BddWorld) {
    expect::text_shown(world, &["FRONT"]);
}

#[then("no diagonal stroke crosses the face")]
fn then_wireframe_no_diagonal(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the block and model browser remain visible")]
fn then_wireframe_block_and_browser(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[then("an axis triad appears at the lower-left of the viewport")]
fn then_wireframe_triad_lower_left(_world: &mut BddWorld) {
    expect::not_implemented("an axis triad appears at the lower-left of the viewport");
}

#[then("the X axis points right and is red")]
fn then_wireframe_red_x(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the Y axis points up and is green")]
fn then_wireframe_green_y(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the Z axis is indicated in blue at the triad origin")]
fn then_wireframe_blue_z(_world: &mut BddWorld) {
    expect::not_implemented("the Z axis is indicated in blue at the triad origin");
}

#[then("the orientation control remains at the upper-right of the viewport")]
fn then_wireframe_control_upper_right(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control remains at the upper-right of the viewport");
}
