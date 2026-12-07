// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `copy-18` through `copy-22` (polar/mixed precise modes, Pin, Auto Fade, Settings Close).
use super::{ApplicationWorld, copy_helpers as h, diagnostics, move_pin};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCopyStage;
use oblikovati_viewport::ViewportPhysicalKey;

const BAR: &str = "Precise Input";
const PIN: &str = "Pin Mini-Toolbar Position";
const FADE: &str = "Auto Fade";

// copy-18
#[when("Distance and X axis angle is selected with the source center as base")]
fn select_distance_angle_and_base(world: &mut ApplicationWorld) {
    h::choose_precise_mode(world, "Distance and X axis angle");
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(center);
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
}

#[when("distance 20 and angle 90 are entered and accepted with Return")]
fn enter_distance_20_angle_90(world: &mut ApplicationWorld) {
    h::enter_precise_pair(world, "Distance", "20", "90");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("the source and copy to its left remain visible")]
fn source_and_left_copy_visible(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.ellipses().len(), 2);
    let c0 = geometry
        .point(geometry.ellipses()[0].center())
        .expect("c0")
        .position;
    let c1 = geometry
        .point(geometry.ellipses()[1].center())
        .expect("c1")
        .position;
    assert!(
        (c1[0] - c0[0]).abs() < 1e-5 && (c1[1] - c0[1] - 2.0).abs() < 1e-5,
        "expected +20mm Y (screen left in RIGHT view), got {c0:?} -> {c1:?}"
    );
}

// copy-19
#[when("X coordinate and X axis angle is selected")]
fn select_x_angle_mode(world: &mut ApplicationWorld) {
    h::choose_precise_mode(world, "X coordinate and X axis angle");
}

#[when("X 5 and angle 45 are accepted from the source-center base")]
fn accept_x5_angle45(world: &mut ApplicationWorld) {
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(center);
    h::enter_precise_pair(world, "X", "5", "45");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("Return leaves Copy active for another endpoint")]
#[then("Return accepts without a question or error and keeps endpoint selection active")]
fn return_keeps_copy_active(world: &mut ApplicationWorld) {
    let status = world.state().sketch_copy.expect("Copy still active");
    assert_eq!(status.stage, GuiSketchCopyStage::Target);
    world.expect_status("Copy: Select end point");
}

#[then("a copy remains above and left of the source")]
#[then("the source and a nearby copy above and left remain")]
fn copy_above_and_left_of_source(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.ellipses().len(), 2);
    let c0 = geometry
        .point(geometry.ellipses()[0].center())
        .expect("c0")
        .position;
    let c1 = geometry
        .point(geometry.ellipses()[1].center())
        .expect("c1")
        .position;
    assert!(
        (c1[0] - c0[0] - 0.5).abs() < 1e-5 && (c1[1] - c0[1] - 0.5).abs() < 1e-5,
        "expected (+5mm, +5mm), got {c0:?} -> {c1:?}"
    );
}

// copy-20
#[when("Y 5 and angle 45 are entered from the source-center base")]
fn enter_y5_angle45(world: &mut ApplicationWorld) {
    let (center, _) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(center);
    h::enter_precise_pair(world, "Y", "5", "45");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

// copy-21
#[given("the selected ellipse at Copy base-point selection with the precise toolbar visible")]
fn copy_base_with_precise_visible(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, true, true);
    let (_, edge) = h::ellipse_center_and_edge(world, 0);
    world.sketch_click(edge);
    h::choose_precise_mode(world, "X and Y coordinate");
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[when("Pin is enabled and Settings is reopened")]
fn enable_pin_and_reopen_settings(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
    if !world.checked(PIN) {
        world.click_text(PIN);
    } else {
        world.escape();
    }
    move_pin::open_settings(world);
}

#[then("Pin has a checkmark")]
fn pin_has_checkmark(world: &mut ApplicationWorld) {
    assert!(world.checked(PIN));
}

#[when("Auto Fade is enabled")]
fn enable_auto_fade(world: &mut ApplicationWorld) {
    if !world.checked(FADE) {
        world.click_text(FADE);
    }
    world.hover([350, 750]);
    world.pump(Vec::new());
}

#[then("the mode selector and lower row hide while numeric fields remain visible")]
fn mode_and_lower_row_hidden(world: &mut ApplicationWorld) {
    let text = world.window_text(BAR);
    assert!(
        !text.contains("Mode") && !text.contains("ResettoOrigin"),
        "{text:?}"
    );
    assert!(text.contains('X') && text.contains('Y'), "{text:?}");
}

#[when("the numeric Y field is hovered")]
fn hover_numeric_y(world: &mut ApplicationWorld) {
    let position = world.precise_field_position("Y");
    world.hover(position);
}

#[then("the full toolbar returns")]
fn full_toolbar_returns(world: &mut ApplicationWorld) {
    let text = world.window_text(BAR);
    assert!(
        text.contains("Mode") && text.contains("ResettoOrigin"),
        "{text:?}"
    );
}

#[then("Settings shows Pin and Auto Fade checked")]
fn settings_shows_pin_and_auto_fade(world: &mut ApplicationWorld) {
    let button = world.run_in_window(BAR, "...").center();
    world.hover(diagnostics::pointer_pixels(button));
    move_pin::open_settings(world);
    assert!(world.checked(PIN));
    assert!(world.checked(FADE));
}

// copy-22
#[given("the user opens Copy at base-point selection, enables precise input, Pin and Auto Fade")]
fn setup_copy_with_pin_and_auto_fade(world: &mut ApplicationWorld) {
    copy_base_with_precise_visible(world);
    enable_pin_and_reopen_settings(world);
    enable_auto_fade(world);
    hover_numeric_y(world);
}

#[when("Auto Fade and Pin are disabled with intervening menu inspections")]
fn disable_auto_fade_and_pin(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
    if world.checked(FADE) {
        world.click_text(FADE);
    }
    move_pin::open_settings(world);
    assert!(!world.checked(FADE));
    if world.checked(PIN) {
        world.click_text(PIN);
    }
    move_pin::open_settings(world);
}

#[when("Close is selected in Settings")]
fn select_close_in_settings(world: &mut ApplicationWorld) {
    world.click_text("Close");
}

#[then("the toolbar and triad disappear while the Copy dialog remains open")]
fn toolbar_and_triad_disappear_copy_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_none());
    assert!(world.state().sketch_copy.is_some());
    assert!(diagnostics::window_geometry("Copy").is_some());
}

#[then("Precise Input is unchecked")]
fn copy_precise_input_unchecked(world: &mut ApplicationWorld) {
    let run = world.run_in_window("Copy", "PreciseInput");
    assert!(
        !world.checked_run(run),
        "Copy Precise Input should be unchecked"
    );
}

#[then("Copy closes without adding an ellipse")]
fn copy_closes_without_ellipse(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
}
