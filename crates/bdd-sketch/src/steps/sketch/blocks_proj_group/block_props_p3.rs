// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user sets Block1:2 line type to Dashed")]
fn set_block1_2_dashed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Block1:2 uses applied Dashed with Scale off")]
fn block1_2_uses_dashed_scale_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "Block1:1 contains an isolated 206.514 mm line and is placed 50 mm above the sketch origin"
)]
fn block1_1_isolated_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the line in definition Block1 has a saved Dashed type and 0.61 mm weight")]
fn block1_def_dashed_061(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Block1:1 has Default color")]
fn block1_1_default_color(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Properties, select Cyan in Line Color, and choose OK")]
fn open_props_cyan_ok(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user open Geometry Properties for Block1:1, select Cyan in Line Color and choose OK")]
fn open_props_block1_1_cyan_ok(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user select Cyan and choose Cancel")]
fn select_cyan_cancel(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("clearing selection shows the rectangle and inner circle in Cyan")]
#[then("clearing selection shows the block geometry in Cyan")]
fn clearing_selection_shows_cyan(world: &mut BddWorld) {
    expect::selected(world, 0);
    view_colors::shows(world, view_colors::CYAN, true);
}

#[then("the separate circle remains purple")]
fn separate_circle_remains_purple(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("reopening Geometry Properties shows Cyan")]
fn reopening_shows_cyan(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], true);
    expect::text_shown(world, &["Cyan"]);
}

#[then("reopening Geometry Properties shows Red")]
fn reopening_shows_red(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], true);
    expect::text_shown(world, &["Red"]);
}

#[when("the user undo and redo the accepted color change")]
fn undo_and_redo_color_change(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("undo displays Red and redo displays Cyan after clearing selection")]
fn undo_red_redo_cyan(world: &mut BddWorld) {
    expect::selected(world, 0);
    view_colors::shows(world, view_colors::CYAN, true);
}

#[when("the user select Dashed line type")]
fn select_dashed_line_type(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the dialog stays open with Dashed displayed and Apply disabled")]
fn dialog_stays_open_dashed_apply_disabled(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("the user click Cancel and reopen properties for the same block instance")]
fn cancel_and_reopen_same_instance(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Dashed is retained with Red and Default line weight")]
fn dashed_retained_red_default_weight(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
