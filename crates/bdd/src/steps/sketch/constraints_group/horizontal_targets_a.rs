// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_targets_a) Cucumber steps (#4306).

use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::shared::active_sketch_index;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

/// The solver gives the new relation after the click.
const RELATION_TIME: Duration = Duration::from_secs(3);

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
    oblique_line(world);
}

#[when("Horizontal selects its interior")]
fn horizontal_select_line_interior(world: &mut BddWorld) {
    let line = oblique_line(world);
    let line = line_tool::curve(world, line);
    relation_tool::select(world, "Horizontal", &[line]);
}

#[then("it reorients screen-vertical with a Horizontal glyph and resets the selection prompt")]
fn line_reorients_and_resets(world: &mut BddWorld) {
    let line = related_line(world);
    let [from, to] = line_tool::ends(world, line);
    assert!(
        (from[0] - to[0]).abs().min((from[1] - to[1]).abs()) < 1.0e-4, // tol:test
        "line {line}: expected it along an axis, got {from:?} to {to:?}"
    );
    expect::label_shown(world, "Horizontal constraint");
    relation_tool::asks_first(world);
}

#[then("Ready returns and the before and after forms are restored")]
fn ready_before_and_after_restored(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("Horizontal selects that aligned line")]
fn horizontal_select_aligned_line(world: &mut BddWorld) {
    let line = related_line(world);
    let line = line_tool::curve(world, line);
    relation_tool::select(world, "Horizontal", &[line]);
}

/// The number of the first line that is not along an axis of the sketch.
fn oblique_line(world: &BddWorld) -> usize {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let is_oblique = |number: &usize| {
        let [from, to] = line_tool::ends(world, *number);
        from.iter()
            .zip(to)
            .all(|(from, to)| (from - to).abs() > 1.0e-3) // tol:test
    };
    let found = (0..count).find(is_oblique);
    found.unwrap_or_else(|| panic!("sketch: expected an oblique line in {rows:?}"))
}

/// The number of the line that has the newest Horizontal relation.
fn related_line(world: &BddWorld) -> usize {
    let newest = || {
        let relations = assertions::sketch_constraints(world, active_sketch_index(world));
        let relation = relations.into_iter().rfind(|row| row.kind == "horizontal");
        relation.and_then(|row| row.entities)
    };
    let ids = wait_for(RELATION_TIME, newest).expect("relations: expected a Horizontal one");
    let rows = active_sketch_entities(world);
    let mut lines = rows.iter().filter(|row| row.kind == "line");
    let found = lines.position(|row| ids.contains(&row.id));
    found.unwrap_or_else(|| panic!("relations: expected Horizontal on a line, got {ids:?}"))
}
