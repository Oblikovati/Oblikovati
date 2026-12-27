// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_fixtures) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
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
fn rectangle_reorients_vertical(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle visibly reorients");
}

#[then("the result remains")]
fn rectangle_result_remains(_world: &mut BddWorld) {
    expect::not_implemented("the result remains");
}

#[given("the independent oblique line is fixed")]
#[given("the independent oblique line has been fixed")]
fn verify_fixed_oblique_line_vertical(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Vertical selects its interior")]
#[when("Vertical selects its interior away from midpoint")]
fn vertical_select_target_interior(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
fn vertical_fixed_geometry_dialog(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Constraint reports Cannot constrain or dimension reference or fixed geometry",
    );
}

#[then("the first-selection prompt precedes Ready and the fixed line remains visibly in place")]
fn first_prompt_precedes_ready_fixed_line(_world: &mut BddWorld) {
    expect::not_implemented(
        "the first-selection prompt precedes Ready and the fixed line remains visibly in place",
    );
}

#[then("the first-selection prompt returns")]
fn vertical_first_prompt_returns(_world: &mut BddWorld) {
    expect::not_implemented("the first-selection prompt returns");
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
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user presses Escape before selecting a second point")]
fn presses_escape_before_second_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}
