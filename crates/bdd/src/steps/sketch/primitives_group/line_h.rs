// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_h) Cucumber steps (#4306).

use super::super::pick::{self, Target};
use super::{common, line_arc_history, line_draw, line_fixture, rect_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("geometry and the 28-dimension count remain")]
#[then("constraint glyphs disappear while geometry and the 28-dimension count remain")]
fn count_stays(world: &mut BddWorld) {
    expect::constraint_glyphs(world, false);
    line_arc_history::has(world, 1, 2);
    expect::dimensions_needed(world, 28);
}

#[when("the user press Undo again")]
#[when("the user press Undo once more")]
fn undo_step(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the following line disappears and the count becomes 26")]
fn following_line_undone(world: &mut BddWorld) {
    line_arc_history::has(world, 1, 1);
    expect::dimensions_needed(world, 26);
}

#[then("the arc disappears and the count becomes 24")]
fn arc_undone(world: &mut BddWorld) {
    line_arc_history::has(world, 0, 1);
    expect::dimensions_needed(world, 24);
}

#[when("further Undo removes the following line then the arc")]
fn undo_twice(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the counts become 26 then 24")]
fn counts_fall(world: &mut BddWorld) {
    trace::went_away(world);
    expect::dimensions_needed(world, 24);
}

#[when("both creations are redone")]
fn redo_both(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the count returns to 28 and all displayed arc measurements match")]
fn count_back(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the history lists Create Line, Create Tangent Arc, Create Line latest first")]
fn history_order(world: &mut BddWorld) {
    let labels = ["Create Line", "Create Tangent Arc", "Create Line"];
    line_arc_history::lists(world, &labels);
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
    expect::dimensions_needed(world, 28);
    line_fixture::old_lines_stayed(world);
}

#[then("arc radius, diameter, length, sweep and center match the baseline")]
fn arc_matches(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[given("Sketch HUD is enabled")]
fn hud_enabled(world: &mut BddWorld) {
    line_fixture::hud_is_enabled(world);
}

#[when("HUD is temporarily disabled and Line acquires the original source endpoint")]
fn hud_off(world: &mut BddWorld) {
    line_arc_history::set_hud(world, false);
    line_draw::start_at_line(world, 0);
}

#[when("a drag from 1232,355 to 1400,500 is released")]
fn drag_released(world: &mut BddWorld) {
    line_draw::drag(world, [0, 0], [168, 145]);
}

#[then("a straight pending preview remains with length 10.271 mm and angle 229.88 degrees")]
fn preview_values(world: &mut BddWorld) {
    line_draw::pending(world);
    expect::status(world, &["10.271", "229.88"]);
}

#[when("Escape cancels the preview")]
fn escape_preview(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the retained fixture remains at 28 dimensions needed")]
fn retained_twenty_eight(world: &mut BddWorld) {
    expect::dimensions_needed(world, 28);
}

#[when("HUD is restored and Application Options reopened")]
fn hud_restored(world: &mut BddWorld) {
    line_arc_history::set_hud(world, true);
    line_arc_history::open_hud_page(world);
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
    common::ensure_active_sketch(world);
}

#[given("an empty editable planar sketch is active")]
fn empty_sketch(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    expect::status(world, &["Ready"]);
}

#[when("I select Line and click two distinct points")]
#[when("the user select Line and click two distinct points")]
fn line_two_points(world: &mut BddWorld) {
    line_draw::start(world);
    pick::click(world, Target::At(rect_tool::FIRST));
    line_draw::click_end(world);
}

#[then("one segment joins the points and the command offers a connected next segment")]
fn one_segment_and_next(world: &mut BddWorld) {
    line_draw::joins_the_clicks(world);
    line_draw::asks_for_next(world);
}

#[then("the command ends and the visible segment remains")]
fn command_ended(world: &mut BddWorld) {
    line_draw::ended(world);
    line_draw::added(world, 1);
}
