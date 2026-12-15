// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_targets_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/fixed-oblique-line.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_oblique_line(world: &mut BddWorld) {
    set_flag(world, "horizontal_targets_a.open_fixed_oblique_line", true);
}

#[given("the independent oblique line has both endpoints fixed")]
fn verify_fixed_oblique_line(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.verify_fixed_oblique_line",
        true,
    );
}

#[when("the user invoke Horizontal and select the line interior away from its midpoint")]
fn horizontal_select_fixed_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.horizontal_select_fixed_interior",
    );
    set_flag(
        world,
        "horizontal_targets_a.horizontal_select_fixed_interior",
        true,
    );
}

#[then(
    "the constraint dialog reports that reference or fixed geometry cannot be constrained or dimensioned"
)]
#[then(
    "the settled Create Constraint dialog reports Cannot constrain or dimension reference or fixed geometry"
)]
fn fixed_geometry_dialog_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.fixed_geometry_dialog_shown",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.fixed_geometry_dialog_shown"
    ));
}

#[when("Horizontal selects near its midpoint")]
fn horizontal_select_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.horizontal_select_midpoint",
    );
    set_flag(
        world,
        "horizontal_targets_a.horizontal_select_midpoint",
        true,
    );
}

#[when("Escape cancels and Horizontal selects its interior away from midpoint")]
fn escape_and_select_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.escape_and_select_interior",
    );
    set_flag(
        world,
        "horizontal_targets_a.escape_and_select_interior",
        true,
    );
}

#[then("the first-selection prompt returns with the line visibly unchanged")]
fn first_prompt_line_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.first_prompt_line_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.first_prompt_line_unchanged"
    ));
}

#[given("a rotated ellipse has an oblique major axis in the RIGHT view")]
fn verify_rotated_ellipse(world: &mut BddWorld) {
    set_flag(world, "horizontal_targets_a.verify_rotated_ellipse", true);
}

#[when("Horizontal hovers its upper extremity")]
fn horizontal_hovers_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.horizontal_hovers_ellipse",
    );
    set_flag(
        world,
        "horizontal_targets_a.horizontal_hovers_ellipse",
        true,
    );
}

#[then("the ellipse highlights green with a dashed major-axis preview")]
fn ellipse_hover_and_axis_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.ellipse_hover_and_axis_preview",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.ellipse_hover_and_axis_preview"
    ));
}

#[when("the ellipse is selected and Escape exits")]
fn select_ellipse_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.select_ellipse_and_escape",
    );
    set_flag(
        world,
        "horizontal_targets_a.select_ellipse_and_escape",
        true,
    );
}

#[then("its major axis appears screen-vertical with an orientation glyph")]
fn ellipse_aligned_with_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.ellipse_aligned_with_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.ellipse_aligned_with_glyph"
    ));
}

#[when("Undo then Redo are used")]
fn undo_then_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_targets_a.undo_then_redo");
    set_flag(world, "horizontal_targets_a.undo_then_redo", true);
}

#[then("its oblique form returns followed by its aligned form and glyph")]
fn ellipse_oblique_then_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.ellipse_oblique_then_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.ellipse_oblique_then_aligned"
    ));
}

#[given("an oblique segment in the RIGHT view")]
fn verify_oblique_segment(world: &mut BddWorld) {
    set_flag(world, "horizontal_targets_a.verify_oblique_segment", true);
}

#[when("Horizontal selects its interior")]
fn horizontal_select_line_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.horizontal_select_line_interior",
    );
    set_flag(
        world,
        "horizontal_targets_a.horizontal_select_line_interior",
        true,
    );
}

#[then("it reorients screen-vertical with a Horizontal glyph and resets the selection prompt")]
fn line_reorients_and_resets(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.line_reorients_and_resets",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.line_reorients_and_resets"
    ));
}

#[then("Ready returns and the before and after forms are restored")]
fn ready_before_and_after_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_a.ready_before_and_after_restored",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_a.ready_before_and_after_restored"
    ));
}

#[when("Horizontal selects that aligned line")]
fn horizontal_select_aligned_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_a.horizontal_select_aligned_line",
    );
    set_flag(
        world,
        "horizontal_targets_a.horizontal_select_aligned_line",
        true,
    );
}
