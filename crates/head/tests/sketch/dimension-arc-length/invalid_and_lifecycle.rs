// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 11-15: Slash error recovery, measure & multi-undo/redo, duplicate, delete, mixed pick.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_pixel_by_name, arc_length_cm, arc_midpoint_pixel, arc_place_pixel, arc_point_pixel,
    ctrl_key, exit_to_ready, expect_editor_selected, hover, left_click, reset_state, right_click,
    select_arc_and_choose_arc_length, type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user reopens d76 with its initial value selected")]
fn reopen_d76_initial_selected(world: &mut ApplicationWorld) {
    reset_state();
    let len = arc_length_cm(world);
    with_state(|s| s.recorded_length = Some(len));
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel_by_name(world, "d76");
    left_click(world, pos);
    world.pump(Vec::new());
    expect_editor_selected(world, Some("d76"), "71.4355962 mm");
}

#[when("the user enter a slash")]
fn enter_slash(world: &mut ApplicationWorld) {
    world.type_text("/");
    world.pump(Vec::new());
}

#[when("the user dismiss it with OK")]
fn dismiss_with_ok(world: &mut ApplicationWorld) {
    world.click_text("OK");
    world.pump(Vec::new());
}

#[when("the user type 6 and then 0 and press Return")]
fn type_6_0_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["6", "0"]);
}

#[then("the editor closes and the visible annotation reads 60")]
fn editor_closes_reads_60(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("60");
}

#[then("the arc visibly changes size")]
fn arc_visibly_changes_size(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_length.unwrap());
    let after = arc_length_cm(world);
    assert!(
        (after - before).abs() > 0.5,
        "expected arc length to change from {before}, got {after}"
    );
}

#[then("Measure reports length 60.000 mm")]
fn measure_length_60(world: &mut ApplicationWorld) {
    world.expect_measure("Length 60.000 mm");
}

#[given(
    "the user creates d76 at 71.4355962 mm, edits it to 60 mm and exits General Dimension in this session"
)]
fn create_d76_edit_60_exit(world: &mut ApplicationWorld) {
    reset_state();
    select_arc_and_choose_arc_length(world);
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    expect_editor_selected(world, Some("d76"), "71.4355962 mm");
    type_keys_and_return(world, &["6", "0"]);
    world.expect_annotation("60");
    exit_to_ready(world);
}

#[when("the user open Measure and select its arc curve")]
fn open_measure_select_arc_curve(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    world.pump(Vec::new());
}

#[then("Length is 60.000 mm and Radius is 20.998 mm and Angle is 163.72 degrees")]
fn measure_60_20_998_163_72(world: &mut ApplicationWorld) {
    world.expect_measure("Length 60.000 mm");
    world.expect_measure("Radius 20.998 mm");
    world.expect_measure("163.72 deg");
}

#[when("the user close Measure and press Ctrl+Z twice as separate actions")]
fn close_measure_undo_twice(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    ctrl_key(world, ViewportPhysicalKey::Z);
    let mid = crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner)
        .unwrap()
        .labels
        .iter()
        .any(|l| l.text == "71.436");
    ctrl_key(world, ViewportPhysicalKey::Z);
    let count = world.edited_geometry().dimensional_constraints().count();
    with_state(|s| {
        s.undo_mid_had_initial = mid;
        s.undo_end_count = count;
    });
}

#[then("first the original 71.436 annotation returns and then the annotation disappears")]
fn undo_twice_verified(_world: &mut ApplicationWorld) {
    let (mid, end) = with_state(|s| (s.undo_mid_had_initial, s.undo_end_count));
    assert!(mid, "expected 71.436 annotation after first Ctrl+Z");
    assert_eq!(
        end, 0,
        "expected annotation to disappear after second Ctrl+Z"
    );
}

#[when("the user press Ctrl+Y twice as separate actions")]
fn redo_twice(world: &mut ApplicationWorld) {
    ctrl_key(world, ViewportPhysicalKey::Y);
    let mid = crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner)
        .unwrap()
        .labels
        .iter()
        .any(|l| l.text == "71.436");
    ctrl_key(world, ViewportPhysicalKey::Y);
    let end = crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner)
        .unwrap()
        .labels
        .iter()
        .any(|l| l.text == "60");
    let len = arc_length_cm(world);
    with_state(|s| {
        s.redo_mid_had_initial = mid;
        s.redo_end_had_60 = end;
        s.redo_end_length = Some(len);
    });
}

