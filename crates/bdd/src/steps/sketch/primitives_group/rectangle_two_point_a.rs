// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Two Point Rectangle, part 1: real clicks, real keys, and real checks (#4430).

use super::{
    super::{dimensions_group::annotation, measure_tool},
    common, rect_measure, rect_shape, rect_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active in RIGHT view and Ready")]
#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active in RIGHT view")]
#[given(
    "`fixtures/cad/rectangle-two-point/rectangle-10x6.opd` is open with Sketch1 active in RIGHT view"
)]
#[given("`fixtures/cad/rectangle-two-point/ellipse.opd` is open with Sketch1 active in RIGHT view")]
#[given("`fixtures/cad/rectangle-two-point/rectangle-6x4-ellipse.opd` is open in RIGHT view")]
#[given(
    "`fixtures/cad/rectangle-two-point/rectangle-4x8.opd` is open with Sketch1 active in RIGHT view and Ready"
)]
fn fixture_is_open_with_sketch1_active_in(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[when("the user select Two Point Rectangle and click diagonally opposite corners")]
fn select_two_point_rectangle_and_click_diagonally(world: &mut BddWorld) {
    rect_tool::draw(world, rect_tool::TWO_POINT);
}

#[then("four connected sides form an axis-aligned closed rectangle")]
fn four_connected_sides_form_an_axis_aligned(world: &mut BddWorld) {
    rect_shape::is_axis_aligned(world);
}

#[then("the rectangle remains and the sketch is Ready")]
fn rectangle_remains_and_sketch_is_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    rect_shape::is_drawn(world);
}

#[when("the user choose Rectangle Two Point and click a clear point in the sketch canvas")]
#[when("the user start Two Point Rectangle and select a first corner")]
#[when("the user choose Two Point Rectangle and click a clear point in the sketch canvas")]
#[when("the user start Two Point Rectangle and click a clear first corner")]
fn choose_rectangle_two_point_and_click_a(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::TWO_POINT);
}

#[then("the prompt requests the opposite corner")]
#[then("Select opposite corner remains active")]
fn prompt_requests_opposite_corner(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::TWO_POINT);
}

#[then("the MCAD Software returns to Ready without a new rectangle")]
#[then("Ready returns with no new rectangle visible")]
fn returns_to_ready_without_a_new_rectangle(world: &mut BddWorld) {
    rect_shape::ready_and_nothing_new(world);
}

#[when("the user invoke Two Point Rectangle")]
fn invoke_two_point_rectangle(world: &mut BddWorld) {
    rect_tool::start(world, rect_tool::TWO_POINT);
}

#[when("the user click the same fixture position for both corners")]
fn click_same_fixture_position_for_both_corners(world: &mut BddWorld) {
    rect_tool::click_first(world);
    rect_tool::click_first(world);
}

#[then("both dynamic size fields display 0,000 mm")]
fn both_dynamic_size_fields_display_0_000(world: &mut BddWorld) {
    expect::field_value(world, "Width", "0.000 mm");
    expect::field_value(world, "Height", "0.000 mm");
}

#[then("no error dialog or rectangle appears")]
fn no_error_dialog_or_rectangle_appears(world: &mut BddWorld) {
    rect_shape::no_warning_and_nothing_new(world);
}

#[when("the user press 1 and then 0")]
fn press_1_and_then_0(world: &mut BddWorld) {
    rect_tool::keys(world, &["1", "0"]);
}

#[when("the user press Tab")]
fn press_tab(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
}

#[when("the user press 6 and then Enter")]
fn press_6_and_then_enter(world: &mut BddWorld) {
    rect_tool::keys(world, &["6", "Return"]);
}

#[then("a rectangle with size annotations 10 and 6 is committed")]
fn a_rectangle_with_size_annotations_10_and(world: &mut BddWorld) {
    rect_shape::is_drawn(world);
    annotation::shown(world, &["10", "6"]);
    rect_shape::new_sides_are(world, [10.0, 6.0]);
}

#[then("the command returns to Select first corner")]
fn command_returns_to_select_first_corner(world: &mut BddWorld) {
    rect_tool::asks_for_first(world);
}

#[when("the user press Escape and then Ctrl+Z")]
fn press_escape_and_then_ctrl_z(world: &mut BddWorld) {
    rect_tool::leave_and_undo(world);
}

#[then("the rectangle and its two size annotations disappear")]
fn rectangle_and_its_two_size_annotations_disappear(world: &mut BddWorld) {
    rect_shape::nothing_new(world);
    annotation::absent(world, "10");
    annotation::absent(world, "6");
}

#[then("the rectangle and both annotations return")]
fn rectangle_and_both_annotations_return(world: &mut BddWorld) {
    rect_shape::is_drawn(world);
    annotation::shown(world, &["10", "6"]);
}

#[when("the user open Measure and select its vertical edge away from endpoints")]
fn open_measure_and_select_its_vertical_edge(world: &mut BddWorld) {
    rect_measure::measure_vertical(world);
}

#[then("Selection 1 is a Curve with Length 10.000 mm")]
fn selection_1_is_a_curve_with_length(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 10.000 mm"]);
}

#[when("the user click empty canvas and select its horizontal edge away from endpoints")]
fn click_empty_canvas_and_select_its_horizontal(world: &mut BddWorld) {
    rect_measure::clear_with_canvas(world);
    rect_measure::measure_horizontal(world);
}

#[then("Selection 1 is a Curve with Length 6.000 mm")]
fn selection_1_is_a_curve_with_length_2(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 6.000 mm"]);
}

#[then("Measure closes and the rectangle remains")]
fn measure_closes_and_rectangle_remains(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    rect_shape::has_four_sides(world);
}

#[when("the user enter 0 and press Tab")]
fn enter_0_and_press_tab(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Tab"]);
}

#[then("the first size is locked at 0.000 mm and the second field is focused")]
fn first_size_is_locked_at_0_000(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Width", "0"), "Height");
}

#[when("the user enter 4 and press Return")]
fn enter_4_and_press_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Return"]);
}
