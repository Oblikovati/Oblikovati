// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/centerline`: scenarios 05–07 (diameter-style placement, cancel, edit/undo/redo).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn dimension_two_lines_at(
    world: &mut ApplicationWorld,
    first: oblikovati_model::sketch::SketchEntityId,
    second: oblikovati_model::sketch::SketchEntityId,
) {
    start_general_dimension(world);
    let p1 = line_pixel(world, first, 0.3);
    let p2 = line_pixel(world, second, 0.3);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
    let geometry = world.edited_geometry();
    let [a0, a1] = line_endpoints(&geometry, first);
    let [b0, b1] = line_endpoints(&geometry, second);
    let min_x = a0[0].min(a1[0]).min(b0[0]).min(b1[0]);
    let max_x = a0[0].max(a1[0]).max(b0[0]).max(b1[0]);
    let mid_y = a0[1].midpoint(b0[1]);
    let place = world.sketch_pixel_of([min_x.midpoint(max_x), mid_y]);
    hover_pixel(world, place);
    // Capture live preview annotation text before clicking to place.
    let preview_labels: Vec<String> = world
        .app()
        .owner
        .dimension_annotations()
        .unwrap()
        .labels
        .into_iter()
        .map(|l| l.text)
        .collect();
    world.observed_rows = Some(preview_labels.join(" "));
    synthetic_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn reopen_diameter_annotation(world: &mut ApplicationWorld, needle: &str) {
    start_general_dimension(world);
    let at = world.exact_run_center(needle);
    world.opened_value = Some(needle.to_owned());
    synthetic_click(world, at);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension dialog to open for {needle:?}"
    );
}

// centerline-05
#[given("the upper centerline and lower regular line are 13.1850982 mm apart")]
fn upper_and_lower_13_185_apart(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    expect_line_centerline(world, upper, true);
    expect_line_centerline(world, lower, false);
    let geometry = world.edited_geometry();
    let gap_mm =
        (line_midpoint_y(&geometry, upper) - line_midpoint_y(&geometry, lower)).abs() * 10.0;
    assert!(
        (gap_mm - 13.1850982).abs() < 1e-4,
        "expected 13.1850982 mm gap, got {gap_mm}"
    );
}

#[when("the user create a dimension across the centerline")]
fn create_dimension_across_centerline(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    dimension_two_lines_at(world, upper, lower);
}

#[then("Edit Dimension shows d27 with 26.3701964 mm")]
fn edit_dimension_d27_26_37(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("d27") && text.contains("26.3701964mm"),
        "expected d27 with 26.3701964 mm in Edit Dimension, got {text:?}"
    );
}

#[when("the user accept the unchanged value and exit General Dimension")]
fn accept_unchanged_and_exit_dimension(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    exit_general_dimension(world);
}

#[then("the retained annotation displays a diameter prefix and rounded value 26.37")]
fn retained_annotation_diameter_26_37(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}26.37");
}

#[then("extension lines span both sides of the centerline")]
fn extension_lines_span_both_sides(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let geometry = world.edited_geometry();
    let axis_y = line_midpoint_y(&geometry, upper);
    let label = world
        .app()
        .owner
        .dimension_annotations()
        .unwrap()
        .labels
        .into_iter()
        .find(|label| label.text.contains("\u{2300}26.37"))
        .expect("expected diameter annotation label");
    let witnesses = label
        .witnesses
        .expect("expected extension line witnesses on diameter dimension");
    let y0 = witnesses[0][1];
    let y1 = witnesses[1][1];
    assert!(
        (y0 < axis_y - 1e-4 && y1 > axis_y + 1e-4) || (y1 < axis_y - 1e-4 && y0 > axis_y + 1e-4),
        "expected extension lines to span both sides of centerline y={axis_y}, got witnesses={witnesses:?}"
    );
}

// centerline-06
#[given("the retained centerline-created d27 annotation displays diameter-prefixed 26.37")]
fn retained_d27_displays_26_37(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}26.37");
}

#[when("the user reopen it with General Dimension")]
fn reopen_d27_with_general_dimension(world: &mut ApplicationWorld) {
    reopen_diameter_annotation(world, "\u{2300}26.37");
}

#[then("the editor selects 26.3701964 mm")]
#[then("d27 still selects 26.3701964 mm")]
fn editor_selects_26_3701964(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("d27") && text.contains("26.3701964mm"),
        "expected d27 selecting 26.3701964 mm, got {text:?}"
    );
    assert!(
        world.text_is_selected("26.3701964mm"),
        "expected 26.3701964 mm to be selected"
    );
}

#[when("the user type 2 then 8 and press Escape")]
fn type_2_then_8_and_escape(world: &mut ApplicationWorld) {
    world.type_text("2");
    world.pump(Vec::new());
    world.type_text("8");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_none(),
        "expected Edit Dimension to close on Escape"
    );
}

// centerline-07
#[given("the d27 editor is open with 26.3701964 mm selected")]
fn d27_editor_open_26_37(world: &mut ApplicationWorld) {
    world.text_creation_baseline = Some(world.edited_geometry());
    reopen_diameter_annotation(world, "\u{2300}26.37");
    editor_selects_26_3701964(world);
}

#[when("the user type 2 then 8 and accept with Enter")]
fn type_2_then_8_and_enter(world: &mut ApplicationWorld) {
    world.type_text("2");
    world.pump(Vec::new());
    world.type_text("8");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user exit General Dimension")]
fn exit_general_dimension_step(world: &mut ApplicationWorld) {
    exit_general_dimension(world);
}

#[then("the annotation displays diameter-prefixed 28")]
fn annotation_displays_diameter_28(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}28");
}

#[then("the upper horizontal reference moves upward visibly")]
fn upper_reference_moves_upward(world: &mut ApplicationWorld) {
    let before = world
        .text_creation_baseline
        .clone()
        .expect("expected baseline geometry");
    let upper = upper_line_id(world);
    let y0 = line_midpoint_y(&before, upper);
    let y1 = line_midpoint_y(&world.edited_geometry(), upper);
    assert!(
        y1 > y0 + 0.05,
        "expected upper horizontal reference to move upward from y={y0} to y={y1}"
    );
}

#[when("the user undo the edit")]
fn undo_dimension_edit(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the annotation returns to diameter-prefixed 26.37 and its prior reference position")]
fn annotation_returns_to_26_37_and_prior_position(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}26.37");
    let before = world
        .text_creation_baseline
        .clone()
        .expect("expected baseline geometry");
    let upper = upper_line_id(world);
    let y0 = line_midpoint_y(&before, upper);
    let y1 = line_midpoint_y(&world.edited_geometry(), upper);
    assert!(
        (y1 - y0).abs() < 1e-5,
        "expected upper reference to return to y={y0}, got y={y1}"
    );
}

#[when("the user immediately redo the edit")]
fn redo_dimension_edit(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the annotation and shifted reference return to the 28 state")]
fn annotation_and_reference_return_to_28(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}28");
    upper_reference_moves_upward(world);
}

#[when("the user reopen d27")]
fn reopen_d27_after_redo(world: &mut ApplicationWorld) {
    reopen_diameter_annotation(world, "\u{2300}28");
}

#[then("the editor selects 28 mm")]
fn editor_selects_28_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("d27") && text.contains("28mm"),
        "expected d27 selecting 28 mm, got {text:?}"
    );
    assert!(world.text_is_selected("28mm"), "expected 28 mm selected");
}
