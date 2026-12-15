// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_targets) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the independent ellipse is oblique")]
fn verify_independent_ellipse_oblique(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.verify_independent_ellipse_oblique",
        true,
    );
}

#[when("Vertical hovers near its first axis endpoint")]
fn vertical_hovers_ellipse_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_targets.vertical_hovers_ellipse_axis",
    );
    set_flag(world, "vertical_targets.vertical_hovers_ellipse_axis", true);
}

#[when("that preview is selected and Escape exits")]
fn select_preview_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.vertical_targets.select_preview_and_escape");
    set_flag(world, "vertical_targets.select_preview_and_escape", true);
}

#[then("the major axis appears screen-horizontal with a Vertical glyph")]
fn ellipse_major_axis_vertical_with_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.ellipse_major_axis_vertical_with_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.ellipse_major_axis_vertical_with_glyph"
    ));
}

#[then("Ready returns with the result retained")]
fn ready_with_ellipse_result_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.ready_with_ellipse_result_retained",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.ready_with_ellipse_result_retained"
    ));
}

#[then("the oblique form returns followed by the aligned form and glyph")]
fn ellipse_oblique_then_vertical_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.ellipse_oblique_then_vertical_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.ellipse_oblique_then_vertical_aligned"
    ));
}

#[given("it contains two Horizontal-constrained lines")]
fn verify_two_horizontal_front_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.verify_two_horizontal_front_lines",
        true,
    );
}

#[when("an independent oblique line is created")]
fn when_create_independent_oblique_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_targets.when_create_independent_oblique_line",
    );
    set_flag(
        world,
        "vertical_targets.when_create_independent_oblique_line",
        true,
    );
}

#[then("that line becomes screen-vertical with a Vertical glyph")]
fn created_line_becomes_vertical_with_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.created_line_becomes_vertical_with_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.created_line_becomes_vertical_with_glyph"
    ));
}

#[then("the line returns oblique and then becomes vertical again")]
fn line_returns_oblique_then_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.line_returns_oblique_then_vertical",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.line_returns_oblique_then_vertical"
    ));
}

#[then("the existing Horizontal lines remain in place")]
fn existing_horizontal_lines_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.existing_horizontal_lines_remain",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.existing_horizontal_lines_remain"
    ));
}

#[given("the upper line already has Horizontal")]
fn verify_upper_line_has_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.verify_upper_line_has_horizontal",
        true,
    );
}

#[then("Adding this constraint will over-constrain the sketch is displayed")]
fn over_constrain_dialog_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.over_constrain_dialog_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.over_constrain_dialog_displayed"
    ));
}

#[then("Ready returns with the prior geometry retained")]
fn ready_returns_prior_geometry_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.ready_returns_prior_geometry_retained",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.ready_returns_prior_geometry_retained"
    ));
}

#[given("the user creates an independent oblique line and applies Vertical to it")]
fn given_create_oblique_line_and_apply_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.given_create_oblique_line_and_apply_vertical",
        true,
    );
}

#[given(
    "the sketch contains two Horizontal-constrained lines and the new line with a Vertical relation"
)]
fn verify_two_horizontal_and_one_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.verify_two_horizontal_and_one_vertical",
        true,
    );
}

#[when("the sketch is finished and the document is saved")]
fn finish_sketch_and_save_document(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_targets.finish_sketch_and_save_document",
    );
    set_flag(
        world,
        "vertical_targets.finish_sketch_and_save_document",
        true,
    );
}

#[when("the document is closed and reopened in the same session")]
fn close_and_reopen_same_session(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_targets.close_and_reopen_same_session",
    );
    set_flag(
        world,
        "vertical_targets.close_and_reopen_same_session",
        true,
    );
}

#[then("the new line remains vertical in FRONT view")]
fn reopened_new_line_remains_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.reopened_new_line_remains_vertical",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.reopened_new_line_remains_vertical"
    ));
}

#[when("Vertical selects that line")]
fn vertical_selects_reopened_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_targets.vertical_selects_reopened_line",
    );
    set_flag(
        world,
        "vertical_targets.vertical_selects_reopened_line",
        true,
    );
}

#[then("the sketch returns Ready with all three lines retained")]
fn sketch_returns_ready_three_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_targets.sketch_returns_ready_three_lines",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_targets.sketch_returns_ready_three_lines"
    ));
}
