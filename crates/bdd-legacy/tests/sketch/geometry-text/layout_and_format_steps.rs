// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 08–11: line position, alignment, offset, stretch, and Fit Text.
use super::super::super::ApplicationWorld;
use super::helpers::{
    OBSERVED_BOUNDS, apply_alignment_check, click_dialog_button, click_ok, click_path,
    click_update, current_draft, double_click_text, focus_content_editor, horizontal_line_id,
    run_enabled_in_window, sample_text_bounds, send_draft, start_geometry_text, type_ascii,
};
use cucumber::{given, then, when};
use oblikovati_model::sketch::{GeometryTextPosition, uniform_sketch_text_color};

// --- Scenario 08 ---

#[given("the sketch reports 47 dimensions needed")]
fn verify_47_dof(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(47);
}

#[when("the user select Geometry Text and its upper horizontal line")]
fn select_geometry_text_and_horizontal(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
}

#[then("the empty Geometry-Text editor disables OK and Update")]
fn verify_empty_disables_ok_update(world: &mut ApplicationWorld) {
    assert!(current_draft(world).content.is_empty());
    assert!(!run_enabled_in_window(world, "Geometry-Text", "OK"));
    assert!(!run_enabled_in_window(world, "Geometry-Text", "Update"));
}

#[then("Start Angle is unavailable for the selected line")]
fn verify_start_angle_unavailable(world: &mut ApplicationWorld) {
    assert!(!current_draft(world).path_is_arc);
}

#[when("the user focus the editor and enter a then b separately")]
fn enter_a_then_b(world: &mut ApplicationWorld) {
    focus_content_editor(world);
    type_ascii(world, "a");
    assert_eq!(current_draft(world).content, "a");
    type_ascii(world, "b");
    assert_eq!(current_draft(world).content, "ab");
}

#[then("purple glyphs appear below the selected line in RIGHT view")]
fn verify_purple_glyphs_below_line(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert_eq!(text.style.content, "ab");
    assert!(
        uniform_sketch_text_color(
            &text.style.content,
            text.style.formatting_runs.as_deref().unwrap_or_default()
        ) == Some(None),
        "expected inherited purple sketch color"
    );
    let bounds = sample_text_bounds(world, text);
    assert!(
        bounds[3] <= 3.0 + 1e-3,
        "expected glyphs below y=3 horizontal line, got bounds {bounds:?}"
    );
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[when("the user select the second Position option")]
fn select_second_position(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Position 2");
    assert_eq!(current_draft(world).position, GeometryTextPosition::Second);
}

#[then("the applied preview remains unchanged before Update")]
fn verify_preview_unchanged_before_update(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(
        geom.texts()[0].geometry_path.as_ref().unwrap().position,
        GeometryTextPosition::First
    );
}

#[then("the glyphs move above the line")]
fn verify_glyphs_above_line(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert_eq!(
        text.geometry_path.as_ref().unwrap().position,
        GeometryTextPosition::Second
    );
    let bounds = sample_text_bounds(world, text);
    assert!(
        bounds[1] >= 3.0 - 1e-3,
        "expected glyphs above y=3 horizontal line, got bounds {bounds:?}"
    );
}

#[then("the editor content remains ab")]
#[then("the editor still contains ab")]
fn verify_editor_contains_ab(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "ab");
}

// --- Scenario 09 ---

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, applies it with Update, selects the second Position and clicks Update"
)]
fn setup_ab_second_position(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    send_draft(world, draft);
    click_update(world);
    click_dialog_button(world, "Position 2");
    click_update(world);
}

#[given("the line-aligned ab with second Position applied")]
fn verify_ab_second_position(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert_eq!(text.style.content, "ab");
    assert_eq!(
        text.geometry_path.as_ref().unwrap().position,
        GeometryTextPosition::Second
    );
    let bounds = sample_text_bounds(world, text);
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[when("the user select center alignment and click Update")]
fn select_center_and_update(world: &mut ApplicationWorld) {
    let mut draft = current_draft(world);
    apply_alignment_check(&mut draft, "center");
    send_draft(world, draft);
    click_update(world);
}

#[then("the glyph pair moves near the line middle")]
fn verify_glyph_pair_near_middle(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let bounds = sample_text_bounds(world, &text);
    let mid_x = (bounds[0] + bounds[2]) * 0.5;
    assert!(
        (mid_x - 2.0).abs() < 0.5,
        "expected glyphs centered near x=2.0, got mid_x={mid_x} bounds={bounds:?}"
    );
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[when("the user select right alignment and click Update")]
fn select_right_and_update(world: &mut ApplicationWorld) {
    let mut draft = current_draft(world);
    apply_alignment_check(&mut draft, "right");
    send_draft(world, draft);
    click_update(world);
}

#[then("the glyph pair moves toward the opposite endpoint")]
fn verify_glyph_pair_near_right_end(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let bounds = sample_text_bounds(world, &text);
    let prev = OBSERVED_BOUNDS.with(|b| b.borrow().unwrap());
    assert!(
        bounds[2] > prev[2] + 0.5 && bounds[2] <= 4.05,
        "expected glyphs near right end x=4.0, got bounds={bounds:?} prev={prev:?}"
    );
}

// --- Scenario 10 ---

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, selects the second Position and clicks Update with offset 0 and stretch 100"
)]
fn setup_offset0_stretch100(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    draft.position = GeometryTextPosition::Second;
    draft.offset_mm = "0".into();
    draft.stretch_percent = "100".into();
    send_draft(world, draft);
    click_update(world);
}

