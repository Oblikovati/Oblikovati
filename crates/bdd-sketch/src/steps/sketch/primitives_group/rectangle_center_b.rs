// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Two Point Center Rectangle, part 2: real clicks, real keys, and real checks (#4430).

use super::{
    super::{dimensions_group::annotation, measure_tool},
    rect_measure, rect_shape, rect_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("The MCAD Software presses 8, Tab, 4, and Enter separately")]
fn presses_8_tab_4_and_enter_separately(world: &mut BddWorld) {
    rect_tool::keys(world, &["8", "Tab", "4", "Return"]);
}

#[then("a rectangle with size annotations 8 and 4 is committed")]
fn a_rectangle_with_size_annotations_8_and(world: &mut BddWorld) {
    rect_shape::has_diagonals(world);
    annotation::shown(world, &["8", "4"]);
    rect_shape::new_sides_are(world, [8.0, 4.0]);
}

#[when(
    "The MCAD Software creates a centered rectangle by entering 8 and 4, then opens Measure and selects its adjacent vertical and horizontal sides as Curves"
)]
fn creates_a_centered_rectangle_by_entering_8(world: &mut BddWorld) {
    rect_tool::draw_typed(world, rect_tool::CENTER, &["8", "4"]);
    rect_measure::measure_sides(world, [0, 1]);
}

#[then("their lengths are 8.000 mm and 4.000 mm")]
fn their_lengths_are_8_000_mm_and(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["8.000", "4.000"]);
}

#[then("the included angle is 90.00 degrees and minimum distance is 0.000 mm")]
fn included_angle_is_90_00_degrees_and(world: &mut BddWorld) {
    rect_measure::right_and_touching(world);
}

#[then("Measure closes without changing the rectangle")]
fn measure_closes_without_changing_rectangle(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    rect_shape::sides_are(world, [8.0, 4.0]);
}

#[when("The MCAD Software enters 0 and presses Tab")]
fn enters_0_and_presses_tab(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Tab"]);
}

#[then("the first size is locked at 0.000 mm and the second field is selected")]
fn first_size_is_locked_at_0_000(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Width", "0"), "Height");
}

#[when("The MCAD Software enters 4 and press Return")]
fn enters_4_and_press_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Return"]);
}

#[then("the command requests Select center without a warning or visible new rectangle")]
fn command_requests_select_center_without_a_warning(world: &mut BddWorld) {
    rect_tool::asks_for_first(world);
    rect_shape::no_warning_and_nothing_new(world);
}

#[when("The MCAD Software starts a fresh Two Point Center Rectangle and selects a chosen center")]
fn starts_a_fresh_two_point_center_rectangle(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::CENTER);
    rect_tool::point_at_second(world);
}

#[when("The MCAD Software enters 4 and presses Tab")]
fn enters_4_and_presses_tab(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Tab"]);
}

#[then("the second field displays a nonzero preview based on the current pointer position")]
fn second_field_displays_a_nonzero_preview_based(world: &mut BddWorld) {
    rect_tool::live_size_follows_pointer(world, "Height");
}

#[when("The MCAD Software replaces that field with 0 and presses Return")]
fn replaces_that_field_with_0_and_presses(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("Ready returns with the previous geometry retained")]
fn ready_returns_with_previous_geometry_retained(world: &mut BddWorld) {
    rect_shape::ready_and_nothing_new(world);
}

#[when("The MCAD Software enters 6, presses Tab, enters 4 and presses Return")]
fn enters_6_presses_tab_enters_4_and(world: &mut BddWorld) {
    rect_tool::keys(world, &["6", "Tab", "4", "Return"]);
}

#[then("the rectangle shows vertical 6 and horizontal 4 with construction diagonals")]
fn rectangle_shows_vertical_6_and_horizontal_4(world: &mut BddWorld) {
    rect_shape::has_diagonals(world);
    annotation::shown(world, &["6", "4"]);
    rect_shape::new_sides_are(world, [6.0, 4.0]);
}

#[then("Ready returns")]
fn ready_returns(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("The MCAD Software opens Measure and selects the center")]
#[when("The MCAD Software opens Measure and selects the center point")]
fn opens_measure_and_selects_center(world: &mut BddWorld) {
    rect_measure::measure_center(world);
}

#[then("its Point coordinates are (0,-17.513,4.675) mm")]
fn its_point_coordinates_are_0_17_513(world: &mut BddWorld) {
    measure_tool::reports(world, &["Point (0.000, -17.513, 4.675) mm"]);
}

#[when("The MCAD Software clicks empty canvas to clear the selection")]
fn clicks_empty_canvas_to_clear_selection(world: &mut BddWorld) {
    rect_measure::clear_with_canvas(world);
}

#[when("The MCAD Software selects the upper-left corner")]
fn selects_upper_left_corner(world: &mut BddWorld) {
    rect_measure::click_view_corner(world, [-1.0, 1.0]);
}
