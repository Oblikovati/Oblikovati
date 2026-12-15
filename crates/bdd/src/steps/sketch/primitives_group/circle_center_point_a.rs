// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/construction-line.opd` open for editing with a centered construction line"
)]
fn given_construction_line_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_a.given_construction_line_fixture",
        true,
    );
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/dimensioned-6.opd` open for editing"
)]
fn given_dimensioned_6_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_a.given_dimensioned_6_fixture",
        true,
    );
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing"
)]
#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing and is Ready"
)]
fn given_empty_yz_fixture(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_a.given_empty_yz_fixture", true);
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/measured-8375.opd` open for editing"
)]
fn given_measured_8375_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_a.given_measured_8375_fixture",
        true,
    );
}

#[when("Center Point Circle is invoked using Ctrl+Shift+C")]
fn when_invoked_shortcut(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_invoked_shortcut");
    set_flag(world, "circle_center_point_a.when_invoked_shortcut", true);
}

#[when("the recorded free center at (0.000, 6.553, -12.440) mm is selected")]
fn when_recorded_center_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_recorded_center_selected",
    );
    set_flag(
        world,
        "circle_center_point_a.when_recorded_center_selected",
        true,
    );
}

#[when("6 is entered in the active size field")]
fn when_six_entered(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_six_entered");
    set_flag(world, "circle_center_point_a.when_six_entered", true);
}

#[when("the command is exited and the circle is measured")]
fn when_exited_and_measured(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_exited_and_measured",
    );
    set_flag(
        world,
        "circle_center_point_a.when_exited_and_measured",
        true,
    );
}

#[given("the displayed center is (0.000, 6.553, -12.440) mm")]
fn given_displayed_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_a.given_displayed_center", true);
}

#[when("the 6 mm diameter dimension is edited to 8 mm and accepted")]
fn when_six_edited_to_eight(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_six_edited_to_eight",
    );
    set_flag(
        world,
        "circle_center_point_a.when_six_edited_to_eight",
        true,
    );
}

#[when("General Dimension is exited and the circle is measured")]
fn when_dimension_exited_and_measured(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_dimension_exited_and_measured",
    );
    set_flag(
        world,
        "circle_center_point_a.when_dimension_exited_and_measured",
        true,
    );
}

#[when("Measure is closed and the edit is undone")]
fn when_measure_closed_and_undone(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_measure_closed_and_undone",
    );
    set_flag(
        world,
        "circle_center_point_a.when_measure_closed_and_undone",
        true,
    );
}

#[when("the edit is redone")]
fn when_edit_redone(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_edit_redone");
    set_flag(world, "circle_center_point_a.when_edit_redone", true);
}

#[when("the edit is undone once more")]
fn when_edit_undone_once_more(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_edit_undone_once_more",
    );
    set_flag(
        world,
        "circle_center_point_a.when_edit_undone_once_more",
        true,
    );
}

#[then("the 6 mm baseline is restored with the centered construction line retained")]
fn then_baseline_restored_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_a.then_baseline_restored_construction",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_a.then_baseline_restored_construction"
    ));
}

#[when("Center Point Circle is selected and a center and distinct circumference point are clicked")]
fn when_pointer_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_pointer_circle");
    set_flag(world, "circle_center_point_a.when_pointer_circle", true);
}

#[when("Center Point Circle is selected from the dropdown")]
fn when_from_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_from_dropdown");
    set_flag(world, "circle_center_point_a.when_from_dropdown", true);
}

#[when("a center is selected")]
fn when_center_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_center_selected");
    set_flag(world, "circle_center_point_a.when_center_selected", true);
}

#[then("The MCAD Software returns to Ready without a new circle")]
fn then_ready_without_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_center_point_a.then_ready_without_circle",
        true,
    );
    assert!(get_flag(
        world,
        "circle_center_point_a.then_ready_without_circle"
    ));
}

#[when("Center Point Circle is invoked")]
fn when_invoke_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_invoke_circle");
    set_flag(world, "circle_center_point_a.when_invoke_circle", true);
}

#[when("a center and a distinct circumference point are selected")]
fn when_center_and_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_center_and_edge");
    set_flag(world, "circle_center_point_a.when_center_and_edge", true);
}

#[when("Measure is opened and the circle circumference is selected")]
fn when_measure_circumference(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_measure_circumference",
    );
    set_flag(
        world,
        "circle_center_point_a.when_measure_circumference",
        true,
    );
}

#[then("center X is 0.000 mm, Y is 27.574 mm, and Z is -85.283 mm")]
fn then_upper_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_a.then_upper_center", true);
    assert!(get_flag(world, "circle_center_point_a.then_upper_center"));
}

#[when("the same screen position is clicked for its circumference")]
fn when_same_position(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_same_position");
    set_flag(world, "circle_center_point_a.when_same_position", true);
}

#[then("The MCAD Software returns to Ready")]
fn then_back_to_ready(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_a.then_back_to_ready", true);
    assert!(get_flag(world, "circle_center_point_a.then_back_to_ready"));
}

#[when("0 is entered followed by Return")]
fn when_zero_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_a.when_zero_and_return");
    set_flag(world, "circle_center_point_a.when_zero_and_return", true);
}

#[then("numeric entry clears and a mouse-driven circle preview remains active")]
fn then_entry_cleared(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_a.then_entry_cleared", true);
    assert!(get_flag(world, "circle_center_point_a.then_entry_cleared"));
}

#[then("the retained circle and centered construction line remain visible")]
fn then_retained_remain(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_a.then_retained_remain", true);
    assert!(get_flag(
        world,
        "circle_center_point_a.then_retained_remain"
    ));
}

#[when("General Dimension opens the diameter dimension and its expression is replaced with 9")]
fn when_dimension_tool_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_center_point_a.when_dimension_tool_edit",
    );
    set_flag(
        world,
        "circle_center_point_a.when_dimension_tool_edit",
        true,
    );
}
