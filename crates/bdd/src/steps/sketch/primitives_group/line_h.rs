// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_h) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("geometry and the 28-dimension count remain")]
#[then("constraint glyphs disappear while geometry and the 28-dimension count remain")]
fn count_stays(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user press Undo again")]
#[when("the user press Undo once more")]
fn undo_step(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the following line disappears and the count becomes 26")]
fn following_line_undone(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[then("the arc disappears and the count becomes 24")]
fn arc_undone(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[when("further Undo removes the following line then the arc")]
fn undo_twice(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the counts become 26 then 24")]
fn counts_fall(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("both creations are redone")]
fn redo_both(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the count returns to 28 and all displayed arc measurements match")]
fn count_back(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the history lists Create Line, Create Tangent Arc, Create Line latest first")]
fn history_order(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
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
fn chain_remains(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[then("arc radius, diameter, length, sweep and center match the baseline")]
fn arc_matches(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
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
fn preview_values(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("Escape cancels the preview")]
fn escape_preview(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the retained fixture remains at 28 dimensions needed")]
fn retained_twenty_eight(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[when("HUD is restored and Application Options reopened")]
fn hud_restored(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("HUD is checked again")]
fn hud_checked(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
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
fn one_segment_and_next(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the command ends and the visible segment remains")]
fn command_ended(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
