// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01–07: Guided arc radius, cancel edit/preview, measured history, separate undo/redo.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_pixel, arc_geometry, arc_place_pixel, arc_point_pixel, expect_editor_selected,
    hover, left_click, open_dimension_type_submenu, type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the arc has a free radius and fixed radial guide directions")]
fn guided_arc_ready(world: &mut ApplicationWorld) {
    let (_, r, _, _) = arc_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[when("General Dimension places its radius")]
fn place_guided_arc_radius(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("4 then Return are performed")]
#[when("the user press 4 then Return")]
fn press_4_then_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["4"]);
}

#[then("annotation 4 remains and the arc shrinks")]
#[then("the arc shrinks and the radius annotation displays 4")]
fn annotation_4_and_arc_shrinks(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let before = with_state(|s| s.recorded_radius.unwrap());
    let (_, after, _, _) = arc_geometry(world);
    assert!(
        after < before - 0.1,
        "expected arc to shrink from {before}, got {after}"
    );
}

#[when("Measure selects the arc")]
fn measure_selects_arc(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        if world.state().dimension_tool_active {
            world.escape();
            world.pump(Vec::new());
        }
    }
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    world.pump(Vec::new());
}

#[then("Radius is 4.000 mm and Diameter is 8.000 mm")]
#[then("displayed Radius is 4.000 mm and Diameter is 8.000 mm")]
fn measure_radius_4_diameter_8(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 4.000 mm");
    world.expect_measure("Diameter 8.000 mm");
}

#[then("Length is 9.885 mm and Angle is 141.59 degrees")]
#[then("displayed Length is 9.885 mm and Angle is 141.59 degrees")]
fn measure_length_9_885_angle_141_59(world: &mut ApplicationWorld) {
    world.expect_measure("Length 9.885 mm");
    world.expect_measure("141.59 deg");
}

#[given("the user opens General Dimension and selects d44 to reopen its editor")]
fn reopen_d44_via_general_dimension(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel(world, "d44");
    left_click(world, pos);
    world.pump(Vec::new());
}

#[given("the existing d44 is reopened")]
fn existing_d44_reopened(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d44"), "4 mm");
}

#[when("6 then Escape are performed")]
fn type_6_then_escape(world: &mut ApplicationWorld) {
    world.type_text("6");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("the editor closes without accepting the tentative value")]
fn editor_closes_without_accepting(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("4");
}

#[when("the annotation is reopened")]
#[when("the user click the d44 annotation again")]
fn reopen_d44_annotation(world: &mut ApplicationWorld) {
    let pos = annotation_pixel(world, "d44");
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("4 mm is selected")]
fn four_mm_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d44"), "4 mm");
}

#[given("the user starts General Dimension and selects the arc")]
fn start_dimension_and_select_arc(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    world.pump(Vec::new());
}

#[given("an arc is selected")]
fn an_arc_is_selected(world: &mut ApplicationWorld) {
    assert!(world.state().dimension_type.is_some());
}

#[when("Radius is explicitly chosen through the menu")]
fn choose_radius_through_menu(world: &mut ApplicationWorld) {
    let place = arc_place_pixel(world, 0.35, 1.5);
    open_dimension_type_submenu(world, place);
    let item = diagnostics::pointer_pixels(world.run("Radius").center());
    left_click(world, item);
    hover(world, place);
    world.pump(Vec::new());
}

#[then("the preview disappears and Ready is displayed with the arc retained")]
fn preview_disappears_ready_arc_retained(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        !annotations
            .labels
            .iter()
            .any(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Preview),
        "expected preview to disappear"
    );
    world.expect_ready();
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[given(
    "the user creates d44 at its initial 7.1535111 mm radius, edits it to 4 mm and measures the arc"
)]
fn create_edit_and_measure_guided_d44(world: &mut ApplicationWorld) {
    place_guided_arc_radius(world);
    expect_editor_selected(world, Some("d44"), "7.1535111 mm");
    type_keys_and_return(world, &["4"]);
    world.escape();
    world.pump(Vec::new());
    measure_selects_arc(world);
    world.expect_measure("Radius 4.000 mm");
}

