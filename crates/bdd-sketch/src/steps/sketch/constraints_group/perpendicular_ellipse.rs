// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `perpendicular` (perpendicular_ellipse) Cucumber steps (#4306).

use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::{relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when(
    "the user invoke Perpendicular and select the lower fixed line followed by the ellipse boundary"
)]
#[when("the user invoke Perpendicular and select the fixed line then ellipse boundary")]
fn invoke_perpendicular_line_then_ellipse(world: &mut BddWorld) {
    let targets = relation_tool::line_and_ellipse(world, relation_tool::ON_FREE_ELLIPSE);
    relation_tool::select(world, "Perpendicular", &targets);
}

#[then("the ellipse rotates and paired Perpendicular glyphs appear")]
fn ellipse_rotates_and_paired_glyphs_appear(world: &mut BddWorld) {
    relation_tool::marks_appear(world, "Perpendicular", 2);
}

#[then("the fixed line remains visibly in place")]
fn fixed_line_remains_in_place(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_checks::relation_count(world, "ground", 1);
}

#[then("the command requests its first line or ellipse axis again")]
fn command_requests_first_line_or_ellipse_axis_again(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("Ready returns with the accepted relation retained")]
#[then("Ready returns and the accepted relation remains")]
fn ready_returns_with_accepted_relation(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_checks::relation_count(world, "perpendicular", 1);
}

#[then("the accepted major-axis relation remains")]
fn accepted_major_axis_relation_remains(world: &mut BddWorld) {
    expect::label_shown(world, "Perpendicular constraint");
}

#[when("the user undo and redo its creation")]
fn undo_and_redo_creation(world: &mut BddWorld) {
    relation_tool::undo_and_redo(world, "Perpendicular", [0, 2]);
}

#[then("four message-frequency choices are visible with Always show this message selected")]
fn four_message_frequency_choices_visible(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[when("the user leave that option unchanged and click Cancel then press Escape")]
fn leave_unchanged_cancel_escape(world: &mut BddWorld) {
    relation_tool::cancel_question(world);
    common::tap_key_step(world, "Escape");
}

#[when("the user right-click the isolated glyph beside the line")]
fn right_click_isolated_glyph_beside_line(world: &mut BddWorld) {
    relation_tool::open_mark_menu(world, "Perpendicular");
}

#[then("the line and ellipse highlight blue and both corresponding glyphs highlight red")]
fn line_and_ellipse_blue_and_glyphs_red(world: &mut BddWorld) {
    let line = relation_tool::beside_mark(world);
    relation_tool::is_highlighted(world, "Perpendicular", &[line]);
}

#[then("both Perpendicular glyphs disappear without visible geometry displacement")]
fn both_perpendicular_glyphs_disappear(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_tool::marks_are_gone(world, "Perpendicular");
}

#[when("the user undo and redo removal")]
fn undo_and_redo_removal(world: &mut BddWorld) {
    relation_tool::undo_and_redo(world, "Perpendicular", [2, 0]);
}

#[when("the user invoke Perpendicular and select the line then ellipse again")]
fn invoke_perpendicular_again(world: &mut BddWorld) {
    let targets = relation_tool::line_and_ellipse(world, relation_tool::ON_UPRIGHT_ELLIPSE);
    relation_tool::select(world, "Perpendicular", &targets);
}
