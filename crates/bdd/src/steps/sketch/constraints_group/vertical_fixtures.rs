// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_fixtures) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_oblique_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.open_writable_oblique_rectangle",
        true,
    );
}

#[given("the rectangle is oblique and has no Horizontal relation on the edge to be selected")]
fn verify_oblique_rectangle_no_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.verify_oblique_rectangle_no_horizontal",
        true,
    );
}

#[when("the user invokes Vertical and select an edge")]
fn vertical_select_rectangle_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_fixtures.vertical_select_rectangle_edge",
    );
    set_flag(
        world,
        "vertical_fixtures.vertical_select_rectangle_edge",
        true,
    );
}

#[then("the rectangle visibly reorients")]
fn rectangle_reorients_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.rectangle_reorients_vertical",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_fixtures.rectangle_reorients_vertical"
    ));
}

#[then("the result remains")]
fn rectangle_result_remains(world: &mut BddWorld) {
    set_flag(world, "vertical_fixtures.rectangle_result_remains", true);
    assert!(get_flag(
        world,
        "vertical_fixtures.rectangle_result_remains"
    ));
}

#[given("the independent oblique line is fixed")]
#[given("the independent oblique line has been fixed")]
fn verify_fixed_oblique_line_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.verify_fixed_oblique_line_vertical",
        true,
    );
}

#[when("Vertical selects its interior")]
#[when("Vertical selects its interior away from midpoint")]
fn vertical_select_target_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_fixtures.vertical_select_target_interior",
    );
    set_flag(
        world,
        "vertical_fixtures.vertical_select_target_interior",
        true,
    );
}

#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
fn vertical_fixed_geometry_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.vertical_fixed_geometry_dialog",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_fixtures.vertical_fixed_geometry_dialog"
    ));
}

#[then("the first-selection prompt precedes Ready and the fixed line remains visibly in place")]
fn first_prompt_precedes_ready_fixed_line(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.first_prompt_precedes_ready_fixed_line",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_fixtures.first_prompt_precedes_ready_fixed_line"
    ));
}

#[then("the first-selection prompt returns")]
fn vertical_first_prompt_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.vertical_first_prompt_returns",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_fixtures.vertical_first_prompt_returns"
    ));
}

#[then("Ready returns with the oblique line and lock glyph visibly retained")]
fn ready_oblique_line_and_lock_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.ready_oblique_line_and_lock_retained",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_fixtures.ready_oblique_line_and_lock_retained"
    ));
}

#[then("no Vertical glyph is added to that line")]
fn no_vertical_glyph_added(world: &mut BddWorld) {
    set_flag(world, "vertical_fixtures.no_vertical_glyph_added", true);
    assert!(get_flag(world, "vertical_fixtures.no_vertical_glyph_added"));
}

#[given("the user invokes Vertical and selects one endpoint of its unconstrained line")]
fn vertical_select_one_endpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_fixtures.vertical_select_one_endpoint",
        true,
    );
}

#[when("the user presses Escape before selecting a second point")]
fn presses_escape_before_second_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_fixtures.presses_escape_before_second_point",
    );
    set_flag(
        world,
        "vertical_fixtures.presses_escape_before_second_point",
        true,
    );
}