#[then("first the initial annotation returns and then 60 returns with the smaller outline")]
fn redo_twice_verified(_world: &mut ApplicationWorld) {
    let (mid, end, len) =
        with_state(|s| (s.redo_mid_had_initial, s.redo_end_had_60, s.redo_end_length));
    assert!(mid, "expected 71.436 annotation after first Ctrl+Y");
    assert!(end, "expected 60 annotation after second Ctrl+Y");
    let len = len.unwrap();
    assert!(
        (len - 6.0).abs() < 1e-2,
        "expected 60 mm arc length, got {len} cm"
    );
}

#[given("the arc has a 60 mm arc-length dimension")]
#[given("the 60 mm annotation is visible")]
fn arc_has_60_mm_annotation(world: &mut ApplicationWorld) {
    reset_state();
    world.expect_annotation("60");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[when("the user explicitly choose Arc Length again and attempt to place another annotation")]
fn choose_arc_length_again_and_place(world: &mut ApplicationWorld) {
    select_arc_and_choose_arc_length(world);
    let place = arc_place_pixel(world, 0.7, 1.8);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Create Arc Length Dimension reports Sketch dimension already exists")]
fn duplicate_arc_length_warning(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Arc Length Dimension").is_some(),
        "expected Create Arc Length Dimension modal"
    );
    world.expect_text("Sketch dimension already exists");
}

#[then("the original 60 annotation remains and Ready is displayed")]
fn original_60_remains_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("60");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[when("the user right-click it and choose Delete")]
fn right_click_annotation_delete(world: &mut ApplicationWorld) {
    let pos = annotation_pixel_by_name(world, "d76");
    right_click(world, pos);
    world.pump(Vec::new());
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

#[then("the annotation and its dimension lines disappear while the arc remains visible")]
#[then("they disappear again while the visible arc remains")]
fn annotation_and_lines_disappear_arc_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.edited_geometry().arcs().len(), 1);
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(annotations.labels.is_empty());
}

#[then("the 60 annotation and dimension lines return")]
fn sixty_annotation_and_lines_return(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|l| l.text == "60")
        .expect("expected 60 annotation to return");
    assert!(
        label.line.is_some() && label.witnesses.is_some(),
        "expected arc-length dimension lines to return, got {label:?}"
    );
}

#[when("the initial arc click resolves as Middle Point")]
fn initial_arc_click_middle_point(world: &mut ApplicationWorld) {
    let mid = arc_midpoint_pixel(world);
    hover(world, mid);
    world.pump(Vec::new());
    left_click(world, mid);
    world.pump(Vec::new());
}

#[when("the subsequent mixed selection context menu is opened")]
fn mixed_selection_context_menu_opened(world: &mut ApplicationWorld) {
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    right_click(world, place);
    world.pump(Vec::new());
}

#[then("Dimension Type is not offered in that menu")]
fn dimension_type_not_offered(world: &mut ApplicationWorld) {
    assert!(
        world.state().dimension_type.is_none(),
        "expected Dimension Type menu not to be offered for mixed selection"
    );
    assert!(
        !world.frame.runs.iter().any(|r| r.text == "Dimension Type"),
        "expected Dimension Type not to appear in menu"
    );
}

#[when("the command is cleared and General Dimension is restarted")]
fn clear_and_restart_general_dim(world: &mut ApplicationWorld) {
    exit_to_ready(world);
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
}

#[when("only the arc curve is selected")]
fn select_only_arc_curve(world: &mut ApplicationWorld) {
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    hover(world, place);
    world.pump(Vec::new());
}

#[then("a radial preview appears")]
fn radial_preview_appears(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let preview = annotations
        .labels
        .iter()
        .find(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .expect("expected radial preview annotation");
    assert!(
        preview.line.is_some() && preview.text.starts_with("radius"),
        "expected radial preview, got {preview:?}"
    );
}
