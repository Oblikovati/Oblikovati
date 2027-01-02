// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_fixtures) Cucumber steps (#4306).

use super::super::dimensions_group::line_tool;
use super::relation_flow::{self, Slope};
use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

pub(super) const VERTICAL: &str = "Vertical";

/// How many lines the sketch has.
fn expect_lines(world: &BddWorld) -> usize {
    let rows = active_sketch_entities(world);
    rows.iter().filter(|row| row.kind == "line").count()
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_oblique_rectangle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/oblique-rectangle.opd");
}

#[given("the rectangle is oblique and has no Horizontal relation on the edge to be selected")]
fn verify_oblique_rectangle_no_horizontal(world: &mut BddWorld) {
    for side in 0..4 {
        relation_flow::line_is(world, side, Slope::Oblique);
    }
    relation_flow::has(world, "Horizontal", 0);
}

#[when("the user invokes Vertical and select an edge")]
fn vertical_select_rectangle_edge(world: &mut BddWorld) {
    let edge = line_tool::curve(world, 0);
    relation_flow::relate(world, VERTICAL, &[edge]);
}

#[then("the rectangle visibly reorients")]
fn rectangle_reorients_vertical(world: &mut BddWorld) {
    trace::is_changed(world);
    relation_flow::line_is(world, 0, Slope::Level);
}

#[then("the result remains")]
fn rectangle_result_remains(world: &mut BddWorld) {
    relation_flow::last_relation_remains(world);
}

#[given("the independent oblique line is fixed")]
#[given("the independent oblique line has been fixed")]
fn verify_fixed_oblique_line_vertical(world: &mut BddWorld) {
    relation_flow::line_is(world, 0, Slope::Oblique);
    relation_flow::has(world, "Fix", 2);
}

#[when("Vertical selects its interior")]
#[when("Vertical selects its interior away from midpoint")]
fn vertical_select_target_interior(world: &mut BddWorld) {
    // The line that the user draws is the last one, and it is the subject of its scenario.
    let count = expect_lines(world);
    let line = line_tool::curve(world, if count > 2 { count - 1 } else { 0 });
    relation_tool::select(world, VERTICAL, &[line]);
}

#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
fn vertical_fixed_geometry_dialog(world: &mut BddWorld) {
    super::parallel_core_a::fixed_geometry_is_refused(world);
}

#[then("the first-selection prompt precedes Ready and the fixed line remains visibly in place")]
fn first_prompt_precedes_ready_fixed_line(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, VERTICAL, 0);
    relation_flow::has(world, "Fix", 2);
}

#[then("the first-selection prompt returns")]
fn vertical_first_prompt_returns(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("Ready returns with the oblique line and lock glyph visibly retained")]
fn ready_oblique_line_and_lock_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::line_is(world, 0, Slope::Oblique);
    relation_tool::marks_are_shown(world, "Fix", 2);
}

#[then("no Vertical glyph is added to that line")]
fn no_vertical_glyph_added(world: &mut BddWorld) {
    relation_tool::marks_are_gone(world, VERTICAL);
    trace::is_unchanged(world);
}

#[given("the user invokes Vertical and selects one endpoint of its unconstrained line")]
fn vertical_select_one_endpoint(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    let [_, end] = line_tool::both_ends(world, 0);
    common::invoke_tool(world, "Sketch.Vertical");
    super::super::pick::click(world, end);
    super::point_pair::asks_for_second(world);
}

#[when("the user presses Escape before selecting a second point")]
fn presses_escape_before_second_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}
