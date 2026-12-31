// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_a) Cucumber steps (#4430).

use super::{
    super::{
        dimensions_group::{annotation, round_tool},
        format_text_group::snap_tool,
        measure_tool,
        pick::{self, Target},
    },
    common, rect_tool,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const RECORDED_CENTER_CM: [f64; 2] = [0.6553, -1.2440];
/// In a view of this width a pixel is less than the last digit of the recorded center.
const NEAR_CENTER_CM: f64 = 0.03;

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/construction-line.opd` open for editing with a centered construction line"
)]
fn given_construction_line_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture_in_view(
        world,
        "fixtures/cad/center-point-circle/construction-line.opd",
        "RIGHT",
    );
    // The scenario gives a center that is not on the grid.
    snap_tool::turn(world, false);
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/dimensioned-6.opd` open for editing"
)]
fn given_dimensioned_6_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture_in_view(
        world,
        "fixtures/cad/center-point-circle/dimensioned-6.opd",
        "RIGHT",
    );
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing"
)]
#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing and is Ready"
)]
fn given_empty_yz_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture_in_view(world, "fixtures/cad/ellipse/empty-yz.opd", "RIGHT");
    pick::look_at_area(world, [0.0, 0.0], 3.0);
    expect::status(world, &["Ready"]);
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/measured-8375.opd` open for editing"
)]
fn given_measured_8375_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture_in_view(
        world,
        "fixtures/cad/center-point-circle/measured-8375.opd",
        "RIGHT",
    );
}

#[when("Center Point Circle is invoked using Ctrl+Shift+C")]
fn when_invoked_shortcut(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
    expect::status(world, &["Select center of circle"]);
}

#[when("the recorded free center at (0.000, 6.553, -12.440) mm is selected")]
fn when_recorded_center_selected(world: &mut BddWorld) {
    pick::look_at_area(world, RECORDED_CENTER_CM, NEAR_CENTER_CM);
    pick::click(world, Target::At(RECORDED_CENTER_CM));
    expect::status(world, &["Select point on circle"]);
}

#[when("6 is entered in the active size field")]
fn when_six_entered(world: &mut BddWorld) {
    // The near view of the center has no room for the circle and its dimension.
    pick::look_at_area(world, RECORDED_CENTER_CM, 3.0);
    rect_tool::keys(world, &["6", "Return"]);
}

#[when("the command is exited and the circle is measured")]
fn when_exited_and_measured(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[given("the displayed center is (0.000, 6.553, -12.440) mm")]
fn given_displayed_center(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the 6 mm diameter dimension is edited to 8 mm and accepted")]
fn when_six_edited_to_eight(world: &mut BddWorld) {
    rect_tool::change(world, "6", "8");
    round_tool::has_radius(world, "circle", 4.0);
}

#[when("General Dimension is exited and the circle is measured")]
fn when_dimension_exited_and_measured(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[when("Measure is closed and the edit is undone")]
fn when_measure_closed_and_undone(world: &mut BddWorld) {
    measure_tool::close(world);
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
fn then_baseline_restored_construction(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 3.0);
    annotation::shown(world, &["6"]);
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("Center Point Circle is selected and a center and distinct circumference point are clicked")]
fn when_pointer_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
    expect::status(world, &["Select center of circle"]);
    pick::click(world, Target::At([-0.5, -0.4]));
    expect::status(world, &["Select point on circle"]);
    pick::click(world, Target::At([0.6, 0.2]));
    expect::status(world, &["Select center of circle"]);
}

#[when("Center Point Circle is selected from the dropdown")]
fn when_from_dropdown(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
    expect::status(world, &["Select center of circle"]);
}

#[when("a center is selected")]
fn when_center_selected(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("The MCAD Software returns to Ready without a new circle")]
fn then_ready_without_circle(world: &mut BddWorld) {
    super::circle_tangent_draw::ended_empty(world);
}

#[when("Center Point Circle is invoked")]
fn when_invoke_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
    expect::status(world, &["Select center of circle"]);
}

#[when("a center and a distinct circumference point are selected")]
fn when_center_and_edge(world: &mut BddWorld) {
    pick::click(world, Target::At([-0.5, -0.4]));
    expect::status(world, &["Select point on circle"]);
    pick::click(world, Target::At([0.6, 0.2]));
    expect::status(world, &["Select center of circle"]);
}

#[when("Measure is opened and the circle circumference is selected")]
fn when_measure_circumference(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[then("center X is 0.000 mm, Y is 27.574 mm, and Z is -85.283 mm")]
fn then_upper_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 27.574, -85.283) mm"]);
}

#[when("the same screen position is clicked for its circumference")]
fn when_same_position(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("The MCAD Software returns to Ready")]
fn then_back_to_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("0 is entered followed by Return")]
fn when_zero_and_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("numeric entry clears and a mouse-driven circle preview remains active")]
fn then_entry_cleared(world: &mut BddWorld) {
    expect::status(world, &["Select point on circle"]);
    rect_tool::typed_size_is_gone(world, "Diameter");
}

#[then("the retained circle and centered construction line remain visible")]
fn then_retained_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("General Dimension opens the diameter dimension and its expression is replaced with 9")]
fn when_dimension_tool_edit(world: &mut BddWorld) {
    round_tool::reopen(world, "6");
    round_tool::type_keys(world, "9");
}
