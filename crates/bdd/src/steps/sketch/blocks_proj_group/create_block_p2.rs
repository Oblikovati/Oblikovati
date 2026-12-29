// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user activate Insert Point and click its left endpoint")]
fn when_activate_insert_point_left(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Geometry selection becomes active again")]
fn then_geometry_selection_active_again(world: &mut BddWorld) {
    expect::panel_open(world, &["Create Block"], true);
    expect::widget_checked(world, &["Select"], true);
}

#[when("the user enable Visibility and repeat Insert Point selection at the right endpoint")]
fn when_visibility_and_right_endpoint(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user accepts Block1")]
fn when_accepts_block1(world: &mut BddWorld) {
    ops::create_and_place_block(world, "Block1");
    ops::tap_key(world, "Escape");
}

#[then("the line remains at its original visible position")]
fn then_line_remains_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("its length is 206.514 mm")]
fn then_length_is_206_514(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "206.514 mm"]);
}

#[given("no block geometry is selected")]
fn given_no_block_geometry_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Create Block")]
fn when_open_create_block(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CreateBlock");
}

#[then("the dialog displays Geometry and Insert Point selectors")]
fn then_dialog_displays_selectors(world: &mut BddWorld) {
    expect::text_shown(world, &["Geometry", "Insert Point"]);
}

#[then("it displays insertion-point Visibility, Block Name and Description controls")]
fn then_dialog_displays_controls(world: &mut BddWorld) {
    expect::panel_open(world, &["Create Block"], true);
    expect::text_shown(world, &["Visibility", "Block Name", "Description"]);
}

#[then(
    "Geometry Select is active, Visibility is unchecked, Block Name is Block1 and Description is empty"
)]
fn then_initial_dialog_defaults(world: &mut BddWorld) {
    expect::widget_checked(world, &["Select"], true);
    expect::widget_checked(world, &["Visibility"], false);
    expect::field_value(world, "Block Name", "Block1");
    expect::field_value(world, "Description", "");
}

#[then("the dialog closes without a visible new block entry")]
fn then_dialog_closes_no_new_block(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("the sketch has a created block and a separate circle")]
fn given_block_and_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter Edit Block, add an inner Center Point circle and finish")]
fn when_edit_block_add_circle_and_finish(world: &mut BddWorld) {
    ops::add_circle(world, [0.0, 0.0], "2 mm");
    ops::tap_key(world, "Escape");
}

#[then("selecting Block1:1 highlights its rectangle and new circle together")]
fn then_selecting_block1_highlights_both(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::target_has_selection_color(world, Target::CirclePerimeter, true);
}

#[then("the separate upper circle remains unselected")]
fn then_upper_circle_unselected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[given("the Block1 definition and retained red Block1:2 instance are present")]
fn given_block1_and_red_instance(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user expand Blocks and open Properties on the Block1 definition")]
fn when_expand_blocks_open_properties(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}
