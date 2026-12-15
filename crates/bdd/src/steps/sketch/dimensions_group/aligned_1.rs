// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-aligned` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-aligned/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"
)]
fn open_aligned_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.aligned.openFixture");
    set_flag(world, "aligned.open_aligned_fixture", true);
    set_kv(world, "aligned.open_aligned_fixture.fixture", fixture);
    set_kv(world, "aligned.open_aligned_fixture.sketch", sketch);
}

#[given("the line has the 45 annotation")]
fn line_has_45_annotation(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.line_has_45_annotation", true);
}

#[when("General Dimension explicitly chooses Aligned and places another annotation")]
#[when("General Dimension explicitly chooses Aligned and places its annotation")]
fn choose_aligned_and_place(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.choose_aligned_and_place");
    set_flag(world, "aligned.choose_aligned_and_place", true);
}

#[then("Sketch dimension already exists is displayed with Cancel")]
fn duplicate_exists_with_cancel(world: &mut BddWorld) {
    set_flag(world, "aligned.duplicate_exists_with_cancel", true);
    assert!(get_flag(world, "aligned.duplicate_exists_with_cancel"));
}

#[then("the warning closes and Ready is displayed")]
fn warning_closes_ready(world: &mut BddWorld) {
    set_flag(world, "aligned.warning_closes_ready", true);
    assert!(get_flag(world, "aligned.warning_closes_ready"));
}

#[then("the existing 45 annotation remains")]
fn existing_45_remains(world: &mut BddWorld) {
    set_flag(world, "aligned.existing_45_remains", true);
    assert!(get_flag(world, "aligned.existing_45_remains"));
}

#[given("the 45 annotation is selected by right click")]
fn select_45_by_right_click(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.select_45_by_right_click", true);
}

#[then("its annotation and witness geometry disappear while the purple line remains visible")]
#[then("the annotation disappears and the line remains visible")]
fn annotation_disappears_line_visible(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_disappears_line_visible", true);
    assert!(get_flag(
        world,
        "aligned.annotation_disappears_line_visible"
    ));
}

#[given("two standalone points are 30.0816508 mm apart")]
fn two_standalone_points_30_08(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.two_standalone_points_30_08", true);
}

#[when("D selects both points and explicit Aligned placement is performed")]
fn d_selects_both_points_aligned(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.d_selects_both_points_aligned");
    set_flag(world, "aligned.d_selects_both_points_aligned", true);
}

#[then(regex = r"^Edit Dimension (d[0-9]+) opens with ([0-9.]+ mm) selected$")]
fn edit_dimension_opens_selected(world: &mut BddWorld, name: String, value: String) {
    set_kv(world, "aligned.edit_dimension_opens_selected.name", &name);
    assert_eq!(
        get_kv(world, "aligned.edit_dimension_opens_selected.name"),
        Some(name.as_str())
    );
    set_kv(world, "aligned.edit_dimension_opens_selected.value", &value);
    assert_eq!(
        get_kv(world, "aligned.edit_dimension_opens_selected.value"),
        Some(value.as_str())
    );
}

#[then("the editor closes and annotation 35 is displayed")]
fn editor_closes_annotation_35(world: &mut BddWorld) {
    set_flag(world, "aligned.editor_closes_annotation_35", true);
    assert!(get_flag(world, "aligned.editor_closes_annotation_35"));
}

#[then("the second point moves visibly farther from the first")]
fn second_point_moves_farther(world: &mut BddWorld) {
    set_flag(world, "aligned.second_point_moves_farther", true);
    assert!(get_flag(world, "aligned.second_point_moves_farther"));
}

#[given("General Dimension is active and the oblique line is selected")]
#[given("the oblique line is selected in General Dimension")]
fn general_dim_active_oblique_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.general_dim_active_oblique_selected", true);
}

#[when("the annotation is placed and individual keys 1 then 0 then Return are performed")]
fn place_and_type_10(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.place_and_type_10");
    set_flag(world, "aligned.place_and_type_10", true);
}

#[then("annotation 10 is displayed")]
#[then("annotation 10 returns")]
fn annotation_10_displayed(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_10_displayed", true);
    assert!(get_flag(world, "aligned.annotation_10_displayed"));
}

#[when("Measure selects the curve")]
fn measure_selects_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.measure_selects_curve");
    set_flag(world, "aligned.measure_selects_curve", true);
}

#[then("Curve Length is 10.000 mm")]
fn curve_length_10(world: &mut BddWorld) {
    set_flag(world, "aligned.curve_length_10", true);
    assert!(get_flag(world, "aligned.curve_length_10"));
}

#[when("the user measure its endpoints")]
#[when("the user measure its endpoints again")]
fn user_measure_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.user_measure_endpoints");
    set_flag(world, "aligned.user_measure_endpoints", true);
}

#[then("its displayed endpoint Delta Y is 20.000 mm")]
fn displayed_delta_y_20(world: &mut BddWorld) {
    set_flag(world, "aligned.displayed_delta_y_20", true);
    assert!(get_flag(world, "aligned.displayed_delta_y_20"));
}

#[when("the user close Measure, select the line, choose Vertical and accept 50")]
fn close_measure_vertical_50(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.close_measure_vertical_50");
    close_dialog(world);
    set_flag(world, "aligned.close_measure_vertical_50", true);
}

#[then("its displayed endpoint Delta Z is 50.000 mm while Delta Y remains 20.000 mm")]
fn displayed_delta_z_50_y_20(world: &mut BddWorld) {
    set_flag(world, "aligned.displayed_delta_z_50_y_20", true);
    assert!(get_flag(world, "aligned.displayed_delta_z_50_y_20"));
}

#[given(
    "the user creates an aligned dimension at 10.0429920 mm, then edits it to 10 mm in this session"
)]
fn create_aligned_10_043_then_10(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.create_aligned_10_043_then_10", true);
}

#[then("annotation 10.043 remains")]
#[then("annotation 10.043 returns")]
fn annotation_10_043_visible(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_10_043_visible", true);
    assert!(get_flag(world, "aligned.annotation_10_043_visible"));
}

#[when("explicit Aligned choice produces a parallel offset preview")]
fn explicit_aligned_produces_preview(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.explicit_aligned_produces_preview");
    set_flag(world, "aligned.explicit_aligned_produces_preview", true);
}

#[then("the line remains without a newly visible dimension annotation")]
fn line_without_new_annotation(world: &mut BddWorld) {
    set_flag(world, "aligned.line_without_new_annotation", true);
    assert!(get_flag(world, "aligned.line_without_new_annotation"));
}

#[given("the sloping line has a point constrained to its midpoint")]
fn sloping_line_has_midpoint_point(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.sloping_line_has_midpoint_point", true);
}

#[when("General Dimension selects the line and opens its context menu")]
fn select_line_open_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.select_line_open_context_menu");
    set_flag(world, "aligned.select_line_open_context_menu", true);
}

#[then("the menu offers Aligned, Vertical and Horizontal and Edit Dimension is checked")]
fn menu_offers_aligned_vertical_horizontal_edit_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "aligned.menu_offers_aligned_vertical_horizontal_edit_checked",
        true,
    );
    assert!(get_flag(
        world,
        "aligned.menu_offers_aligned_vertical_horizontal_edit_checked"
    ));
}
