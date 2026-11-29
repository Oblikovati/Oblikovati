// SPDX-License-Identifier: GPL-2.0-only
//! Arc diameter scenarios (05, 10-17) for `features/sketch/dimension-diameter`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    arc_geometry, arc_pixel, arc_placement_pixel, exit_to_ready, expect_editor_selected,
    left_click, open_arc_dimension_type_menu, reopen_annotation_with_d, right_click,
    select_arc_diameter_from_menu, type_separate_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the YZ sketch contains an arc with a 20 mm radius")]
fn yz_sketch_has_20mm_arc(world: &mut ApplicationWorld) {
    let (_, radius, _) = arc_geometry(world);
    assert!(
        (radius - 2.0).abs() < 1e-4,
        "expected 20 mm (2.0 cm) radius, got {radius}"
    );
}

#[when("D selects its curve and Dimension Type is opened")]
#[when("D selects the same arc and opens Dimension Type")]
fn d_selects_arc_and_opens_dimension_type(world: &mut ApplicationWorld) {
    open_arc_dimension_type_menu(world);
}

#[then("Radius is checked and Diameter and Arc Length are offered")]
fn radius_checked_diameter_arc_length_offered(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().dimension_arc_type.as_deref(),
        Some("radius"),
        "expected Radius checked in Dimension Type"
    );
    world.expect_text("Radius");
    world.expect_text("Diameter");
    world.expect_text("Arc Length");
}

#[when("Diameter is selected")]
fn diameter_is_selected(world: &mut ApplicationWorld) {
    select_arc_diameter_from_menu(world);
}

#[then("a diameter preview 40 is displayed through the center")]
fn diameter_preview_40_through_center(world: &mut ApplicationWorld) {
    let (center, _, _) = arc_geometry(world);
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let preview = annotations
        .labels
        .iter()
        .find(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .expect("expected a preview dimension annotation");
    assert!(
        preview.text.contains("diameter") && preview.text.contains("40"),
        "expected diameter 40 preview, got {:?}",
        preview.text
    );
    let [a, b] = preview.line.expect("expected diameter line through center");
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    assert!(len > 1e-6, "expected nonzero diameter line");
    let cross = ((center[0] - a[0]) * dy - (center[1] - a[1]) * dx).abs() / len;
    assert!(
        cross < 1e-4,
        "expected diameter line to pass through center {center:?}, cross={cross}"
    );
}

#[then("the preview disappears and Ready is displayed with the arc retained")]
fn preview_disappears_ready_arc_retained(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        !annotations
            .labels
            .iter()
            .any(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview),
        "expected preview to disappear"
    );
    world.expect_ready();
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[given("the user selects Diameter for the arc and cancels its unplaced preview in this session")]
fn select_diameter_and_cancel_unplaced(world: &mut ApplicationWorld) {
    open_arc_dimension_type_menu(world);
    select_arc_diameter_from_menu(world);
    diameter_preview_40_through_center(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("the preview is radial 20 and Radius is checked")]
fn preview_radial_20_and_radius_checked(world: &mut ApplicationWorld) {
    assert_eq!(world.state().dimension_arc_type.as_deref(), Some("radius"));
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let preview = annotations
        .labels
        .iter()
        .find(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .expect("expected radial preview");
    assert!(
        preview.text.contains("radius") && preview.text.contains("20"),
        "expected radial 20 preview, got {:?}",
        preview.text
    );
}

#[when("Diameter is selected again and placement is performed")]
fn select_diameter_again_and_place(world: &mut ApplicationWorld) {
    select_arc_diameter_from_menu(world);
    let place = arc_placement_pixel(world);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Edit Dimension d75 opens with 40.0000000 mm selected")]
#[then("d75 opens with 40.0000000 mm selected")]
fn d75_opens_40_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d75", "40.0000000 mm");
}

#[given("the user reopens d75 with its value selected")]
fn reopen_d75_selected(world: &mut ApplicationWorld) {
    let (_, radius, _) = arc_geometry(world);
    with_state(|s| s.recorded_radius = Some(radius));
    reopen_annotation_with_d(world, "40");
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    world.expect_text("d75");
}

#[then("The expression cannot be evaluated warning opens with OK")]
fn eval_warning_opens_ok(world: &mut ApplicationWorld) {
    world.expect_text("The expression cannot be evaluated.");
    world.expect_text("OK");
}

#[then("the editor returns with slash selected")]
fn editor_returns_with_slash(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    let run = world.run_in_window("Edit Dimension", "/").clone();
    assert!(world.text_run_is_selected(&run));
}

#[when("separate keys 5 then 0 then Return are performed")]
fn separate_5_0_return(world: &mut ApplicationWorld) {
    type_separate_keys_and_return(world, &["5", "0"]);
}

#[then("the editor closes and annotation 50 remains")]
fn editor_closes_annotation_50_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("50");
}

#[then("the arc visibly enlarges")]
fn arc_visibly_enlarges(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_radius.unwrap_or(2.0));
    let (_, after, _) = arc_geometry(world);
    assert!(
        after > before + 0.2,
        "expected arc radius to enlarge from {before} cm, got {after} cm"
    );
}

#[given("the accepted 50 mm diameter is exited")]
fn accepted_50_exited(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("50");
}

#[when("Measure selects the arc as a Curve")]
#[when("Measure selects the arc")]
fn measure_selects_arc(world: &mut ApplicationWorld) {
    exit_to_ready(world);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let hit = arc_pixel(world);
    left_click(world, hit);
    world.pump(Vec::new());
}

#[then("Diameter is 50.000 mm and Radius is 25.000 mm")]
fn measure_diameter_50_radius_25(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 50.000 mm");
    world.expect_measure("Radius 25.000 mm");
}

#[then("the displayed center is 0.000 then 67.878 then -72.990 mm")]
fn displayed_center_arc_50(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 67.878 Z -72.990 mm");
}

#[given("the user edits d75 to 50 mm in this session and closes Measure")]
fn edit_d75_to_50_and_close_measure(world: &mut ApplicationWorld) {
    reopen_annotation_with_d(world, "40");
    type_separate_keys_and_return(world, &["5", "0"]);
    exit_to_ready(world);
    world.expect_annotation("50");
    measure_selects_arc(world);
    measure_diameter_50_radius_25(world);
    world.click_text("Done");
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("annotation 40 and the smaller arc return")]
fn annotation_40_and_smaller_arc(world: &mut ApplicationWorld) {
    world.expect_annotation("40");
    let (_, radius, _) = arc_geometry(world);
    assert!(
        (radius - 2.0).abs() < 1e-3,
        "expected 20 mm radius, got {radius}"
    );
}

#[then("annotation 50 and the larger arc return")]
fn annotation_50_and_larger_arc(world: &mut ApplicationWorld) {
    world.expect_annotation("50");
    let (_, radius, _) = arc_geometry(world);
    assert!(
        (radius - 2.5).abs() < 1e-3,
        "expected 25 mm radius, got {radius}"
    );
}

#[given("d75 is reopened with 50 mm selected")]
fn d75_reopened_50_selected(world: &mut ApplicationWorld) {
    let (center, radius, _) = arc_geometry(world);
    with_state(|s| {
        s.recorded_arc_center = Some(center);
        s.recorded_radius = Some(radius);
    });
    reopen_annotation_with_d(world, "50");
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    world.expect_text("d75");
}

#[when("separate keys 0 then Return are performed")]
fn separate_0_return(world: &mut ApplicationWorld) {
    type_separate_keys_and_return(world, &["0"]);
}

#[then("the editor closes without a warning and annotation 0 remains near the former center")]
fn editor_closes_zero_annotation(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_no_text("The expression cannot be evaluated.");
    world.expect_annotation("0");
}

#[then("the former arc span is no longer visible")]
fn former_arc_span_collapsed(world: &mut ApplicationWorld) {
    let (_, radius, _) = arc_geometry(world);
    assert!(
        radius < 1e-4,
        "expected collapsed arc radius near 0, got {radius} cm"
    );
}

#[then("Ready is displayed with the collapsed visible result retained")]
fn ready_with_collapsed_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("0");
    former_arc_span_collapsed(world);
}

