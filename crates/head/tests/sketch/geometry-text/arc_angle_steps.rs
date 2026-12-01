// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 20–21: arc Start Angle updates and zero-Stretch validation.
use super::super::super::{ApplicationWorld, diagnostics, x11_input};
use super::helpers::{
    OBSERVED_BOUNDS, click_cancel, click_dialog_button, click_path, click_update, current_draft,
    double_click_text, sample_text_bounds, send_draft, start_geometry_text, type_ascii,
    upper_arc_id,
};
use cucumber::{given, then, when};
use oblikovati_model::sketch::GeometryTextPosition;

// --- Scenario 20 ---

#[given(
    "the user starts Geometry Text on the upper arc, enters a, and clicks Update with Start Angle 0 while leaving the editor open"
)]
fn setup_arc_a_angle0(world: &mut ApplicationWorld) {
    let arc = upper_arc_id(world);
    start_geometry_text(world);
    click_path(world, arc);
    let mut draft = current_draft(world);
    draft.content = "a".into();
    draft.start_angle_degrees = "0".into();
    send_draft(world, draft);
    click_update(world);
}

#[given("a follows the upper arc at Start Angle zero")]
fn verify_a_at_angle0(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    assert_eq!(text.style.content, "a");
    let layout = text.geometry_path.as_ref().unwrap();
    assert!(layout.start_angle_rad.abs() < 1e-6);
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(sample_text_bounds(world, &text)));
}

#[when("the user replace Start Angle with 30 using separate digit keys")]
fn replace_start_angle_30(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Geometry-Text", "StartAngle").clone();
    let pos = diagnostics::pointer_pixels([label.minimum[0] - 40.0, label.center()[1]]);
    x11_input::focus_window();
    x11_input::click(pos);
    world.pump(Vec::new());
    x11_input::press_control_a();
    world.pump(Vec::new());
    type_ascii(world, "3");
    type_ascii(world, "0");
    assert_eq!(current_draft(world).start_angle_degrees, "30");
}

#[then("the canvas remains at its previous placement")]
fn verify_canvas_still_angle0(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert!(text.geometry_path.as_ref().unwrap().start_angle_rad.abs() < 1e-6);
}

#[then("a moves along the arc toward its top")]
fn verify_a_moved_toward_top(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let bounds = sample_text_bounds(world, &text);
    let prev = OBSERVED_BOUNDS.with(|b| b.borrow().unwrap());
    let prev_mid_y = (prev[1] + prev[3]) * 0.5;
    let after_mid_y = (bounds[1] + bounds[3]) * 0.5;
    assert!(
        after_mid_y > prev_mid_y + 0.2,
        "expected Start Angle 30° to move glyph toward arc top: prev_y={prev_mid_y} after_y={after_mid_y}"
    );
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[when("the user select second Position and click Update")]
fn select_second_position_and_update(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Position 2");
    click_update(world);
}

#[then("the glyph appears inside the arc with changed orientation")]
fn verify_glyph_inside_arc(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    assert_eq!(
        text.geometry_path.as_ref().unwrap().position,
        GeometryTextPosition::Second
    );
    let bounds = sample_text_bounds(world, &text);
    let mid_x = (bounds[0] + bounds[2]) * 0.5;
    let mid_y = (bounds[1] + bounds[3]) * 0.5;
    // Upper arc center is (2, 5), radius 2. Inside means distance from (2, 5) < 2.0.
    let dist = (mid_x - 2.0).hypot(mid_y - 5.0);
    assert!(
        dist < 2.0,
        "expected glyph inside radius-2 arc centered at (2,5), got dist={dist} bounds={bounds:?}"
    );
}

// --- Scenario 21 ---

#[given(
    "the user starts Geometry Text on the upper arc, enters a, sets Start Angle to 30, leaves Stretch at 100, and clicks Update"
)]
fn setup_arc_angle30_stretch100_pos2(world: &mut ApplicationWorld) {
    let arc = upper_arc_id(world);
    start_geometry_text(world);
    click_path(world, arc);
    let mut draft = current_draft(world);
    draft.content = "a".into();
    draft.start_angle_degrees = "30".into();
    draft.stretch_percent = "100".into();
    draft.position = GeometryTextPosition::Second;
    send_draft(world, draft);
    click_update(world);
}

#[given("the arc text is applied with angle 30 and Stretch 100")]
fn verify_arc_angle30_stretch100(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    let layout = text.geometry_path.as_ref().unwrap();
    assert!((layout.start_angle_rad.to_degrees() - 30.0).abs() < 1e-4);
    assert!((layout.stretch_percent - 100.0).abs() < 1e-4);
}

#[when("the user replace Stretch with zero and press Tab")]
fn replace_stretch_with_zero_and_tab(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Geometry-Text", "Stretch").clone();
    let pos = diagnostics::pointer_pixels([label.minimum[0] - 40.0, label.center()[1]]);
    x11_input::focus_window();
    x11_input::click(pos);
    world.pump(Vec::new());
    x11_input::press_control_a();
    world.pump(Vec::new());
    type_ascii(world, "0");
    x11_input::press_keysym(0xff09); // Tab
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a warning states that the expression evaluates out of the expected range")]
fn verify_stretch_warning_modal(world: &mut ApplicationWorld) {
    world.expect_text("The expression evaluates out of the expected range.");
}

#[when("the user acknowledge the warning and correct the selected zero to 1")]
fn acknowledge_stretch_warning_and_type_1(world: &mut ApplicationWorld) {
    x11_input::press_keysym(0xff0d); // Return
    world.pump(Vec::new());
    world.pump(Vec::new());
    type_ascii(world, "1");
}

#[when("the user Cancel without Update")]
fn cancel_without_update(world: &mut ApplicationWorld) {
    click_cancel(world);
}

#[when("the user reopen the arc text")]
fn reopen_arc_text(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    double_click_text(world, &text);
}

#[then("Start Angle displays 30.00 degrees and Stretch displays 100")]
fn verify_reopened_angle30_stretch100(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert_eq!(draft.start_angle_degrees, "30.00");
    assert_eq!(draft.stretch_percent, "100");
}

#[then("the second Position remains selected")]
fn verify_second_position_remains(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).position, GeometryTextPosition::Second);
}
