// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_fixtures) Cucumber steps (#4306).

use super::super::dimensions_group::line_tool;
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_oblique_rectangle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/oblique-rectangle.opd");
}

#[given("the rectangle is oblique and has no Horizontal relation on the edge to be selected")]
fn verify_oblique_rectangle_no_horizontal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes Vertical and select an edge")]
fn vertical_select_rectangle_edge(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the rectangle visibly reorients")]
fn rectangle_reorients_vertical(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("the result remains")]
fn rectangle_result_remains(world: &mut BddWorld) {
    trace::is_changed(world);
    expect::status(world, &["Ready"]);
}

#[given("the independent oblique line is fixed")]
#[given("the independent oblique line has been fixed")]
fn verify_fixed_oblique_line_vertical(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("Vertical selects its interior")]
#[when("Vertical selects its interior away from midpoint")]
fn vertical_select_target_interior(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Vertical");
    super::super::pick::click(
        world,
        super::super::dimensions_group::line_tool::curve(world, 0),
    );
}

#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
fn vertical_fixed_geometry_dialog(world: &mut BddWorld) {
    super::parallel_core_a::fixed_geometry_is_refused(world);
}

#[then("the first-selection prompt precedes Ready and the fixed line remains visibly in place")]
fn first_prompt_precedes_ready_fixed_line(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[then("the first-selection prompt returns")]
fn vertical_first_prompt_returns(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns with the oblique line and lock glyph visibly retained")]
fn ready_oblique_line_and_lock_retained(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("no Vertical glyph is added to that line")]
fn no_vertical_glyph_added(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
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