#[given("the user edits d75 to zero and accepts it in this session")]
fn edit_d75_to_zero_in_session(world: &mut ApplicationWorld) {
    d75_reopened_50_selected(world);
    separate_0_return(world);
    exit_to_ready(world);
    world.expect_annotation("0");
}

#[then("the arc and annotation 50 return")]
#[then("the nonzero fixture returns")]
fn arc_and_annotation_50_return(world: &mut ApplicationWorld) {
    world.expect_annotation("50");
    let (_, radius, _) = arc_geometry(world);
    assert!(
        (radius - 2.5).abs() < 1e-3,
        "expected 25 mm radius, got {radius}"
    );
}

#[then("zero and the collapsed appearance return")]
fn zero_and_collapsed_return(world: &mut ApplicationWorld) {
    world.expect_annotation("0");
    former_arc_span_collapsed(world);
}

#[given("the restored annotation menu is open")]
fn restored_annotation_menu_open(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let pos = annotations
        .labels
        .iter()
        .find(|label| label.text == "50")
        .expect("expected 50 annotation")
        .position;
    let pixel = world.sketch_pixel_of(pos);
    super::fixture::hover(world, pixel);
    right_click(world, pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("Delete is clicked")]
fn delete_is_clicked(world: &mut ApplicationWorld) {
    let delete = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "Delete")
        .expect("expected Delete in context menu")
        .center();
    left_click(world, diagnostics::pointer_pixels(delete));
    world.pump(Vec::new());
}

#[then("annotation and diameter line disappear while the purple arc remains visible")]
#[then("annotation and line disappear with the arc retained")]
fn annotation_and_line_disappear_arc_retained(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.edited_geometry().arcs().len(), 1);
    world.expect_no_annotation("50");
}

#[then("annotation 50 and its line return")]
fn annotation_50_and_line_return(world: &mut ApplicationWorld) {
    world.expect_annotation("50");
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|l| l.text == "50")
        .expect("expected 50 annotation");
    assert!(label.line.is_some(), "expected diameter line to return");
}

#[when("Diameter is explicitly chosen and placed")]
fn diameter_explicitly_chosen_and_placed(world: &mut ApplicationWorld) {
    open_arc_dimension_type_menu(world);
    select_arc_diameter_from_menu(world);
    let place = arc_placement_pixel(world);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("expression recovery accepts 50")]
fn expression_recovery_accepts_50(world: &mut ApplicationWorld) {
    world.type_text("/");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_text("The expression cannot be evaluated.");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    type_separate_keys_and_return(world, &["5", "0"]);
    world.expect_annotation("50");
}
