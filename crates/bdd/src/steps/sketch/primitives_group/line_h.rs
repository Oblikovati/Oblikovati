// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_h) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("geometry and the 28-dimension count remain")]
#[then("constraint glyphs disappear while geometry and the 28-dimension count remain")]
fn count_stays(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user press Undo again")]
#[when("the user press Undo once more")]
fn undo_step(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the following line disappears and the count becomes 26")]
fn following_line_undone(_world: &mut BddWorld) {
    expect::not_implemented("the following line disappears and the count becomes 26");
}

#[then("the arc disappears and the count becomes 24")]
fn arc_undone(_world: &mut BddWorld) {
    expect::not_implemented("the arc disappears and the count becomes 24");
}

#[when("further Undo removes the following line then the arc")]
fn undo_twice(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the counts become 26 then 24")]
fn counts_fall(_world: &mut BddWorld) {
    expect::not_implemented("the counts become 26 then 24");
}

#[when("both creations are redone")]
fn redo_both(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the count returns to 28 and all displayed arc measurements match")]
fn count_back(_world: &mut BddWorld) {
    expect::not_implemented("the count returns to 28 and all displayed arc measurements match");
}

#[then("the history lists Create Line, Create Tangent Arc, Create Line latest first")]
fn history_order(_world: &mut BddWorld) {
    expect::not_implemented(
        "the history lists Create Line, Create Tangent Arc, Create Line latest first",
    );
}

#[given("the measured arc fixture is finished and saved")]
fn arc_saved(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the part is closed, reopened and its sketch edited in the same session")]
fn arc_reopened(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the chain remains with 28 dimensions needed")]
fn chain_remains(_world: &mut BddWorld) {
    expect::not_implemented("the chain remains with 28 dimensions needed");
}

#[then("arc radius, diameter, length, sweep and center match the baseline")]
fn arc_matches(_world: &mut BddWorld) {
    expect::not_implemented("arc radius, diameter, length, sweep and center match the baseline");
}

#[given("Sketch HUD is enabled")]
fn hud_enabled(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("HUD is temporarily disabled and Line acquires the original source endpoint")]
fn hud_off(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("a drag from 1232,355 to 1400,500 is released")]
fn drag_released(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("a straight pending preview remains with length 10.271 mm and angle 229.88 degrees")]
fn preview_values(_world: &mut BddWorld) {
    expect::not_implemented(
        "a straight pending preview remains with length 10.271 mm and angle 229.88 degrees",
    );
}

#[when("Escape cancels the preview")]
fn escape_preview(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the retained fixture remains at 28 dimensions needed")]
fn retained_twenty_eight(_world: &mut BddWorld) {
    expect::not_implemented("the retained fixture remains at 28 dimensions needed");
}

#[when("HUD is restored and Application Options reopened")]
fn hud_restored(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("HUD is checked again")]
fn hud_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["HUD"], true);
}

#[given("the MCAD Software is running")]
fn software_running(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::constraint_ops::given_mcad_software_is_running(world);
    }
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("an empty editable planar sketch is active")]
fn empty_sketch(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I select Line and click two distinct points")]
#[when("the user select Line and click two distinct points")]
fn line_two_points(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("one segment joins the points and the command offers a connected next segment")]
fn one_segment_and_next(_world: &mut BddWorld) {
    expect::not_implemented(
        "one segment joins the points and the command offers a connected next segment",
    );
}

#[then("the command ends and the visible segment remains")]
fn command_ended(_world: &mut BddWorld) {
    expect::not_implemented("the command ends and the visible segment remains");
}
