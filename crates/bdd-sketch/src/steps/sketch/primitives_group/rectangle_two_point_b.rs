// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Two Point Rectangle, part 2: real clicks, real keys, and real checks (#4430).

use super::{
    super::{
        dimensions_group::{annotation, line_tool},
        measure_tool, pick,
    },
    common, rect_measure, rect_shape, rect_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the command returns to Select first corner without a warning dialog")]
fn command_returns_to_select_first_corner_without(world: &mut BddWorld) {
    rect_tool::asks_for_first(world);
    rect_tool::no_warning(world);
}

#[when("the user starts Two Point Rectangle at (-4,-6) mm relative to the sketch origin")]
fn starts_two_point_rectangle_at_4_6(world: &mut BddWorld) {
    rect_tool::start_at_view_place(world, [-4.0, -6.0]);
}

#[when("the user enter 6, press Tab, enter 4 and press Return")]
fn enter_6_press_tab_enter_4_and(world: &mut BddWorld) {
    rect_tool::keys(world, &["6", "Tab", "4", "Return"]);
}

#[then("the rectangle shows height 6 and width 4")]
fn rectangle_shows_height_6_and_width_4(world: &mut BddWorld) {
    annotation::shown(world, &["6", "4"]);
    rect_shape::new_sides_are(world, [6.0, 4.0]);
}

#[then("the rectangle extends upward and rightward in the recorded view")]
fn rectangle_extends_upward_and_rightward_in_recorded(world: &mut BddWorld) {
    rect_shape::extends_from(world, [-4.0, -6.0], [4.0, 6.0]);
}

#[then("it overlaps part of the existing ellipse")]
fn it_overlaps_part_of_existing_ellipse(world: &mut BddWorld) {
    rect_shape::overlaps_ellipse(world);
}

#[then("the rectangle remains and Ready returns")]
fn rectangle_remains_and_ready_returns(world: &mut BddWorld) {
    rect_shape::is_drawn(world);
    expect::status(world, &["Ready"]);
}

#[when("the user starts General Dimension and selects the rectangle's vertical side")]
fn starts_general_dimension_and_selects_rectangle_s(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    rect_shape::note_shape(world);
    let side = rect_measure::side_along(world, 1);
    line_tool::select(world, &[side]);
    annotation::place_text(world);
    annotation::note_text(world, "6");
}

#[then("the height dimension editor opens with 6 mm selected")]
fn height_dimension_editor_opens_with_6_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "6 mm");
}

#[when("the user enter 8 and press Escape")]
fn enter_8_and_press_escape(world: &mut BddWorld) {
    rect_tool::type_and_escape(world, "8");
}

#[when("the user reopen the height annotation")]
fn reopen_height_annotation(world: &mut BddWorld) {
    rect_tool::reopen(world);
}

#[then("the height editor still contains 6 mm")]
fn height_editor_still_contains_6_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "6 mm");
}

#[when("the user accepts height 8 mm and exits General Dimension")]
fn accepts_height_8_mm_and_exits_general(world: &mut BddWorld) {
    rect_tool::accept(world, "8");
}

#[then("the height annotation shows 8 and the width annotation remains 4")]
fn height_annotation_shows_8_and_width_annotation(world: &mut BddWorld) {
    annotation::shown(world, &["8", "4"]);
    rect_shape::sides_along_axes(world, [4.0, 8.0]);
}

#[when("the user opens Measure and selects the left edge")]
fn opens_measure_and_selects_left_edge(world: &mut BddWorld) {
    rect_measure::measure_axis(world, 1);
}

#[then("Measure reports the selected left edge length as 8.000 mm")]
fn measure_reports_selected_left_edge_length_as(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 8.000 mm"]);
}

#[when("the user closes Measure and undoes the height edit")]
fn closes_measure_and_undoes_height_edit(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the visible height annotation returns to 6")]
fn visible_height_annotation_returns_to_6(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
    rect_shape::sides_along_axes(world, [4.0, 6.0]);
}

#[when("the user redoes the height edit")]
fn redoes_height_edit(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the visible height annotation returns to 8")]
fn visible_height_annotation_returns_to_8(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
    rect_shape::sides_along_axes(world, [4.0, 8.0]);
}

#[then("width annotation 4 remains")]
fn width_annotation_4_remains(world: &mut BddWorld) {
    annotation::shown(world, &["4"]);
}

#[when("the user enter 4, press Tab, enter 0 and press Return")]
fn enter_4_press_tab_enter_0_and(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Tab", "0", "Return"]);
}

#[then("Select first corner returns without a warning or a visible new rectangle")]
fn select_first_corner_returns_without_a_warning(world: &mut BddWorld) {
    rect_tool::asks_for_first(world);
    rect_shape::no_warning_and_nothing_new(world);
}

#[then("Ready returns and the prior rectangle remains")]
fn ready_returns_and_prior_rectangle_remains(world: &mut BddWorld) {
    rect_shape::ready_and_nothing_new(world);
    rect_shape::has_four_sides(world);
}

#[given("an editable planar sketch")]
fn an_editable_planar_sketch(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the recorded fixture sketch is Ready")]
fn recorded_fixture_sketch_is_ready(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/ellipse/empty-yz.opd");
    expect::status(world, &["Ready"]);
}
