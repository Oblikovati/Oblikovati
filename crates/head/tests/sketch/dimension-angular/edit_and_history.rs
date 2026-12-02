// SPDX-License-Identifier: GPL-2.0-only
//! Edit recovery, deletion, and undo/redo history steps for angular dimensions.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    current_angle_deg, hover, left_click, line_dir, open_measure_and_select_both,
    place_sector_annotation, record_sloping_orientation, reopen_sole_angle_editor, right_click,
    select_both_lines_in_dimension, sloping_line_index, sole_angle_annotation_pixel,
    type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the annotation editor is reopened")]
fn given_reopen_annotation_editor(world: &mut ApplicationWorld) {
    record_sloping_orientation(world);
    reopen_sole_angle_editor(world);
}

#[given("the user reopens d72 and cancels an edit without changing its value")]
fn given_reopen_d72_and_cancel(world: &mut ApplicationWorld) {
    record_sloping_orientation(world);
    reopen_sole_angle_editor(world);
    world.escape();
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
}

#[given("the user edits d72 to 120 degrees in this session and closes Measure")]
fn given_edit_d72_to_120_and_close_measure(world: &mut ApplicationWorld) {
    record_sloping_orientation(world);
    reopen_sole_angle_editor(world);
    type_keys_and_return(world, &["1", "2", "0"]);
    world.expect_annotation("120.00");
    open_measure_and_select_both(world);
    world.expect_measure("Angle 120.00 deg");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given(
    "the user places the angle between the midpoint line and the other sloping line and accepts its initial value unchanged in this session"
)]
fn given_place_midpoint_angle_unchanged(world: &mut ApplicationWorld) {
    select_both_lines_in_dimension(world);
    place_sector_annotation(world, false);
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the retained annotation menu is opened")]
fn given_open_annotation_menu(world: &mut ApplicationWorld) {
    let pos = sole_angle_annotation_pixel(world);
    hover(world, pos);
    right_click(world, pos);
    world.pump(Vec::new());
    world.expect_text("Delete");
}

#[when("the annotation is reopened and invalid-expression recovery accepts 120")]
fn reopen_and_recover_120(world: &mut ApplicationWorld) {
    reopen_sole_angle_editor(world);
    world.type_text("/");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.expect_text("The expression cannot be evaluated.");
    let ok = diagnostics::pointer_pixels(world.run("OK").center());
    left_click(world, ok);
    world.pump(Vec::new());
    type_keys_and_return(world, &["1", "2", "0"]);
}

#[then("the editor closes with annotation 120.00 and the sloping line rotates visibly")]
#[then("annotation 120.00 is displayed and the sloping line rotates")]
fn editor_closes_120_and_rotates(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("120.00");
    let before = with_state(|s| s.recorded_sloping_dir).expect("recorded orientation");
    let idx = sloping_line_index(world);
    let after = line_dir(world, idx);
    let dot = (before[0] * after[0] + before[1] * after[1]).abs();
    assert!(dot < 0.999, "expected sloping line to rotate, dot={dot}");
}

#[then("annotation 145.33 and the preceding line orientation return")]
fn annotation_145_33_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("145.33");
    let before = with_state(|s| s.recorded_sloping_dir).expect("recorded orientation");
    let idx = sloping_line_index(world);
    let after = line_dir(world, idx);
    let dot = (before[0] * after[0] + before[1] * after[1]).abs();
    assert!(
        dot > 0.999,
        "expected preceding line orientation to return, dot={dot}"
    );
}

#[then("annotation 120.00 and the steeper line return")]
fn annotation_120_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("120.00");
    let before = with_state(|s| s.recorded_sloping_dir).expect("recorded orientation");
    let idx = sloping_line_index(world);
    let after = line_dir(world, idx);
    let dot = (before[0] * after[0] + before[1] * after[1]).abs();
    assert!(
        dot < 0.999,
        "expected steeper line orientation to return, dot={dot}"
    );
}

#[then("annotation and angular witnesses disappear while both curves remain visible")]
#[then("the annotation and witnesses disappear with both curves retained")]
fn annotation_and_witnesses_disappear(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        annotations.labels.is_empty(),
        "expected no annotations after delete, got {:?}",
        annotations.labels
    );
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[then("120.00 and its witnesses return")]
fn annotation_120_and_witnesses_return(world: &mut ApplicationWorld) {
    world.expect_annotation("120.00");
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|l| l.text == "120.00")
        .expect("expected 120.00 annotation");
    assert!(label.line.is_some(), "expected angular line to return");
    assert!(
        label.witnesses.is_some(),
        "expected angular witnesses to return"
    );
}

#[when("the user redo again")]
fn redo_again(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("the annotation remains visible")]
fn annotation_remains_visible(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        !annotations.labels.is_empty(),
        "expected angular annotation to remain visible"
    );
}

#[when("the user close Measure and press Ctrl+Z")]
fn close_measure_and_ctrl_z(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("the value-edit transaction restores the original angle")]
fn restores_original_angle(world: &mut ApplicationWorld) {
    let angle = current_angle_deg(world).expect("expected angular constraint to remain");
    assert!(
        (angle - 22.6026594).abs() < 0.05,
        "expected original ~22.60 deg angle, got {angle}"
    );
}

#[then("the 30.00 annotation and rotated line return")]
fn annotation_30_and_rotated_return(world: &mut ApplicationWorld) {
    world.expect_annotation("30.00");
    let angle = current_angle_deg(world).expect("expected angular constraint");
    assert!((angle - 30.0).abs() < 0.05, "expected 30 deg, got {angle}");
}