#[given("line-aligned text at offset 0 and stretch 100")]
fn verify_offset0_stretch100(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let layout = text.geometry_path.as_ref().unwrap();
    assert!((layout.offset_cm).abs() < 1e-6);
    assert!((layout.stretch_percent - 100.0).abs() < 1e-6);
    let bounds = sample_text_bounds(world, &text);
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[when("the user focus offset, select its value, enter 2, press Tab and click Update")]
fn set_offset_2_and_update(world: &mut ApplicationWorld) {
    let mut draft = current_draft(world);
    draft.offset_mm = "2".into();
    send_draft(world, draft);
    click_update(world);
}

#[then("the glyphs move farther above the line without a validation warning")]
fn verify_glyphs_farther_above(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let bounds = sample_text_bounds(world, &text);
    let prev = OBSERVED_BOUNDS.with(|b| b.borrow().unwrap());
    assert!(
        bounds[1] > prev[1] + 0.1,
        "expected offset 2mm to raise glyphs above {prev:?}, got {bounds:?}"
    );
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[when("the user select stretch and enter 5 then 0 separately")]
fn enter_stretch_50(world: &mut ApplicationWorld) {
    let mut draft = current_draft(world);
    draft.stretch_percent = "5".into();
    send_draft(world, draft);
    let mut draft = current_draft(world);
    draft.stretch_percent = "50".into();
    send_draft(world, draft);
}

#[then("stretch displays 50 and the glyph pair narrows")]
fn verify_stretch_50_narrows(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).stretch_percent, "50");
    let text = world.edited_geometry().texts()[0].clone();
    let bounds = sample_text_bounds(world, &text);
    let prev = OBSERVED_BOUNDS.with(|b| b.borrow().unwrap());
    let prev_w = prev[2] - prev[0];
    let after_w = bounds[2] - bounds[0];
    assert!(
        after_w < prev_w * 0.75,
        "expected stretch 50% to narrow glyphs from {prev_w} to {after_w}"
    );
}

// --- Scenario 11 ---

#[given(
    "the user opens Geometry Text on the horizontal line, enters ab, sets offset to 2 mm and stretch to 50, and clicks Update"
)]
fn setup_offset2_stretch50(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    draft.position = GeometryTextPosition::Second;
    draft.offset_mm = "2".into();
    draft.stretch_percent = "50".into();
    send_draft(world, draft);
    click_update(world);
}

#[given("text with offset 2 and stretch 50")]
fn verify_offset2_stretch50(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let layout = text.geometry_path.as_ref().unwrap();
    assert!((layout.offset_cm - 0.2).abs() < 1e-6);
    assert!((layout.stretch_percent - 50.0).abs() < 1e-6);
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(sample_text_bounds(world, &text)));
}

#[when("the user identify and select Fit Text")]
fn select_fit_text(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Fit Text");
}

#[then("manual stretch and alignment become unavailable")]
#[then("manual stretch and alignment remain unavailable")]
fn verify_fit_disables_stretch_and_alignment(world: &mut ApplicationWorld) {
    assert!(current_draft(world).fit_to_path);
    assert!(!run_enabled_in_window(world, "Geometry-Text", "Left"));
    assert!(!run_enabled_in_window(world, "Geometry-Text", "Center"));
    assert!(!run_enabled_in_window(world, "Geometry-Text", "Right"));
}

#[then("the two glyphs spread across the selected line span")]
fn verify_fit_spreads_glyphs(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let bounds = sample_text_bounds(world, &text);
    let span = bounds[2] - bounds[0];
    assert!(
        span > 3.5,
        "expected Fit Text to spread ab across 4.0 span, got span={span} bounds={bounds:?}"
    );
}

#[when("the user accept and double-click the accepted glyph")]
fn accept_and_double_click_glyph(world: &mut ApplicationWorld) {
    click_ok(world);
    world.expect_ready();
    let text = world.edited_geometry().texts()[0].clone();
    double_click_text(world, &text);
}

#[then("Geometry-Text reopens containing ab")]
fn verify_reopened_ab(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "ab");
}

#[then("offset is 2.000 mm with Fit Text selected")]
fn verify_reopened_offset_and_fit(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert_eq!(draft.offset_mm, "2.000");
    assert!(draft.fit_to_path);
}
