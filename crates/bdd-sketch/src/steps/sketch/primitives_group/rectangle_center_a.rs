// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Two Point Center Rectangle, part 1: real clicks, real keys, and real checks (#4430).

use super::{super::dimensions_group::annotation, common, rect_shape, rect_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open in an editable planar sketch")]
#[given("`fixtures/cad/ellipse/empty-yz.opd` is open in an editable sketch")]
#[given("`fixtures/cad/ellipse/empty-yz.opd` is open in an editable sketch and Ready")]
#[given("`fixtures/cad/rectangle-center/centered-6x4.opd` is open in an editable sketch")]
#[given("`fixtures/cad/rectangle-center/centered-6x4.opd` is open and Measure is closed")]
fn fixture_is_open_in_an_editable_planar(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
    rect_tool::take_right_view(world);
}

#[given(
    "`fixtures/cad/rectangle-center/centered-6x4.opd` is open and its driving height dimension is 6 mm"
)]
fn fixture_is_open_and_its_driving_height(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
    rect_tool::take_right_view(world);
    annotation::shown(world, &["6"]);
}

#[when(
    "The MCAD Software selects Two Point Center Rectangle, chooses a center, then selects a corner outside the input HUD"
)]
fn selects_two_point_center_rectangle_chooses_a(world: &mut BddWorld) {
    rect_tool::draw(world, rect_tool::CENTER);
}

#[then(
    "the rectangle is centered on the first point and includes the observed diagonal construction geometry"
)]
fn rectangle_is_centered_on_first_point_and(world: &mut BddWorld) {
    rect_shape::is_centered_on_first(world);
}

#[then("Ready returns with the rectangle and construction diagonals retained")]
#[then("Ready returns and the committed rectangle remains")]
fn ready_returns_with_rectangle_and_construction_diagonals(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    rect_shape::has_diagonals(world);
}

#[given("the user starts Two Point Center Rectangle and selects a center")]
#[when("The MCAD Software selects Two Point Center Rectangle and clicks its center")]
#[when("The MCAD Software chooses Two Point Center Rectangle and selects a chosen center")]
#[when("The MCAD Software starts Two Point Center Rectangle and selects a chosen center")]
fn starts_two_point_center_rectangle_and_selects(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::CENTER);
}

#[given("the command requests a corner")]
fn command_requests_a_corner(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::CENTER);
}

#[when("The MCAD Software clicks a dynamic input field")]
fn clicks_a_dynamic_input_field(world: &mut BddWorld) {
    common::click_ui(world, "Width");
}

#[then("no rectangle is committed and corner selection remains active")]
fn no_rectangle_is_committed_and_corner_selection(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::CENTER);
    rect_shape::nothing_new(world);
}

#[when("The MCAD Software clicks a distinct corner outside the input fields")]
#[when("The MCAD Software clicks a distinct corner outside the dynamic input HUD")]
fn clicks_a_distinct_corner_outside_input_fields(world: &mut BddWorld) {
    rect_tool::click_second(world);
}

#[then("a rectangle with construction diagonals is committed")]
#[then("the rectangle and diagonal construction geometry are committed")]
#[then("the sides and construction diagonals return")]
fn a_rectangle_with_construction_diagonals_is_committed(world: &mut BddWorld) {
    rect_shape::has_diagonals(world);
}

#[then("the command requests another center")]
#[then("the prompt returns to Select center")]
#[then("the command returns to Select center")]
fn command_requests_another_center(world: &mut BddWorld) {
    expect::status(world, &["Select center"]);
}

#[then("the prompt changes to Select corner and two size fields appear")]
fn prompt_changes_to_select_corner_and_two(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::CENTER);
    expect::text_shown(world, &["Width", "Height"]);
}

#[then("Ready returns without a new rectangle or construction diagonals")]
#[then("Ready returns with no visible new sides or diagonals")]
fn ready_returns_without_a_new_rectangle_or(world: &mut BddWorld) {
    rect_shape::ready_and_nothing_new(world);
}

#[when("The MCAD Software clicks the identical location as the corner")]
fn clicks_identical_location_as_corner(world: &mut BddWorld) {
    rect_tool::click_first(world);
}

#[then("Select corner remains and both size fields show zero")]
fn select_corner_remains_and_both_size_fields(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::CENTER);
    expect::field_value(world, "Width", "0.000 mm");
    expect::field_value(world, "Height", "0.000 mm");
}

#[then("no error dialog appears")]
fn no_error_dialog_appears(world: &mut BddWorld) {
    rect_tool::no_warning(world);
}

#[when(
    "The MCAD Software creates a centered rectangle with the mouse, presses Escape and then Ctrl+Z"
)]
fn creates_a_centered_rectangle_with_mouse_presses(world: &mut BddWorld) {
    rect_tool::draw(world, rect_tool::CENTER);
    rect_shape::has_diagonals(world);
    rect_tool::leave_and_undo(world);
}

#[then("its sides and construction diagonals disappear")]
fn its_sides_and_construction_diagonals_disappear(world: &mut BddWorld) {
    rect_shape::nothing_new(world);
}

#[when("The MCAD Software presses Ctrl+Y")]
fn presses_ctrl_y(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("The MCAD Software presses Ctrl+Z")]
fn presses_ctrl_z(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when(
    "The MCAD Software creates a mouse-centered rectangle, then continues the command at a distinct center"
)]
fn creates_a_mouse_centered_rectangle_then_continues(world: &mut BddWorld) {
    rect_tool::draw(world, rect_tool::CENTER);
    rect_tool::continue_at_free_place(world);
}
