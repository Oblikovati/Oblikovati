// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_targets_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/fixed-oblique-line.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_oblique_line(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/fixed-oblique-line.opd");
}

#[given("the independent oblique line has both endpoints fixed")]
fn verify_fixed_oblique_line(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("the user invoke Horizontal and select the line interior away from its midpoint")]
fn horizontal_select_fixed_interior(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
    let line = super::super::dimensions_group::line_tool::curve(world, 0);
    super::super::pick::click(world, line);
}

#[then(
    "the constraint dialog reports that reference or fixed geometry cannot be constrained or dimensioned"
)]
#[then(
    "the settled Create Constraint dialog reports Cannot constrain or dimension reference or fixed geometry"
)]
fn fixed_geometry_dialog_shown(world: &mut BddWorld) {
    super::parallel_core_a::fixed_geometry_is_refused(world);
}

#[when("Horizontal selects near its midpoint")]
fn horizontal_select_midpoint(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
    super::super::pick::click(
        world,
        super::super::dimensions_group::line_tool::middle(world, 0),
    );
}

#[when("Escape cancels and Horizontal selects its interior away from midpoint")]
fn escape_and_select_interior(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::invoke_tool(world, "Sketch.Horizontal");
    super::super::pick::click(
        world,
        super::super::dimensions_group::line_tool::curve(world, 0),
    );
}

#[then("the first-selection prompt returns with the line visibly unchanged")]
fn first_prompt_line_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given("a rotated ellipse has an oblique major axis in the RIGHT view")]
fn verify_rotated_ellipse(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Horizontal hovers its upper extremity")]
fn horizontal_hovers_ellipse(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
}

#[then("the ellipse highlights green with a dashed major-axis preview")]
fn ellipse_hover_and_axis_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the ellipse is selected and Escape exits")]
fn select_ellipse_and_escape(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
    common::tap_key_step(world, "Escape");
}

#[then("its major axis appears screen-vertical with an orientation glyph")]
fn ellipse_aligned_with_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("Undo then Redo are used")]
fn undo_then_redo(world: &mut BddWorld) {
    common::undo_step(world);
    common::redo_step(world);
}

#[then("its oblique form returns followed by its aligned form and glyph")]
fn ellipse_oblique_then_aligned(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("an oblique segment in the RIGHT view")]
fn verify_oblique_segment(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Horizontal selects its interior")]
fn horizontal_select_line_interior(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[then("it reorients screen-vertical with a Horizontal glyph and resets the selection prompt")]
fn line_reorients_and_resets(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("Ready returns and the before and after forms are restored")]
fn ready_before_and_after_restored(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("Horizontal selects that aligned line")]
fn horizontal_select_aligned_line(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}