#[when("the user close Measure and undo the radius edit")]
fn close_measure_and_undo(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[when("the user reopen Measure and select the arc")]
fn reopen_measure_and_select_arc(world: &mut ApplicationWorld) {
    measure_selects_arc(world);
}

#[then("displayed Radius is 7.154 mm and Diameter is 14.307 mm")]
fn measure_radius_7_154(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 7.154 mm");
    world.expect_measure("Diameter 14.307 mm");
}

#[then("displayed Length is 17.677 mm and Angle is 141.59 degrees")]
fn measure_length_17_677(world: &mut ApplicationWorld) {
    world.expect_measure("Length 17.677 mm");
    world.expect_measure("141.59 deg");
}

#[when("the user close Measure and redo the radius edit")]
fn close_measure_and_redo(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
}

#[then("the displayed center remains 0.000 then 25.905 then 24.025 mm")]
fn measure_center_25_905_24_025(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000 Y 25.905 Z 24.025 mm");
}

#[given("an arc exists in the active sketch")]
#[given("a three-point arc exists in the active sketch")]
fn arc_exists_in_sketch(world: &mut ApplicationWorld) {
    let (_, r, _, _) = arc_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[when("Radius is explicitly selected and its preview canceled")]
fn radius_selected_and_canceled(world: &mut ApplicationWorld) {
    start_dimension_and_select_arc(world);
    choose_radius_through_menu(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("General Dimension is reentered and its annotation placed")]
fn reenter_dimension_and_place(world: &mut ApplicationWorld) {
    place_guided_arc_radius(world);
}

#[then("d73 opens with 18.9802037 mm selected")]
#[given("placement opens d73 with 18.9802037 mm selected")]
fn d73_opens_18_9802037(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d73"), "18.9802037 mm");
}

#[when("the user press D and select the arc curve away from its midpoint")]
fn press_d_and_select_arc(world: &mut ApplicationWorld) {
    start_dimension_and_select_arc(world);
}

#[when("the user place the radial preview")]
fn place_radial_preview(world: &mut ApplicationWorld) {
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Edit Dimension d44 opens with 7.1535111 mm selected")]
fn d44_opens_7_1535111(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d44"), "7.1535111 mm");
}

#[then("the sketch returns to Ready retaining the dimension")]
fn returns_to_ready_retaining_dimension(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("4");
}

#[given(
    "the user places the arc radius at its initial value 7.1535111 mm and then changes it to 4 mm in this session"
)]
fn place_7_153_then_edit_4_in_session(world: &mut ApplicationWorld) {
    let (_, r, _, _) = arc_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    place_guided_arc_radius(world);
    expect_editor_selected(world, Some("d44"), "7.1535111 mm");
    type_keys_and_return(world, &["4"]);
    world.escape();
    world.pump(Vec::new());
}

#[given("the fresh arc retains d44 with accepted radius 4 mm")]
fn fresh_arc_retains_d44_4(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    assert_eq!(world.state().dimensions_needed, Some(110));
}

#[then("the radius annotation returns to 7.154 and the original-size arc returns")]
fn annotation_returns_7_154(world: &mut ApplicationWorld) {
    world.expect_annotation("7.154");
    let before = with_state(|s| s.recorded_radius.unwrap());
    let (_, now, _, _) = arc_geometry(world);
    assert!(
        (now - before).abs() < 1e-3,
        "expected radius {before}, got {now}"
    );
}

#[then("the annotation disappears while the arc remains")]
fn annotation_disappears_arc_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[then("dimensions needed increases from 110 to 111")]
fn dof_increases_to_111(world: &mut ApplicationWorld) {
    assert_eq!(world.state().dimensions_needed, Some(111));
}

#[then("the original-value annotation returns and dimensions needed returns to 110")]
fn original_annotation_and_110_dof(world: &mut ApplicationWorld) {
    world.expect_annotation("7.154");
    assert_eq!(world.state().dimensions_needed, Some(110));
}

#[when("the user press Ctrl+Y again")]
fn ctrl_y_again(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("radius 4 and the smaller arc return")]
fn radius_4_and_smaller_arc_return(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let (_, now, _, _) = arc_geometry(world);
    assert!(
        (now - 0.4).abs() < 1e-3,
        "expected radius 0.4 cm, got {now}"
    );
}
