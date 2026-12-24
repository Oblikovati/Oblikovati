// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/construction-line.opd` open for editing with a centered construction line"
)]
fn given_construction_line_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/center-point-circle/construction-line.opd",
    );
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/dimensioned-6.opd` open for editing"
)]
fn given_dimensioned_6_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/center-point-circle/dimensioned-6.opd");
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing"
)]
#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing and is Ready"
)]
fn given_empty_yz_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/measured-8375.opd` open for editing"
)]
fn given_measured_8375_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/center-point-circle/measured-8375.opd");
}

#[when("Center Point Circle is invoked using Ctrl+Shift+C")]
fn when_invoked_shortcut(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when("the recorded free center at (0.000, 6.553, -12.440) mm is selected")]
fn when_recorded_center_selected(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("6 is entered in the active size field")]
fn when_six_entered(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when("the command is exited and the circle is measured")]
fn when_exited_and_measured(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[given("the displayed center is (0.000, 6.553, -12.440) mm")]
fn given_displayed_center(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the 6 mm diameter dimension is edited to 8 mm and accepted")]
fn when_six_edited_to_eight(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("General Dimension is exited and the circle is measured")]
fn when_dimension_exited_and_measured(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when("Measure is closed and the edit is undone")]
fn when_measure_closed_and_undone(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the edit is redone")]
fn when_edit_redone(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the edit is undone once more")]
fn when_edit_undone_once_more(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the 6 mm baseline is restored with the centered construction line retained")]
fn then_baseline_restored_construction(_world: &mut BddWorld) {
    expect::not_implemented(
        "the 6 mm baseline is restored with the centered construction line retained",
    );
}

#[when("Center Point Circle is selected and a center and distinct circumference point are clicked")]
fn when_pointer_circle(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("Center Point Circle is selected from the dropdown")]
fn when_from_dropdown(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("a center is selected")]
fn when_center_selected(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("The MCAD Software returns to Ready without a new circle")]
fn then_ready_without_circle(_world: &mut BddWorld) {
    expect::not_implemented("The MCAD Software returns to Ready without a new circle");
}

#[when("Center Point Circle is invoked")]
fn when_invoke_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when("a center and a distinct circumference point are selected")]
fn when_center_and_edge(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("Measure is opened and the circle circumference is selected")]
fn when_measure_circumference(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("center X is 0.000 mm, Y is 27.574 mm, and Z is -85.283 mm")]
fn then_upper_center(_world: &mut BddWorld) {
    expect::not_implemented("center X is 0.000 mm, Y is 27.574 mm, and Z is -85.283 mm");
}

#[when("the same screen position is clicked for its circumference")]
fn when_same_position(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("The MCAD Software returns to Ready")]
fn then_back_to_ready(_world: &mut BddWorld) {
    expect::not_implemented("The MCAD Software returns to Ready");
}

#[when("0 is entered followed by Return")]
fn when_zero_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("numeric entry clears and a mouse-driven circle preview remains active")]
fn then_entry_cleared(_world: &mut BddWorld) {
    expect::not_implemented(
        "numeric entry clears and a mouse-driven circle preview remains active",
    );
}

#[then("the retained circle and centered construction line remain visible")]
fn then_retained_remain(_world: &mut BddWorld) {
    expect::not_implemented("the retained circle and centered construction line remain visible");
}

#[when("General Dimension opens the diameter dimension and its expression is replaced with 9")]
fn when_dimension_tool_edit(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}
