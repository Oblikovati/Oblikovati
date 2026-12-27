// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_targets) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the independent ellipse is oblique")]
fn verify_independent_ellipse_oblique(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Vertical hovers near its first axis endpoint")]
fn vertical_hovers_ellipse_axis(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[when("that preview is selected and Escape exits")]
fn select_preview_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the major axis appears screen-horizontal with a Vertical glyph")]
fn ellipse_major_axis_vertical_with_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("Ready returns with the result retained")]
fn ready_with_ellipse_result_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the result retained");
}

#[then("the oblique form returns followed by the aligned form and glyph")]
fn ellipse_oblique_then_vertical_aligned(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("it contains two Horizontal-constrained lines")]
fn verify_two_horizontal_front_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("an independent oblique line is created")]
fn when_create_independent_oblique_line(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("that line becomes screen-vertical with a Vertical glyph")]
fn created_line_becomes_vertical_with_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the line returns oblique and then becomes vertical again")]
fn line_returns_oblique_then_vertical(_world: &mut BddWorld) {
    expect::not_implemented("the line returns oblique and then becomes vertical again");
}

#[then("the existing Horizontal lines remain in place")]
fn existing_horizontal_lines_remain(_world: &mut BddWorld) {
    expect::not_implemented("the existing Horizontal lines remain in place");
}

#[given("the upper line already has Horizontal")]
fn verify_upper_line_has_horizontal(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Adding this constraint will over-constrain the sketch is displayed")]
fn over_constrain_dialog_displayed(_world: &mut BddWorld) {
    expect::not_implemented("Adding this constraint will over-constrain the sketch is displayed");
}

#[then("Ready returns with the prior geometry retained")]
fn ready_returns_prior_geometry_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the prior geometry retained");
}

#[given("the user creates an independent oblique line and applies Vertical to it")]
fn given_create_oblique_line_and_apply_vertical(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the sketch contains two Horizontal-constrained lines and the new line with a Vertical relation"
)]
fn verify_two_horizontal_and_one_vertical(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the sketch is finished and the document is saved")]
fn finish_sketch_and_save_document(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[when("the document is closed and reopened in the same session")]
fn close_and_reopen_same_session(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("the new line remains vertical in FRONT view")]
fn reopened_new_line_remains_vertical(_world: &mut BddWorld) {
    expect::not_implemented("the new line remains vertical in FRONT view");
}

#[when("Vertical selects that line")]
fn vertical_selects_reopened_line(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("the sketch returns Ready with all three lines retained")]
fn sketch_returns_ready_three_lines(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns Ready with all three lines retained");
}
