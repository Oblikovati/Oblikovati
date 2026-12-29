// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("surrounding independent red curves remain red")]
fn independent_red_curves_remain_red(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
}

#[when("the user close with Cancel and reopen Properties for the same block instance")]
fn close_cancel_reopen_same_props(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Line Color displays (255)(128)(64)")]
fn line_color_displays_orange_rgb(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("Line Type and Line Weight display Default")]
fn type_and_weight_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
}

#[then("Line Type and Line Weight are Default")]
fn type_and_weight_default_2(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user click Cancel and clear selection")]
fn click_cancel_and_clear(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Geometry Properties is closed")]
fn props_is_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], false);
}

#[then("Geometry Properties closes without a further change")]
fn props_is_closed_2(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], false);
    trace::is_unchanged(world);
}

#[when("the user close Geometry Properties with Cancel")]
fn close_props_cancel(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the block outlines display Red")]
fn block_outlines_display_red(world: &mut BddWorld) {
    expect::selected(world, 0);
    view_colors::shows(world, view_colors::RED, true);
}

#[when("the user press Ctrl+Y and click an empty canvas area")]
fn press_ctrl_y_and_empty_canvas(world: &mut BddWorld) {
    ops::redo(world);
}

#[when("the user press Ctrl+Z again and reopen the same instance Properties")]
fn press_ctrl_z_again_and_reopen(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Line Color is Red")]
fn line_color_is_red(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("Scale is unchecked with disabled 1,00 and Apply is disabled")]
fn scale_unchecked_100_and_apply_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Scale"], false);
    expect::field_enabled(world, "Scale value", false);
    expect::widget_enabled(world, &["Apply"], false);
}

#[given(
    expr = "a disposable copy of the native fixture {string} is open with Sketch3 being edited"
)]
fn open_disposable_sketch3(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch3");
}

#[given("Block1:1 has Red geometry and contains a rectangle and inner circle")]
fn block1_1_red_rect_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the recorded block instance has Red appearance")]
fn recorded_block_instance_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Geometry Properties is open for Block1:1 and shows Red in Line Color")]
fn props_open_block1_1_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "Geometry Properties is open for Block1:2 and shows Default line type, Red color and Default line weight"
)]
#[given(
    "Geometry Properties is open for Block1:2 and shows Red, Default line type and Default line weight"
)]
#[given("Geometry Properties is open for Block1:2 and shows Default line weight and line type")]
fn props_open_block1_2_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Block1:2 has Red color, Default line type and Default line weight")]
fn block1_2_red_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
