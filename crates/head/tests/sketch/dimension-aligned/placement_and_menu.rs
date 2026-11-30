// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01-02, 04-06, 13-16: duplicate, delete, standalone points, measure, history, context menu.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    expect_aligned_preview, expect_editor_selected, hover, left_click, line_length,
    line_normal_offset, line_offset_pixel, line_pixel, right_click,
    select_line_and_choose_orientation, standalone_points, type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the line has the 45 annotation")]
fn line_has_45_annotation(world: &mut ApplicationWorld) {
    world.expect_annotation("45");
}

#[when("General Dimension explicitly chooses Aligned and places another annotation")]
#[when("General Dimension explicitly chooses Aligned and places its annotation")]
fn choose_aligned_and_place(world: &mut ApplicationWorld) {
    select_line_and_choose_orientation(world, 0, "Aligned");
    let offset = line_normal_offset(world, 0, 1.0);
    let place = line_offset_pixel(world, 0, 0.5, offset);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Sketch dimension already exists is displayed with Cancel")]
fn duplicate_exists_with_cancel(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Linear Dimension").is_some(),
        "expected Create Linear Dimension modal"
    );
    world.expect_text("Sketch dimension already exists");
    world.expect_text("Cancel");
}

#[then("the warning closes and Ready is displayed")]
fn warning_closes_ready(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Linear Dimension").is_none());
    world.expect_ready();
}

#[then("the existing 45 annotation remains")]
fn existing_45_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("45");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[given("the 45 annotation is selected by right click")]
fn select_45_by_right_click(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let pos = annotations
        .labels
        .iter()
        .find(|label| label.text == "45")
        .expect("expected 45 annotation")
        .position;
    let center = world.sketch_pixel_of(pos);
    right_click(world, center);
    world.pump(Vec::new());
    world.expect_text("Delete");
}

#[then("its annotation and witness geometry disappear while the purple line remains visible")]
#[then("the annotation disappears and the line remains visible")]
fn annotation_disappears_line_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.edited_geometry().lines().len(), 1);
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        annotations.labels.is_empty(),
        "expected no dimension annotations, got {:?}",
        annotations.labels
    );
}

#[given("two standalone points are 30.0816508 mm apart")]
fn two_standalone_points_30_08(world: &mut ApplicationWorld) {
    let pts = standalone_points(world);
    assert_eq!(pts.len(), 2, "expected 2 standalone points, got {pts:?}");
    let dist = (pts[1].1[0] - pts[0].1[0]).hypot(pts[1].1[1] - pts[0].1[1]);
    assert!(
        (dist - 3.008_165_08).abs() < 1e-4,
        "expected distance ~3.00816508 cm, got {dist}"
    );
    with_state(|s| s.recorded_pair_distance = Some(dist));
}

#[when("D selects both points and explicit Aligned placement is performed")]
fn d_selects_both_points_aligned(world: &mut ApplicationWorld) {
    let pts = standalone_points(world);
    let p0 = world.sketch_pixel_of(pts[0].1);
    let p1 = world.sketch_pixel_of(pts[1].1);
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    left_click(world, p0);
    left_click(world, p1);
    right_click(world, [p1[0] + 40, p1[1]]);
    let row = diagnostics::pointer_pixels(world.run("Aligned").center());
    left_click(world, row);
    let mid = [
        pts[0].1[0].midpoint(pts[1].1[0]),
        pts[0].1[1].midpoint(pts[1].1[1]),
    ];
    let dx = pts[1].1[0] - pts[0].1[0];
    let dy = pts[1].1[1] - pts[0].1[1];
    let len = dx.hypot(dy).max(1e-6);
    let place = world.sketch_pixel_of([mid[0] - dy / len * 0.8, mid[1] + dx / len * 0.8]);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(regex = r"^Edit Dimension (d[0-9]+) opens with ([0-9.]+ mm) selected$")]
fn edit_dimension_opens_selected(world: &mut ApplicationWorld, name: String, value: String) {
    expect_editor_selected(world, &name, &value);
}

#[then("the editor closes and annotation 35 is displayed")]
fn editor_closes_annotation_35(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("35");
}

#[then("the second point moves visibly farther from the first")]
fn second_point_moves_farther(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_pair_distance.unwrap());
    let pts = standalone_points(world);
    let after = (pts[1].1[0] - pts[0].1[0]).hypot(pts[1].1[1] - pts[0].1[1]);
    assert!(
        after > before + 0.1,
        "expected point separation to grow from {before}, got {after}"
    );
}

#[given("General Dimension is active and the oblique line is selected")]
#[given("the oblique line is selected in General Dimension")]
fn general_dim_active_oblique_selected(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    world.pump(Vec::new());
}

#[when("the annotation is placed and individual keys 1 then 0 then Return are performed")]
fn place_and_type_10(world: &mut ApplicationWorld) {
    let offset = line_normal_offset(world, 0, 0.4);
    let place = line_offset_pixel(world, 0, 0.5, offset);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    type_keys_and_return(world, &["1", "0"]);
}

