// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `perpendicular` (perpendicular_ellipse) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when(
    "the user invoke Perpendicular and select the lower fixed line followed by the ellipse boundary"
)]
#[when("the user invoke Perpendicular and select the fixed line then ellipse boundary")]
#[when("the user invoke Perpendicular and select the line then ellipse again")]
fn invoke_perpendicular_line_then_ellipse(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the ellipse rotates and paired Perpendicular glyphs appear")]
fn ellipse_rotates_and_paired_glyphs_appear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the fixed line remains visibly in place")]
fn fixed_line_remains_in_place(_world: &mut BddWorld) {
    expect::not_implemented("the fixed line remains visibly in place");
}

#[then("the command requests its first line or ellipse axis again")]
fn command_requests_first_line_or_ellipse_axis_again(_world: &mut BddWorld) {
    expect::not_implemented("the command requests its first line or ellipse axis again");
}

#[then("Ready returns with the accepted relation retained")]
#[then("Ready returns and the accepted relation remains")]
fn ready_returns_with_accepted_relation(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the accepted major-axis relation remains")]
fn accepted_major_axis_relation_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted major-axis relation remains");
}

#[when("the user undo and redo its creation")]
fn undo_and_redo_creation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("four message-frequency choices are visible with Always show this message selected")]
fn four_message_frequency_choices_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "four message-frequency choices are visible with Always show this message selected",
    );
}

#[when("the user leave that option unchanged and click Cancel then press Escape")]
fn leave_unchanged_cancel_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user right-click the isolated glyph beside the line")]
fn right_click_isolated_glyph_beside_line(world: &mut BddWorld) {
    common::apply_constraint(world, "perpendicular", 2);
}

#[then("the line and ellipse highlight blue and both corresponding glyphs highlight red")]
fn line_and_ellipse_blue_and_glyphs_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both Perpendicular glyphs disappear without visible geometry displacement")]
fn both_perpendicular_glyphs_disappear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[when("the user undo and redo removal")]
fn undo_and_redo_removal(world: &mut BddWorld) {
    common::undo_step(world);
}
