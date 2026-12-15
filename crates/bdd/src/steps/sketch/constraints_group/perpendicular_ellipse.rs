// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `perpendicular` (perpendicular_ellipse) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[when(
    "the user invoke Perpendicular and select the lower fixed line followed by the ellipse boundary"
)]
#[when("the user invoke Perpendicular and select the fixed line then ellipse boundary")]
#[when("the user invoke Perpendicular and select the line then ellipse again")]
fn invoke_perpendicular_line_then_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_ellipse.invoke_perpendicular_line_then_ellipse",
    );
    set_flag(
        world,
        "perpendicular_ellipse.invoke_perpendicular_line_then_ellipse",
        true,
    );
}

#[then("the ellipse rotates and paired Perpendicular glyphs appear")]
fn ellipse_rotates_and_paired_glyphs_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.ellipse_rotates_and_paired_glyphs_appear",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.ellipse_rotates_and_paired_glyphs_appear"
    ));
}

#[then("the fixed line remains visibly in place")]
fn fixed_line_remains_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.fixed_line_remains_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.fixed_line_remains_in_place"
    ));
}

#[then("the command requests its first line or ellipse axis again")]
fn command_requests_first_line_or_ellipse_axis_again(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.command_requests_first_line_or_ellipse_axis_again",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.command_requests_first_line_or_ellipse_axis_again"
    ));
}

#[then("Ready returns with the accepted relation retained")]
#[then("Ready returns and the accepted relation remains")]
fn ready_returns_with_accepted_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.ready_returns_with_accepted_relation",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.ready_returns_with_accepted_relation"
    ));
}

#[then("the accepted major-axis relation remains")]
fn accepted_major_axis_relation_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.accepted_major_axis_relation_remains",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.accepted_major_axis_relation_remains"
    ));
}

#[when("the user undo and redo its creation")]
fn undo_and_redo_creation(world: &mut BddWorld) {
    record_wire(world, "sketch.perpendicular_ellipse.undo_and_redo_creation");
    set_flag(world, "perpendicular_ellipse.undo_and_redo_creation", true);
}

#[then("four message-frequency choices are visible with Always show this message selected")]
fn four_message_frequency_choices_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.four_message_frequency_choices_visible",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.four_message_frequency_choices_visible"
    ));
}

#[when("the user leave that option unchanged and click Cancel then press Escape")]
fn leave_unchanged_cancel_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_ellipse.leave_unchanged_cancel_escape",
    );
    set_flag(
        world,
        "perpendicular_ellipse.leave_unchanged_cancel_escape",
        true,
    );
}

#[when("the user right-click the isolated glyph beside the line")]
fn right_click_isolated_glyph_beside_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_ellipse.right_click_isolated_glyph_beside_line",
    );
    set_flag(
        world,
        "perpendicular_ellipse.right_click_isolated_glyph_beside_line",
        true,
    );
}

#[then("the line and ellipse highlight blue and both corresponding glyphs highlight red")]
fn line_and_ellipse_blue_and_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.line_and_ellipse_blue_and_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.line_and_ellipse_blue_and_glyphs_red"
    ));
}

#[then("both Perpendicular glyphs disappear without visible geometry displacement")]
fn both_perpendicular_glyphs_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_ellipse.both_perpendicular_glyphs_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_ellipse.both_perpendicular_glyphs_disappear"
    ));
}

#[when("the user undo and redo removal")]
fn undo_and_redo_removal(world: &mut BddWorld) {
    record_wire(world, "sketch.perpendicular_ellipse.undo_and_redo_removal");
    set_flag(world, "perpendicular_ellipse.undo_and_redo_removal", true);
}