#[then("annotation 10 is displayed")]
#[then("annotation 10 returns")]
fn annotation_10_displayed(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
}

#[when("Measure selects the curve")]
fn measure_selects_curve(world: &mut ApplicationWorld) {
    world.escape();
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    world.pump(Vec::new());
}

#[then("Curve Length is 10.000 mm")]
fn curve_length_10(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 10.000 mm");
}

#[when("the user measure its endpoints")]
#[when("the user measure its endpoints again")]
fn user_measure_endpoints(world: &mut ApplicationWorld) {
    world.escape();
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p0 = line_pixel(world, 0, 0.);
    let p1 = line_pixel(world, 0, 1.);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[then("its displayed endpoint Delta Y is 20.000 mm")]
fn displayed_delta_y_20(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Point");
    world.expect_measure("Y 20.000");
}

#[when("the user close Measure, select the line, choose Vertical and accept 50")]
fn close_measure_vertical_50(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    select_line_and_choose_orientation(world, 0, "Vertical");
    let place = line_offset_pixel(world, 0, 0.5, [1.5, 0.]);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    type_keys_and_return(world, &["5", "0"]);
    world.escape();
    world.pump(Vec::new());
}

#[then("its displayed endpoint Delta Z is 50.000 mm while Delta Y remains 20.000 mm")]
fn displayed_delta_z_50_y_20(world: &mut ApplicationWorld) {
    world.expect_measure("Z 50.000");
    world.expect_measure("Y 20.000");
}

#[given(
    "the user creates an aligned dimension at 10.0429920 mm, then edits it to 10 mm in this session"
)]
fn create_aligned_10_043_then_10(world: &mut ApplicationWorld) {
    select_line_and_choose_orientation(world, 0, "Aligned");
    let offset = line_normal_offset(world, 0, 0.4);
    let place = line_offset_pixel(world, 0, 0.5, offset);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    expect_editor_selected(world, "d0", "10.042992 mm");
    type_keys_and_return(world, &["1", "0"]);
    world.expect_annotation("10");
    world.escape();
    world.pump(Vec::new());
}

#[then("annotation 10.043 remains")]
#[then("annotation 10.043 returns")]
fn annotation_10_043_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("10.043");
}

#[when("explicit Aligned choice produces a parallel offset preview")]
fn explicit_aligned_produces_preview(world: &mut ApplicationWorld) {
    let interior = line_pixel(world, 0, 0.3);
    right_click(world, [interior[0] + 40, interior[1]]);
    let row = diagnostics::pointer_pixels(world.run("Aligned").center());
    left_click(world, row);
    let offset = line_normal_offset(world, 0, 0.4);
    let preview = line_offset_pixel(world, 0, 0.5, offset);
    hover(world, preview);
    world.pump(Vec::new());
    expect_aligned_preview(world);
}

#[then("the line remains without a newly visible dimension annotation")]
fn line_without_new_annotation(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
}

#[given("the sloping line has a point constrained to its midpoint")]
fn sloping_line_has_midpoint_point(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    with_state(|s| s.recorded_length = Some(len));
    assert_eq!(world.edited_geometry().lines().len(), 1);
    assert!(
        world
            .edited_geometry()
            .constraints()
            .iter()
            .any(|c| matches!(
                c.relation,
                oblikovati_model::sketch::PlanarConstraint::Midpoint { .. }
            )),
        "expected a midpoint constraint on the sloping line"
    );
}

#[when("General Dimension selects the line and opens its context menu")]
fn select_line_open_context_menu(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    right_click(world, [interior[0] + 40, interior[1]]);
    world.pump(Vec::new());
}

#[then("the menu offers Aligned, Vertical and Horizontal and Edit Dimension is checked")]
fn menu_offers_aligned_vertical_horizontal_edit_checked(world: &mut ApplicationWorld) {
    for label in ["Aligned", "Vertical", "Horizontal", "Edit Dimension"] {
        world.expect_text(label);
    }
    assert!(
        world.menu_row_checked("Edit Dimension"),
        "expected Edit Dimension menu row to be checked"
    );
}

#[when("Aligned is chosen")]
fn aligned_is_chosen(world: &mut ApplicationWorld) {
    let row = diagnostics::pointer_pixels(world.run("Aligned").center());
    left_click(world, row);
    let offset = line_normal_offset(world, 0, 0.4);
    let preview = line_offset_pixel(world, 0, 0.5, offset);
    hover(world, preview);
    world.pump(Vec::new());
}

#[then("an offset preview parallel to the line appears")]
fn offset_preview_parallel_appears(world: &mut ApplicationWorld) {
    expect_aligned_preview(world);
}

#[when("8 then Return are pressed")]
fn press_8_then_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["8"]);
}

#[then("the annotation reads 8 and the line visibly lengthens")]
fn annotation_8_and_lengthens(world: &mut ApplicationWorld) {
    world.expect_annotation("8");
    let before = with_state(|s| s.recorded_length.unwrap());
    let after = line_length(world, 0);
    assert!(
        after > before + 0.01,
        "expected line to lengthen from {before}, got {after}"
    );
}
