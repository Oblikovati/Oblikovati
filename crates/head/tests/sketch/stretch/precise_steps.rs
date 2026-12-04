// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 33-38 (polar, mixed coords, Pin, Auto Fade, Escape).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics, move_pin};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchStretchStage;

const BAR: &str = "Precise Input";
const PIN: &str = "Pin Mini-Toolbar Position";
const FADE: &str = "Auto Fade";

#[given("the user opens Stretch, enables Precise Input and selects the diagonal")]
#[given("the user opens Stretch, enables Precise Input and selects the standalone diagonal")]
fn open_precise_select_diag(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
    h::click_stretch_base_point(world);
}

#[given("the standalone diagonal is selected with Precise Input enabled")]
fn standalone_diag_precise_enabled(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_some());
}

#[given("its lower endpoint is the base")]
#[given("its lower endpoint has been chosen as base")]
fn lower_endpoint_is_base(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    h::click_sketch_point(world, base);
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

fn select_precise_mode(world: &mut ApplicationWorld, mode_label: &str) {
    let btn = world.run_in_window(BAR, "Mode").center();
    world.click(diagnostics::pointer_pixels(btn));
    world.click_text(mode_label);
}

#[when("Distance and X axis angle mode is selected")]
fn select_distance_angle_mode(world: &mut ApplicationWorld) {
    select_precise_mode(world, "Distance and X axis angle");
}

#[when("Distance is replaced with 5")]
fn distance_replaced_5(world: &mut ApplicationWorld) {
    world.click_precise_field("Distance");
    world.type_text("5");
}

#[when("Tab selects Angle and 0 is entered")]
fn tab_angle_0(world: &mut ApplicationWorld) {
    h::press_tab(world);
    world.type_text("0");
}

#[then("a nearby parallel preview is visible")]
fn nearby_parallel_preview(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("Escape exits Stretch")]
fn escape_exits_stretch(world: &mut ApplicationWorld) {
    h::press_escape(world);
    assert!(world.state().sketch_stretch.is_none());
}

#[then("the displaced line remains")]
#[then("the displacement remains")]
fn displaced_line_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[then("the diagonal returns to its original displayed position")]
#[then("the diagonal returns to its baseline displayed position")]
#[then("the diagonal returns to its baseline position")]
#[then("the baseline diagonal position returns")]
fn diagonal_returns_baseline(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after.len(), before.len());
    for (a, b) in after.iter().zip(before.iter()) {
        h::assert_close(a[0], b[0], 0.05, "baseline diag x");
        h::assert_close(a[1], b[1], 0.05, "baseline diag y");
    }
}

#[given("Precise Input is enabled")]
fn precise_input_is_enabled(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[when("X coordinate and X axis angle mode is selected")]
fn select_x_angle_mode(world: &mut ApplicationWorld) {
    select_precise_mode(world, "X coordinate and X axis angle");
}

#[when("5 is entered for X")]
fn enter_5_for_x(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.type_text("5");
}

#[when("Tab then 4 then 5 enter Angle 45")]
fn tab_angle_45(world: &mut ApplicationWorld) {
    h::press_tab(world);
    world.type_text("45");
}

#[then("the diagonal has no clearly visible displacement in this view")]
fn diag_no_clearly_visible_disp(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_stretch.is_some(),
        "expected Stretch to remain open before closing"
    );
    let sketch = h::current_sketch(world);
    let (diag_id, after_pts) = h::find_diagonal(&sketch);
    let before_pts = h::STRETCH_MEM.with(|m| {
        m.borrow()
            .lines_before
            .iter()
            .find(|(id, _)| *id == diag_id)
            .expect("baseline diagonal")
            .1
    });
    for (a, b) in after_pts.iter().zip(before_pts.iter()) {
        let dist = (a[0] - b[0]).hypot(a[1] - b[1]);
        assert!(
            dist < 1.0,
            "expected small displacement (< 1.0 cm) in this view, got {dist:.4} cm"
        );
    }
}

#[then("Stretch closes")]
fn stretch_closes_step(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
}

#[when("Y coordinate and X axis angle mode is selected")]
fn select_y_angle_mode(world: &mut ApplicationWorld) {
    select_precise_mode(world, "Y coordinate and X axis angle");
}

#[when("Y is focused and its complete value selected")]
fn focus_y_select_all(world: &mut ApplicationWorld) {
    world.click_precise_field("Y");
}

#[when("5 then Tab then 4 then 5 enter Y 5 and Angle 45")]
fn enter_y5_angle45(world: &mut ApplicationWorld) {
    world.type_text("5");
    h::press_tab(world);
    world.type_text("45");
}

