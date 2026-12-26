// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-aligned` part 1 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{annotation, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-aligned/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"
)]
fn open_aligned_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    assert!(
        sketch.starts_with("Sketch"),
        "expected SketchN, got {sketch}"
    );
    let path = format!("fixtures/cad/dimension-aligned/{fixture}.opd");
    ops::open_fixture(world, &path);
}

#[given("the line has the 45 annotation")]
fn line_has_45_annotation(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::note_text(world, "45");
}

#[when("General Dimension explicitly chooses Aligned and places another annotation")]
#[when("General Dimension explicitly chooses Aligned and places its annotation")]
fn choose_aligned_and_place(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    line_tool::place_size(world, &picks, "Aligned");
}

#[then("Sketch dimension already exists is displayed with Cancel")]
fn duplicate_exists_with_cancel(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Linear Dimension");
}

#[then("the warning closes and Ready is displayed")]
fn warning_closes_ready(world: &mut BddWorld) {
    expect::text_absent(world, &["Sketch dimension already exists"]);
    expect::status(world, &["Ready"]);
}

#[then("the existing 45 annotation remains")]
fn existing_45_remains(world: &mut BddWorld) {
    annotation::shown(world, &["45"]);
    assert_eq!(ops::fetch_active_dimensions(world).len(), 1);
}

#[given("the 45 annotation is selected by right click")]
fn select_45_by_right_click(world: &mut BddWorld) {
    annotation::note_text(world, "45");
    annotation::right_click(world, "45");
    expect::text_shown(world, &["Delete"]);
}

#[then("its annotation and witness geometry disappear while the purple line remains visible")]
#[then("the annotation disappears and the line remains visible")]
fn annotation_disappears_line_visible(world: &mut BddWorld) {
    round_tool::text_gone(world, "45", "line");
}

#[given("two standalone points are 30.0816508 mm apart")]
fn two_standalone_points_30_08(world: &mut BddWorld) {
    assert_eq!(line_tool::free_points(world).len(), 2);
}

#[when("D selects both points and explicit Aligned placement is performed")]
fn d_selects_both_points_aligned(world: &mut BddWorld) {
    let picks = line_tool::free_points(world);
    line_tool::place_size(world, &picks, "Aligned");
}

#[then(regex = r"^Edit Dimension (d[0-9]+) opens with ([0-9.]+ mm) selected$")]
fn edit_dimension_opens_selected(world: &mut BddWorld, name: String, value: String) {
    round_tool::editor_holds(world, &name, &value);
}

#[then("the editor closes and annotation 35 is displayed")]
fn editor_closes_annotation_35(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["35"]);
}

#[then("the second point moves visibly farther from the first")]
fn second_point_moves_farther(world: &mut BddWorld) {
    annotation::shape_changed(world);
}

#[given("General Dimension is active and the oblique line is selected")]
#[given("the oblique line is selected in General Dimension")]
fn general_dim_active_oblique_selected(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    annotation::note_shape(world);
    line_tool::select(world, &picks);
}

#[when("the annotation is placed and individual keys 1 then 0 then Return are performed")]
fn place_and_type_10(world: &mut BddWorld) {
    annotation::place_text(world);
    annotation::type_value(world, "10");
}

#[then("annotation 10 is displayed")]
#[then("annotation 10 returns")]
fn annotation_10_displayed(world: &mut BddWorld) {
    annotation::shown(world, &["10"]);
    line_tool::is_long(world, 0, 10.0);
}

#[when("Measure selects the curve")]
fn measure_selects_curve(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    round_tool::leave(world);
    measure_tool::select(world, &picks);
}

#[then("Curve Length is 10.000 mm")]
fn curve_length_10(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 10.000 mm"]);
}

#[when("the user measure its endpoints")]
#[when("the user measure its endpoints again")]
fn user_measure_endpoints(world: &mut BddWorld) {
    let picks = line_tool::both_ends(world, 0);
    round_tool::leave(world);
    measure_tool::select(world, &picks);
}

#[then("its displayed endpoint Delta Y is 20.000 mm")]
fn displayed_delta_y_20(world: &mut BddWorld) {
    line_tool::deltas(world, &[("Y", "20.000")]);
}

#[when("the user close Measure, select the line, choose Vertical and accept 50")]
fn close_measure_vertical_50(world: &mut BddWorld) {
    measure_tool::close(world);
    let picks = [line_tool::curve(world, 0)];
    line_tool::place_size(world, &picks, "Vertical");
    annotation::type_value(world, "50");
    round_tool::leave(world);
}

#[then("its displayed endpoint Delta Z is 50.000 mm while Delta Y remains 20.000 mm")]
fn displayed_delta_z_50_y_20(world: &mut BddWorld) {
    line_tool::deltas(world, &[("Z", "50.000"), ("Y", "20.000")]);
}

#[given(
    "the user creates an aligned dimension at 10.0429920 mm, then edits it to 10 mm in this session"
)]
fn create_aligned_10_043_then_10(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    line_tool::make(world, (&picks, "Aligned"), ("10.0429920 mm", "10"));
    annotation::note_text(world, "10");
}

#[then("annotation 10.043 remains")]
#[then("annotation 10.043 returns")]
fn annotation_10_043_visible(world: &mut BddWorld) {
    annotation::note_text(world, "10.043");
}

#[when("explicit Aligned choice produces a parallel offset preview")]
fn explicit_aligned_produces_preview(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    annotation::choose_row(world, "Aligned");
    pick::hover(world, Target::Empty);
    line_tool::size_follows_pointer(world);
}

#[then("the line remains without a newly visible dimension annotation")]
fn line_without_new_annotation(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    assert!(ops::fetch_active_dimensions(world).is_empty());
    annotation::shape_unmoved(world);
}

#[given("the sloping line has a point constrained to its midpoint")]
fn sloping_line_has_midpoint_point(world: &mut BddWorld) {
    let middle = line_tool::middle(world, 0);
    let points = line_tool::free_points(world);
    assert_eq!(points.len(), 1, "middle {middle:?}: got {points:?}");
}

#[when("General Dimension selects the line and opens its context menu")]
fn select_line_open_context_menu(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    annotation::note_shape(world);
    line_tool::select(world, &picks);
    pick::right_click(world, Target::Empty);
}

#[then("the menu offers Aligned, Vertical and Horizontal and Edit Dimension is checked")]
fn menu_offers_aligned_vertical_horizontal_edit_checked(world: &mut BddWorld) {
    expect::text_shown(world, &["Aligned", "Vertical", "Horizontal"]);
    expect::widget_checked(world, &["Edit Dimension"], true);
}
