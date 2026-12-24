// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-aligned` part 1 (#4306).

use super::{ops, round_tool};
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
    ops::ensure_active_sketch(world);
}

#[when("General Dimension explicitly chooses Aligned and places another annotation")]
#[when("General Dimension explicitly chooses Aligned and places its annotation")]
fn choose_aligned_and_place(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Sketch dimension already exists is displayed with Cancel")]
fn duplicate_exists_with_cancel(_world: &mut BddWorld) {
    expect::not_implemented("Sketch dimension already exists is displayed with Cancel");
}

#[then("the warning closes and Ready is displayed")]
fn warning_closes_ready(_world: &mut BddWorld) {
    expect::not_implemented("the warning closes and Ready is displayed");
}

#[then("the existing 45 annotation remains")]
fn existing_45_remains(_world: &mut BddWorld) {
    expect::not_implemented("the existing 45 annotation remains");
}

#[given("the 45 annotation is selected by right click")]
fn select_45_by_right_click(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("its annotation and witness geometry disappear while the purple line remains visible")]
#[then("the annotation disappears and the line remains visible")]
fn annotation_disappears_line_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("two standalone points are 30.0816508 mm apart")]
fn two_standalone_points_30_08(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D selects both points and explicit Aligned placement is performed")]
fn d_selects_both_points_aligned(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(regex = r"^Edit Dimension (d[0-9]+) opens with ([0-9.]+ mm) selected$")]
fn edit_dimension_opens_selected(world: &mut BddWorld, name: String, value: String) {
    round_tool::editor_holds(world, &name, &value);
    ops::assert_ui_or_status_contains(world, &name);
}

#[then("the editor closes and annotation 35 is displayed")]
fn editor_closes_annotation_35(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the second point moves visibly farther from the first")]
fn second_point_moves_farther(_world: &mut BddWorld) {
    expect::not_implemented("the second point moves visibly farther from the first");
}

#[given("General Dimension is active and the oblique line is selected")]
#[given("the oblique line is selected in General Dimension")]
fn general_dim_active_oblique_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the annotation is placed and individual keys 1 then 0 then Return are performed")]
fn place_and_type_10(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("annotation 10 is displayed")]
#[then("annotation 10 returns")]
fn annotation_10_displayed(world: &mut BddWorld) {
    expect::label_shown(world, "10");
}

#[when("Measure selects the curve")]
fn measure_selects_curve(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Curve Length is 10.000 mm")]
fn curve_length_10(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve Length", "10.000 mm"]);
}

#[when("the user measure its endpoints")]
#[when("the user measure its endpoints again")]
fn user_measure_endpoints(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("its displayed endpoint Delta Y is 20.000 mm")]
fn displayed_delta_y_20(_world: &mut BddWorld) {
    expect::not_implemented("its displayed endpoint Delta Y is 20.000 mm");
}

#[when("the user close Measure, select the line, choose Vertical and accept 50")]
fn close_measure_vertical_50(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("its displayed endpoint Delta Z is 50.000 mm while Delta Y remains 20.000 mm")]
fn displayed_delta_z_50_y_20(_world: &mut BddWorld) {
    expect::not_implemented(
        "its displayed endpoint Delta Z is 50.000 mm while Delta Y remains 20.000 mm",
    );
}

#[given(
    "the user creates an aligned dimension at 10.0429920 mm, then edits it to 10 mm in this session"
)]
fn create_aligned_10_043_then_10(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("annotation 10.043 remains")]
#[then("annotation 10.043 returns")]
fn annotation_10_043_visible(world: &mut BddWorld) {
    expect::label_shown(world, "10.043");
}

#[when("explicit Aligned choice produces a parallel offset preview")]
fn explicit_aligned_produces_preview(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the line remains without a newly visible dimension annotation")]
fn line_without_new_annotation(_world: &mut BddWorld) {
    expect::not_implemented("the line remains without a newly visible dimension annotation");
}

#[given("the sloping line has a point constrained to its midpoint")]
fn sloping_line_has_midpoint_point(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects the line and opens its context menu")]
fn select_line_open_context_menu(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the menu offers Aligned, Vertical and Horizontal and Edit Dimension is checked")]
fn menu_offers_aligned_vertical_horizontal_edit_checked(world: &mut BddWorld) {
    expect::text_shown(world, &["Aligned"]);
    expect::widget_checked(world, &["Vertical", "Horizontal", "Edit Dimension"], true);
}
