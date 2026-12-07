// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01-06: Drive radius-constrained arc, mode comparison, cancel, undo/redo, free radius.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_pixel_by_name, arc_geometry, arc_length_cm, arc_place_pixel, arc_point_pixel,
    circle_place_pixel, circle_point_pixel, exit_to_ready, expect_editor_selected, left_click,
    open_dimension_type_submenu, reset_state, select_arc_and_choose_arc_length,
    type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the sketch contains a radius-dimensioned arc and a separate circle")]
fn sketch_has_radius_arc_and_circle(world: &mut ApplicationWorld) {
    reset_state();
    assert_eq!(world.edited_geometry().arcs().len(), 1);
    assert_eq!(world.edited_geometry().circles().len(), 1);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
    let (_, r, _, sweep) = arc_geometry(world);
    with_state(|s| {
        s.recorded_radius = Some(r);
        s.recorded_sweep = Some(sweep.abs());
        s.recorded_length = Some(r * sweep.abs());
    });
}

#[when("the user select only the arc curve and choose Dimension Type then Arc Length")]
#[when("the user select its curve and choose Dimension Type then Arc Length")]
fn select_arc_choose_arc_length(world: &mut ApplicationWorld) {
    select_arc_and_choose_arc_length(world);
}

#[when("the user type 1 then 2 and press Return")]
fn type_1_2_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["1", "2"]);
}

#[then("d19 displays 12 and the visible arc sweep changes")]
fn d19_displays_12_and_sweep_changes(world: &mut ApplicationWorld) {
    world.expect_annotation("12");
    let before = with_state(|s| s.recorded_sweep.unwrap());
    let (_, _, _, after_sweep) = arc_geometry(world);
    assert!(
        (after_sweep.abs() - before).abs() > 0.05,
        "expected arc sweep to change from {before}, got {}",
        after_sweep.abs()
    );
}

#[then("the pre-existing radius dimension remains visible")]
fn preexisting_radius_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("5");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[when("the user inspect Dimension Type for the selected open arc")]
fn inspect_dim_type_open_arc(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    open_dimension_type_submenu(world, place);
}

#[then("Radius, Diameter and Arc Length are available")]
fn radius_diameter_arc_length_available(world: &mut ApplicationWorld) {
    let menu = world
        .state()
        .dimension_type
        .expect("expected circular Dimension Type menu for arc");
    assert!(menu.offers_arc_length);
    world.expect_text("Radius");
    world.expect_text("Diameter");
    world.expect_text("Arc Length");
}

#[when("the user inspect Dimension Type for a circle")]
fn inspect_dim_type_circle(world: &mut ApplicationWorld) {
    let radius = diagnostics::pointer_pixels(world.run("Radius").center());
    left_click(world, radius);
    world.pump(Vec::new());
    exit_to_ready(world);
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = circle_point_pixel(world, 0.4);
    left_click(world, curve);
    let place = circle_place_pixel(world, 0.4, 1.5);
    open_dimension_type_submenu(world, place);
}

#[then("Radius and Diameter are offered and Arc Length is absent in that menu")]
fn radius_diameter_only_for_circle(world: &mut ApplicationWorld) {
    let menu = world
        .state()
        .dimension_type
        .expect("expected circular Dimension Type menu for circle");
    assert!(!menu.offers_arc_length);
    world.expect_text("Radius");
    world.expect_text("Diameter");
    assert!(
        !world.frame.runs.iter().any(|run| run.text == "Arc Length"),
        "expected Arc Length to be absent for a circle"
    );
}

#[given("the user places an Arc Length dimension, opening d73 at 15.6566992 mm")]
fn place_arc_length_d73(world: &mut ApplicationWorld) {
    reset_state();
    select_arc_and_choose_arc_length(world);
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    expect_editor_selected(world, Some("d73"), "15.6566992 mm");
}

#[when("the user type 2 then 0 and press Escape")]
fn type_2_0_escape(world: &mut ApplicationWorld) {
    world.type_text("2");
    world.pump(Vec::new());
    world.type_text("0");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("the placed 15.657 annotation remains")]
fn placed_15_657_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("15.657");
}

#[when("the user reopen it")]
fn reopen_d73(world: &mut ApplicationWorld) {
    let pos = annotation_pixel_by_name(world, "d73");
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("15.6566992 mm is selected in the editor")]
fn selected_15_6566992_in_editor(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d73"), "15.6566992 mm");
}

#[given("the user edits d73 to 20 mm and exits the command in this session")]
fn edit_d73_to_20_and_exit(world: &mut ApplicationWorld) {
    reset_state();
    let initial = arc_length_cm(world);
    with_state(|s| s.recorded_length = Some(initial));
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel_by_name(world, "d73");
    left_click(world, pos);
    world.pump(Vec::new());
    type_keys_and_return(world, &["2", "0"]);
    world.expect_annotation("20");
    exit_to_ready(world);
}

#[then("the annotation displays 15.657 and the arc becomes smaller")]
fn annotation_15_657_arc_smaller(world: &mut ApplicationWorld) {
    world.expect_annotation("15.657");
    let now = arc_length_cm(world);
    assert!(
        (now - 1.56567).abs() < 1e-2,
        "expected smaller arc length ~1.5657 cm, got {now}"
    );
}

#[then("20 and the larger outline return")]
fn twenty_and_larger_outline_return(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    let now = arc_length_cm(world);
    assert!(
        (now - 2.0).abs() < 1e-3,
        "expected 20 mm (2.0 cm) arc length, got {now}"
    );
}

#[when("the user select Arc Length and place d73")]
fn select_arc_length_place_d73(world: &mut ApplicationWorld) {
    reset_state();
    select_arc_and_choose_arc_length(world);
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
}

#[when("cancel its initial value edit and then reopen it and accept 20")]
fn cancel_initial_reopen_accept_20(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let pos = annotation_pixel_by_name(world, "d73");
    left_click(world, pos);
    world.pump(Vec::new());
    type_keys_and_return(world, &["2", "0"]);
    world.expect_annotation("20");
}

#[when("the user exit General Dimension, open Measure and select the arc")]
fn exit_dimension_open_measure_select_arc(world: &mut ApplicationWorld) {
    exit_to_ready(world);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    world.pump(Vec::new());
}

#[then("Measure reports length 20.000 mm, radius 6.068 mm and angle 188.83 degrees")]
fn measure_20_6_068_188_83(world: &mut ApplicationWorld) {
    world.expect_measure("Length 20.000 mm");
    world.expect_measure("Radius 6.068 mm");
    world.expect_measure("188.83 deg");
}

#[given("the open circular arc has no arc-length dimension")]
fn open_arc_has_no_arc_length_dim(world: &mut ApplicationWorld) {
    reset_state();
    assert_eq!(world.edited_geometry().arcs().len(), 1);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
}

#[when("place the annotation")]
fn place_arc_annotation(world: &mut ApplicationWorld) {
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.opened_value = Some("15.657".into());
}

#[then("Edit Dimension shows its measured arc length")]
fn edit_dim_shows_measured_arc_length(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d73"), "15.6566992 mm");
}

#[when("the user enter another length and press Escape")]
fn enter_another_length_escape(world: &mut ApplicationWorld) {
    world.type_text("25");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("the placed dimension remains at the original measured length")]
fn placed_dim_remains_original(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("15.657");
}

#[then("its original value is selected rather than the cancelled input")]
fn original_value_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d73"), "15.6566992 mm");
}
