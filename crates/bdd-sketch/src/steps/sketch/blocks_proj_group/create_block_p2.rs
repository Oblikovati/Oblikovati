// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::{block_tool, ops};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::transforms_group::rotate_tool::set_option;
use crate::steps::sketch::{measure_tool, panel_checks, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user activate Insert Point and click its left endpoint")]
fn when_activate_insert_point_left(world: &mut BddWorld) {
    block_tool::pick_insert_point(world, line_tool::ends(world, 0)[0]);
}

#[then("Geometry selection becomes active again")]
fn then_geometry_selection_active_again(world: &mut BddWorld) {
    expect::panel_open(world, &["Create Block"], true);
    expect::widget_checked(world, &["Select"], true);
}

#[when("the user enable Visibility and repeat Insert Point selection at the right endpoint")]
fn when_visibility_and_right_endpoint(world: &mut BddWorld) {
    set_option(world, "Visibility", true);
    block_tool::pick_insert_point(world, line_tool::ends(world, 0)[1]);
}

#[when("the user accepts Block1")]
fn when_accepts_block1(world: &mut BddWorld) {
    expect::field_value(world, "Block Name", "Block1");
    block_tool::accept(world);
}

#[then("the line remains at its original visible position")]
fn then_line_remains_visible(world: &mut BddWorld) {
    block_tool::has_start_lines(world, "Block1:1");
}

#[then("its length is 206.514 mm")]
fn then_length_is_206_514(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 206.514 mm"]);
}

#[given("no block geometry is selected")]
fn given_no_block_geometry_selected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[when("the user open Create Block")]
fn when_open_create_block(world: &mut BddWorld) {
    block_tool::open(world);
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
    expect::panel_open(world, &["Create Block"], false);
    panel_checks::browser_has(world, "Block1", false);
}

#[given("the sketch has a created block and a separate circle")]
fn given_block_and_circle(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    expect::sketch_has(world, "circle", 1);
}

#[when("the user enter Edit Block, add an inner Center Point circle and finish")]
fn when_edit_block_add_circle_and_finish(world: &mut BddWorld) {
    block_tool::edit_block(world);
    ops::invoke_command(world, "Sketch.Circle");
    block_tool::draw_inner_circle(world);
    ops::tap_key(world, "Escape");
    ops::click_ui(world, "Finish Edit Block");
}

#[then("selecting Block1:1 highlights its rectangle and new circle together")]
fn then_selecting_block1_highlights_both(world: &mut BddWorld) {
    tree::choose(world, "Block1:1");
    for at in [[0.3, 0.0], block_tool::INNER_EDGE] {
        pick::target_has_selection_color(world, Target::At(at), true);
    }
}

#[then("the separate upper circle remains unselected")]
fn then_upper_circle_unselected(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::CirclePerimeter, false);
}

#[given("the Block1 definition and retained red Block1:2 instance are present")]
fn given_block1_and_red_instance(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
    block_tool::look_at_newest_block(world);
    view_colors::shows(world, view_colors::RED, true);
}

#[when("the user expand Blocks and open Properties on the Block1 definition")]
fn when_expand_blocks_open_properties(world: &mut BddWorld) {
    block_tool::open_definition_properties(world);
}
