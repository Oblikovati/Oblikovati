// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::{
    block_props_tool::{self as props, TWO_CIRCLES},
    ops,
    placed_block::{self, ONE_CIRCLE},
};
use crate::{
    steps::{expect, sketch::view_colors::RED},
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The top of the circle beside the two blocks, which is not in a block.
const SEPARATE_CIRCLE: placed_block::Place = [18.0, 4.5];

#[then("surrounding independent red curves remain red")]
fn independent_red_curves_remain_red(world: &mut BddWorld) {
    placed_block::places_show(world, &[SEPARATE_CIRCLE], RED);
}

#[when("the user close with Cancel and reopen Properties for the same block instance")]
#[when("the user click Cancel and reopen properties for the same block instance")]
#[when("the user close with Cancel and reopen the same instance properties")]
fn close_cancel_reopen_same_props(world: &mut BddWorld) {
    props::cancel(world);
    props::open(world, "Block1:2");
}

#[then("Line Color displays (255)(128)(64)")]
fn line_color_displays_orange_rgb(world: &mut BddWorld) {
    expect::field_value(world, props::COLOR, "(255)(128)(64)");
}

#[then("Line Type and Line Weight display Default")]
#[then("Line Type and Line Weight are Default")]
fn type_and_weight_default(world: &mut BddWorld) {
    expect::field_value(world, props::LINE_TYPE, "Default");
    expect::field_value(world, props::WEIGHT, "Default");
}

#[when("the user click Cancel and clear selection")]
#[when("the user close with Cancel and clear selection")]
fn click_cancel_and_clear(world: &mut BddWorld) {
    props::cancel(world);
    placed_block::clear_selection(world);
}

#[then("Geometry Properties is closed")]
fn props_is_closed(world: &mut BddWorld) {
    expect::panel_open(world, &[props::TITLE], false);
}

#[then("Geometry Properties closes without a further change")]
fn props_is_closed_2(world: &mut BddWorld) {
    expect::panel_open(world, &[props::TITLE], false);
    props::block_is(world, &TWO_CIRCLES, RED);
}

#[when("the user close Geometry Properties with Cancel")]
fn close_props_cancel(world: &mut BddWorld) {
    props::cancel(world);
}

#[then("the block outlines display Red")]
fn block_outlines_display_red(world: &mut BddWorld) {
    props::block_is(world, &TWO_CIRCLES, RED);
}

#[when("the user press Ctrl+Y and click an empty canvas area")]
fn press_ctrl_y_and_empty_canvas(world: &mut BddWorld) {
    ops::redo(world);
    placed_block::clear_selection(world);
}

#[when("the user press Ctrl+Z again and reopen the same instance Properties")]
#[when("the user undo and reopen properties for the same block")]
fn press_ctrl_z_again_and_reopen(world: &mut BddWorld) {
    ops::undo(world);
    props::open(world, "Block1:2");
}

#[then("Line Color is Red")]
fn line_color_is_red(world: &mut BddWorld) {
    expect::field_value(world, props::COLOR, "Red");
}

#[then("Scale is unchecked with disabled 1,00 and Apply is disabled")]
#[then("Scale is unchecked with disabled value 1 and Apply is disabled")]
fn scale_unchecked_100_and_apply_disabled(world: &mut BddWorld) {
    props::has_scale(world, false, 1.0);
    props::is_applied(world);
}

#[given(
    expr = "a disposable copy of the native fixture {string} is open with Sketch3 being edited"
)]
fn open_disposable_sketch3(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch3");
}

#[given("Block1:1 has Red geometry and contains a rectangle and inner circle")]
#[given("the recorded block instance has Red appearance")]
fn block1_1_red_rect_circle(world: &mut BddWorld) {
    props::look(world);
    placed_block::are_at(world, &[[0.0, 0.0]]);
    props::block_is(world, &ONE_CIRCLE, RED);
}

#[given("Geometry Properties is open for Block1:1 and shows Red in Line Color")]
fn props_open_block1_1_red(world: &mut BddWorld) {
    props::open(world, "Block1:1");
    expect::field_value(world, props::COLOR, "Red");
}

#[given(
    "Geometry Properties is open for Block1:2 and shows Default line type, Red color and Default line weight"
)]
#[given(
    "Geometry Properties is open for Block1:2 and shows Red, Default line type and Default line weight"
)]
#[given("Geometry Properties is open for Block1:2 and shows Default line weight and line type")]
fn props_open_block1_2_default(world: &mut BddWorld) {
    props::open(world, "Block1:2");
    props::shows(world, ["Red", "Default", "Default"]);
}

#[given("Block1:2 has Red color, Default line type and Default line weight")]
fn block1_2_red_default(world: &mut BddWorld) {
    props_open_block1_2_default(world);
    props::cancel(world);
}
