// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::{
    block_props_tool as props, ops,
    placed_block::{self, ONE_CIRCLE, Place},
};
use crate::{
    steps::{
        expect,
        sketch::{
            pick,
            view_colors::{self, CYAN, RED},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The top of the circle at the left of the block, and the color of its format.
const SEPARATE_CIRCLE: Place = [-5.0, 4.5];
const FORMAT_PURPLE: view_colors::Color = [128, 0, 128];
/// The insertion point of the block with one line.
const LINE_START: Place = [0.0, 5.0];

fn accept_cyan(world: &mut BddWorld) {
    props::open(world, "Block1:1");
    props::choose(world, props::COLOR, "Cyan");
    props::press(world, "OK");
    expect::panel_open(world, &[props::TITLE], false);
}

#[given("the user sets Block1:2 line type to Dashed")]
fn set_block1_2_dashed(world: &mut BddWorld) {
    props::open(world, "Block1:2");
    props::choose(world, props::LINE_TYPE, "Dashed");
    props::press(world, "OK");
}

#[given("Block1:2 uses applied Dashed with Scale off")]
fn block1_2_uses_dashed_scale_off(world: &mut BddWorld) {
    props::open(world, "Block1:2");
    props::shows(world, ["Red", "Dashed", "Default"]);
    props::has_scale(world, false, 1.0);
    props::cancel(world);
}

#[given(
    "Block1:1 contains an isolated 206.514 mm line and is placed 50 mm above the sketch origin"
)]
fn block1_1_isolated_line(world: &mut BddWorld) {
    placed_block::are_at(world, &[LINE_START]);
    pick::look_at_area(world, [9.0, 4.0], 30.0);
    placed_block::are_drawn(world, &[super::explode_block_p1::ON_LINE]);
}

#[given("the line in definition Block1 has a saved Dashed type and 0.61 mm weight")]
fn block1_def_dashed_061(world: &mut BddWorld) {
    super::block_tool::open_definition_properties(world);
    props::shows(world, ["Default", "Dashed", "0.61 mm"]);
    props::cancel(world);
}

#[given("Block1:1 has Default color")]
fn block1_1_default_color(world: &mut BddWorld) {
    placed_block::has_colors(world, None, None);
}

#[when("the user open Properties, select Cyan in Line Color, and choose OK")]
#[when("the user open Geometry Properties for Block1:1, select Cyan in Line Color and choose OK")]
fn open_props_cyan_ok(world: &mut BddWorld) {
    accept_cyan(world);
}

#[when("the user select Cyan and choose Cancel")]
fn select_cyan_cancel(world: &mut BddWorld) {
    props::choose(world, props::COLOR, "Cyan");
    expect::field_value(world, props::COLOR, "Cyan");
    props::cancel(world);
}

#[then("clearing selection shows the rectangle and inner circle in Cyan")]
#[then("clearing selection shows the block geometry in Cyan")]
fn clearing_selection_shows_cyan(world: &mut BddWorld) {
    props::block_is(world, &ONE_CIRCLE, CYAN);
}

#[then("the separate circle remains purple")]
fn separate_circle_remains_purple(world: &mut BddWorld) {
    placed_block::places_show(world, &[SEPARATE_CIRCLE], FORMAT_PURPLE);
}

#[then("reopening Geometry Properties shows Cyan")]
fn reopening_shows_cyan(world: &mut BddWorld) {
    props::open(world, "Block1:1");
    expect::field_value(world, props::COLOR, "Cyan");
}

#[then("reopening Geometry Properties shows Red")]
fn reopening_shows_red(world: &mut BddWorld) {
    props::open(world, "Block1:1");
    expect::field_value(world, props::COLOR, "Red");
}

/// The view after Undo is a part of this step, because the next one looks at it after Redo.
#[when("the user undo and redo the accepted color change")]
fn undo_and_redo_color_change(world: &mut BddWorld) {
    ops::undo(world);
    props::block_is(world, &ONE_CIRCLE, RED);
    ops::redo(world);
}

#[then("undo displays Red and redo displays Cyan after clearing selection")]
fn undo_red_redo_cyan(world: &mut BddWorld) {
    props::block_is(world, &ONE_CIRCLE, CYAN);
}

#[when("the user select Dashed line type")]
fn select_dashed_line_type(world: &mut BddWorld) {
    props::choose(world, props::LINE_TYPE, "Dashed");
}

#[then("the dialog stays open with Dashed displayed and Apply disabled")]
fn dialog_stays_open_dashed_apply_disabled(world: &mut BddWorld) {
    expect::field_value(world, props::LINE_TYPE, "Dashed");
    props::is_applied(world);
}

#[then("Dashed is retained with Red and Default line weight")]
#[then("Dashed, Red and Default line weight remain displayed")]
#[then("the dialog stays open with Dashed, Red and Default line weight")]
fn dashed_retained_red_default_weight(world: &mut BddWorld) {
    props::shows(world, ["Red", "Dashed", "Default"]);
}
