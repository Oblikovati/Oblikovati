// SPDX-License-Identifier: GPL-2.0-only
//! Canonical fixture and passive-voice step bindings for `features/sketch/circle-center-point`.
use super::*;
#[path = "selection.rs"]
mod selection;

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/construction-line.opd` open for editing with a centered construction line"
)]
fn given_construction_line_fixture(world: &mut ApplicationWorld) {
    sketch_with_line(world);
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/dimensioned-6.opd` open for editing"
)]
fn given_dimensioned_6_fixture(world: &mut ApplicationWorld) {
    retained_six_millimetre_circle(world);
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing"
)]
#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/ellipse/empty-yz.opd` open for editing and is Ready"
)]
fn given_empty_yz_fixture(world: &mut ApplicationWorld) {
    world.start_sketch_on("YZ Plane");
    world.expect_ready();
}

#[given(
    "The MCAD Software has the metric sketch in `fixtures/cad/center-point-circle/measured-8375.opd` open for editing"
)]
fn given_measured_8375_fixture(world: &mut ApplicationWorld) {
    restored_upper_circle(world);
}

#[when("Center Point Circle is invoked using Ctrl+Shift+C")]
fn when_invoked_shortcut(world: &mut ApplicationWorld) {
    invoke_by_shortcut(world);
}

#[when("the recorded free center at (0.000, 6.553, -12.440) mm is selected")]
fn when_recorded_center_selected(world: &mut ApplicationWorld) {
    select_recorded_center(world);
}

#[when("6 is entered in the active size field")]
fn when_six_entered(world: &mut ApplicationWorld) {
    enter_six(world);
}

#[when("the command is exited and the circle is measured")]
fn when_exited_and_measured(world: &mut ApplicationWorld) {
    exit_and_measure(world);
}

#[given("the displayed center is (0.000, 6.553, -12.440) mm")]
fn given_displayed_center(world: &mut ApplicationWorld) {
    displayed_center(world);
}

#[when("the 6 mm diameter dimension is edited to 8 mm and accepted")]
fn when_six_edited_to_eight(world: &mut ApplicationWorld) {
    accept_eight(world);
}

#[when("General Dimension is exited and the circle is measured")]
fn when_dimension_exited_and_measured(world: &mut ApplicationWorld) {
    exit_dimension_and_measure(world);
}

#[when("Measure is closed and the edit is undone")]
fn when_measure_closed_and_undone(world: &mut ApplicationWorld) {
    close_and_undo(world);
}

#[when("the edit is redone")]
fn when_edit_redone(world: &mut ApplicationWorld) {
    redo_edit(world);
}

#[when("the edit is undone once more")]
fn when_edit_undone_once_more(world: &mut ApplicationWorld) {
    undo_once_more(world);
}

#[then("the 6 mm baseline is restored with the centered construction line retained")]
fn then_baseline_restored_construction(world: &mut ApplicationWorld) {
    baseline_restored(world);
}

#[when("Center Point Circle is selected and a center and distinct circumference point are clicked")]
fn when_pointer_circle(world: &mut ApplicationWorld) {
    pointer_circle(world);
}

#[when("Center Point Circle is selected from the dropdown")]
fn when_from_dropdown(world: &mut ApplicationWorld) {
    from_dropdown(world);
}

#[when("a center is selected")]
fn when_center_selected(world: &mut ApplicationWorld) {
    select_center(world);
}

#[then("The MCAD Software returns to Ready without a new circle")]
fn then_ready_without_circle(world: &mut ApplicationWorld) {
    ready_without_circle(world);
}

#[when("Center Point Circle is invoked")]
fn when_invoke_circle(world: &mut ApplicationWorld) {
    invoke_circle(world);
}

#[when("a center and a distinct circumference point are selected")]
fn when_center_and_edge(world: &mut ApplicationWorld) {
    center_and_edge(world);
}

#[when("Measure is opened and the circle circumference is selected")]
fn when_measure_circumference(world: &mut ApplicationWorld) {
    measure_circumference(world);
}

#[then("center X is 0.000 mm, Y is 27.574 mm, and Z is -85.283 mm")]
fn then_upper_center(world: &mut ApplicationWorld) {
    upper_center(world);
}

#[when("the same screen position is clicked for its circumference")]
fn when_same_position(world: &mut ApplicationWorld) {
    same_position(world);
}

#[then("The MCAD Software returns to Ready")]
fn then_back_to_ready(world: &mut ApplicationWorld) {
    back_to_ready(world);
}

#[when("0 is entered followed by Return")]
fn when_zero_and_return(world: &mut ApplicationWorld) {
    zero_and_return(world);
}

#[then("numeric entry clears and a mouse-driven circle preview remains active")]
fn then_entry_cleared(world: &mut ApplicationWorld) {
    entry_cleared(world);
}

#[then("the retained circle and centered construction line remain visible")]
fn then_retained_remain(world: &mut ApplicationWorld) {
    retained_remain(world);
}

#[when("General Dimension opens the diameter dimension and its expression is replaced with 9")]
fn when_dimension_tool_edit(world: &mut ApplicationWorld) {
    dimension_tool_edit(world);
}
