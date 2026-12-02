// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 07-10: Unconstrained radius to 20 mm, zero length + undo/redo, preview cancel, default reset.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_pixel_by_name, arc_geometry, arc_length_cm, arc_place_pixel, arc_point_pixel,
    exit_to_ready, hover, left_click, open_dimension_type_submenu, reset_state,
    select_arc_and_choose_arc_length, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the open arc has a free radius, fixed radial guide directions and sweep 188.83 deg")]
fn open_arc_free_radius_188_83(world: &mut ApplicationWorld) {
    reset_state();
    let (_, _, _, sweep) = arc_geometry(world);
    assert!(
        (sweep.abs().to_degrees() - 188.83).abs() < 0.05,
        "expected sweep ~188.83 deg, got {}",
        sweep.abs().to_degrees()
    );
}

#[when("the user edit its arc-length dimension to 20 mm and accept")]
fn edit_arc_length_to_20_accept(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel_by_name(world, "d73");
    left_click(world, pos);
    world.pump(Vec::new());
    world.type_text("20");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.expect_annotation("20");
}

#[when("exit General Dimension")]
fn exit_general_dim(world: &mut ApplicationWorld) {
    exit_to_ready(world);
}

#[when("the user open Measure and select the arc")]
fn open_measure_select_arc(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    world.pump(Vec::new());
}

#[then("Measure reports Curve Length 20.000 mm")]
fn measure_curve_length_20(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 20.000 mm");
}

#[then("Measure reports Radius 6.068 mm and Angle 188.83 deg")]
fn measure_radius_6_068_angle_188_83(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 6.068 mm");
    world.expect_measure("188.83 deg");
}

#[given("d73 drives the open arc to length 20 mm")]
fn d73_drives_arc_to_20(world: &mut ApplicationWorld) {
    reset_state();
    let (center, _, _, _) = arc_geometry(world);
    with_state(|s| s.recorded_center = Some(center));
    world.expect_annotation("20");
    assert!((arc_length_cm(world) - 2.0).abs() < 1e-3);
}

#[when("the user reopen d73 and replace its value with 0")]
fn reopen_d73_replace_0(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel_by_name(world, "d73");
    left_click(world, pos);
    world.pump(Vec::new());
    world.type_text("0");
    world.pump(Vec::new());
}

#[when("press Enter")]
fn press_enter(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the arc outline and arc-length annotation disappear from the current view")]
#[then("the zero-value visual state returns")]
fn zero_value_visual_state(world: &mut ApplicationWorld) {
    let (_, r, _, _) = arc_geometry(world);
    assert!(r < 1e-4, "expected collapsed arc radius near 0, got {r}");
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        !annotations
            .labels
            .iter()
            .any(|l| l.edit.as_ref().is_some_and(|e| e.name == "d73")),
        "expected d73 arc-length annotation to disappear, got {annotations:?}"
    );
}

#[then("its center point remains visible")]
fn center_point_remains_visible(world: &mut ApplicationWorld) {
    let expected = with_state(|s| s.recorded_center.unwrap());
    let (center, _, _, _) = arc_geometry(world);
    assert!(
        (center[0] - expected[0]).hypot(center[1] - expected[1]) < 1e-4,
        "expected center at {expected:?}, got {center:?}"
    );
}

#[then("the 20 mm arc outline and annotation return")]
fn twenty_mm_arc_and_annotation_return(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    let len = arc_length_cm(world);
    assert!(
        (len - 2.0).abs() < 1e-3,
        "expected 20 mm arc outline to return, got {len} cm"
    );
}

#[given("an upper-right arc is available for dimensioning")]
fn upper_right_arc_available(world: &mut ApplicationWorld) {
    reset_state();
    assert_eq!(world.edited_geometry().arcs().len(), 1);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
}

#[when("the user start General Dimension and choose Arc Length from Dimension Type")]
fn start_dim_choose_arc_length(world: &mut ApplicationWorld) {
    select_arc_and_choose_arc_length(world);
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        annotations
            .labels
            .iter()
            .any(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview && l.line.is_some()),
        "expected curved arc-length preview before Escape, got {annotations:?}"
    );
}

#[when("the user press Escape before placing the annotation")]
fn escape_before_placing(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the curved length preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        !annotations
            .labels
            .iter()
            .any(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview),
        "expected preview to disappear, got {annotations:?}"
    );
    world.expect_ready();
}

#[given(
    "the user starts General Dimension, selects the arc, chooses Arc Length and cancels the unplaced preview in this session"
)]
fn start_select_choose_arc_length_cancel(world: &mut ApplicationWorld) {
    reset_state();
    select_arc_and_choose_arc_length(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("the user restart General Dimension and select the same arc")]
fn restart_dim_select_same_arc(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    hover(world, place);
    world.pump(Vec::new());
}

#[when("the user open Dimension Type")]
#[when("Dimension Type is opened")]
fn open_dim_type(world: &mut ApplicationWorld) {
    let place = arc_place_pixel(world, 0.35, 1.5);
    open_dimension_type_submenu(world, place);
}

#[then("Radius is checked in the menu")]
fn radius_checked_in_menu(world: &mut ApplicationWorld) {
    let menu = world
        .state()
        .dimension_type
        .expect("expected circular Dimension Type menu");
    assert_eq!(menu.current, "radius");
    world.expect_text("Radius");
}

#[when("the user explicitly choose Arc Length and place the annotation")]
fn explicitly_choose_arc_length_and_place(world: &mut ApplicationWorld) {
    let item = diagnostics::pointer_pixels(world.run("Arc Length").center());
    left_click(world, item);
    let place = arc_place_pixel(world, 0.35, 1.5);
    hover(world, place);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}