#[then("Stretch returns to geometry selection with the line visibly up and left")]
fn stretch_returns_up_and_left(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[given("Stretch is at base selection with the precise toolbar visible")]
fn stretch_at_base_toolbar_visible(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::BasePoint
    );
    assert!(diagnostics::window_geometry(BAR).is_some());
}

#[given("neither toolbar preference is checked")]
#[given("Pin Mini-Toolbar Position and Auto Fade are initially unchecked")]
fn neither_toolbar_pref_checked(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
    if world.checked(PIN) {
        world.click_text(PIN);
        move_pin::open_settings(world);
    }
    if world.checked(FADE) {
        world.click_text(FADE);
        move_pin::open_settings(world);
    }
    assert!(!world.checked(PIN));
    assert!(!world.checked(FADE));
}

#[when("Pin Mini-Toolbar Position is clicked and settings reopened")]
fn pin_clicked_settings_reopened(world: &mut ApplicationWorld) {
    world.click_text(PIN);
    move_pin::open_settings(world);
}

#[when("Auto Fade has been restored off and Pin is clicked again")]
fn fade_off_pin_again(world: &mut ApplicationWorld) {
    if world.checked(FADE) {
        world.click_text(FADE);
        move_pin::open_settings(world);
    }
    world.click_text(PIN);
}

#[when("settings is reopened")]
#[when("settings is opened")]
#[when("settings are opened")]
fn open_settings_step(world: &mut ApplicationWorld) {
    let button = world.run_in_window(BAR, "...").center();
    world.hover(diagnostics::pointer_pixels(button));
    move_pin::open_settings(world);
    if !world.frame.runs.iter().any(|r| r.text.contains("PinMini")) {
        move_pin::open_settings(world);
    }
}

#[then("both preferences are unchecked")]
#[then("Pin and Auto Fade are unchecked")]
fn both_prefs_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked(PIN));
    assert!(!world.checked(FADE));
}

#[given("the user opens toolbar settings and enables Pin Mini-Toolbar Position")]
fn open_settings_enable_pin(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
    if !world.checked(PIN) {
        world.click_text(PIN);
    }
    move_pin::open_settings(world);
}

#[given("the toolbar settings menu is open with Pin checked")]
fn settings_open_pin_checked(world: &mut ApplicationWorld) {
    assert!(world.checked(PIN));
}

#[when("Auto Fade is clicked")]
fn auto_fade_clicked(world: &mut ApplicationWorld) {
    world.click_text(FADE);
    world.hover([350, 750]);
    world.pump(Vec::new());
}

#[then("the Y and Angle field strip remains visible after the delay")]
fn field_strip_remains_visible(world: &mut ApplicationWorld) {
    let text = world.window_text(BAR);
    assert!(text.contains('Y') || text.contains('X'), "{text:?}");
}

#[then("the mode selector and lower controls fade")]
fn mode_and_lower_fade(world: &mut ApplicationWorld) {
    let text = world.window_text(BAR);
    assert!(
        !text.contains("Mode") && !text.contains("ResettoOrigin"),
        "{text:?}"
    );
}

#[when("the visible Y input is clicked")]
fn visible_y_clicked(world: &mut ApplicationWorld) {
    let pos = world.precise_field_position("Y");
    world.hover(pos);
    world.click(pos);
}

#[then("Auto Fade is checked")]
fn auto_fade_checked(world: &mut ApplicationWorld) {
    assert!(world.checked(FADE));
}

#[when("Auto Fade is clicked again and settings reopened")]
fn auto_fade_again_reopen(world: &mut ApplicationWorld) {
    world.click_text(FADE);
    move_pin::open_settings(world);
}

#[given("Stretch is at base selection with its toolbar settings menu open")]
fn stretch_base_settings_open(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::BasePoint
    );
    move_pin::open_settings(world);
}

#[given("both toolbar preferences have been restored unchecked")]
fn both_prefs_restored_unchecked(world: &mut ApplicationWorld) {
    if world.checked(PIN) {
        world.click_text(PIN);
        move_pin::open_settings(world);
    }
    if world.checked(FADE) {
        world.click_text(FADE);
        move_pin::open_settings(world);
    }
}

#[then("the settings menu and precise toolbar close")]
fn settings_and_toolbar_close(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BAR).is_none());
}

#[then("Stretch also closes and the application returns to Ready")]
fn stretch_closes_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
}

#[then("no new geometry displacement is accepted")]
fn no_new_displacement(world: &mut ApplicationWorld) {
    diagonal_returns_baseline(world);
}
