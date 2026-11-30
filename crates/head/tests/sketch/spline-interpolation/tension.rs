// SPDX-License-Identifier: GPL-2.0-only
//! Spline Tension dialog, slider preview, Default, Close X, Escape, and Undo/Redo steps.
use super::*;
use cucumber::{given, then, when};

fn open_tension_for_spline(world: &mut ApplicationWorld, spline: &SketchSpline2D) {
    let px = spline_curve_pixel(world, spline);
    syn_right_click(world, px);
    click_run(world, "Spline Tension");
}

fn slider_track_bounds(world: &ApplicationWorld) -> ([i32; 2], [i32; 2]) {
    let left_label = world.run("0");
    let right_label = world.run("100");
    let y = left_label.center()[1];
    let left = diagnostics::pointer_pixels([left_label.maximum[0] + 10.0, y]);
    let right = diagnostics::pointer_pixels([right_label.minimum[0] - 10.0, y]);
    (left, right)
}

fn drag_tension_to_fraction(world: &mut ApplicationWorld, fraction: f32) {
    let (left, right) = slider_track_bounds(world);
    let target_x = left[0] + ((right[0] - left[0]) as f32 * fraction) as i32;
    let target = [target_x, left[1]];
    syn_drag(world, left, target);
    world.pump(Vec::new());
}

#[when("the user opens Spline Tension")]
#[when("the user reopens Spline Tension")]
fn open_or_reopen_tension(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    open_tension_for_spline(world, &spline);
}

#[given("the user selects the closed spline and opens Spline Tension")]
#[given("the user selects the open spline and opens Spline Tension")]
fn select_spline_and_open_tension(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_click(world, px);
    open_tension_for_spline(world, &spline);
}

#[given(
    "the user opens Spline Tension, drags its thumb to midtrack and accepts with the green check"
)]
fn accept_midtrack_tension(world: &mut ApplicationWorld) {
    open_or_reopen_tension(world);
    drag_tension_to_fraction(world, 0.5);
    click_run(world, "OK");
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension and drags the thumb to the right end without accepting"
)]
fn accept_midtrack_then_preview_right(world: &mut ApplicationWorld) {
    accept_midtrack_tension(world);
    open_or_reopen_tension(world);
    drag_tension_to_fraction(world, 1.0);
}

#[given(
    "the user accepts midtrack tension, reopens Spline Tension, previews the right-end setting and cancels that preview"
)]
fn accept_midtrack_preview_right_and_cancel(world: &mut ApplicationWorld) {
    accept_midtrack_then_preview_right(world);
    syn_escape(world);
}

#[given("the thumb is at the left end")]
#[given("the open spline has its tension thumb at the left end")]
#[then("the thumb is at the left end in this fixture")]
#[then("its initial thumb is at the left end rather than midtrack")]
fn thumb_at_left_end(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert_eq!(view.preview, 0);
}

#[given("the midrange tension was accepted with the green check")]
#[given("the accepted tension is at midrange")]
#[given("the midrange tension was accepted")]
fn midrange_tension_accepted(world: &mut ApplicationWorld) {
    let t = first_spline(world).tension();
    assert!((35..=65).contains(&t), "expected midrange tension, got {t}");
}

#[given("the open dialog previews right-end tension")]
fn dialog_previews_right_end(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert!(
        view.preview >= 85,
        "expected right-end preview, got {}",
        view.preview
    );
}

#[given("the later right-end preview was canceled")]
fn right_end_preview_canceled(world: &mut ApplicationWorld) {
    assert!(world.state().spline_tension.is_none());
}

#[then("a separate dialog shows a slider labeled 0 through 100")]
fn separate_tension_dialog(world: &mut ApplicationWorld) {
    world.expect_text("Spline Tension");
    world.expect_text("0");
    world.expect_text("100");
}

#[then("green check, Default and close controls are visible")]
fn tension_controls_visible(world: &mut ApplicationWorld) {
    world.expect_text("OK");
    world.expect_text("Default");
}

#[when("the user clicks the slider track near its left end")]
fn click_slider_near_left(world: &mut ApplicationWorld) {
    drag_tension_to_fraction(world, 0.2);
}

#[then("the thumb advances a short distance and a green changed-curve preview appears")]
fn thumb_advances_and_preview(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert!(view.preview > 0 && view.preview < 50);
}

#[when("the user presses Escape and reopen Spline Tension")]
fn escape_and_reopen_tension(world: &mut ApplicationWorld) {
    syn_escape(world);
    open_or_reopen_tension(world);
}

#[then("the original curve shape and left-end thumb position return")]
#[then("the earlier curve shape and left-end thumb return")]
fn original_shape_left_end_thumb(world: &mut ApplicationWorld) {
    assert_eq!(first_spline(world).tension(), 0);
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert_eq!(view.preview, 0);
}

#[when("the user drags the thumb approximately to midtrack")]
#[when("the user drags its tension thumb to midtrack")]
fn drag_thumb_midtrack(world: &mut ApplicationWorld) {
    drag_tension_to_fraction(world, 0.5);
}

#[then("a changed green curve preview appears")]
#[then("a green changed preview appears beside the blue original")]
fn green_curve_preview_appears(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert!((35..=65).contains(&view.preview));
}

#[then("the dialog closes and the changed shape remains selected")]
fn dialog_closes_changed_selected(world: &mut ApplicationWorld) {
    assert!(world.state().spline_tension.is_none());
    let t = first_spline(world).tension();
    assert!((35..=65).contains(&t));
    assert!(!world.state().sketch_selection.entities.is_empty());
}

#[then("its thumb remains at midtrack")]
#[then("its thumb is at midtrack again")]
#[then("the accepted curve shape and midtrack thumb return")]
fn thumb_at_midtrack(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert!((35..=65).contains(&view.preview));
}

#[when("the user clicks Default")]
fn click_default_tension(world: &mut ApplicationWorld) {
    click_run(world, "Default");
}

#[then("the thumb does not visibly move")]
#[then("the thumb remains at midtrack and the preview remains visible")]
fn thumb_stays_midtrack(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert!((35..=65).contains(&view.preview));
}

#[when("the user drags the thumb to the right end and click Default again")]
fn drag_right_and_click_default(world: &mut ApplicationWorld) {
    drag_tension_to_fraction(world, 1.0);
    click_run(world, "Default");
}

#[then("the thumb remains at the right end")]
fn thumb_at_right_end(world: &mut ApplicationWorld) {
    let view = world
        .state()
        .spline_tension
        .expect("expected Spline Tension dialog");
    assert!(view.preview >= 85);
}

#[when("the user clicks the dialog X")]
fn click_tension_dialog_x(world: &mut ApplicationWorld) {
    let (pos, size) =
        diagnostics::window_geometry("Spline Tension").expect("expected Spline Tension window");
    let close_btn = diagnostics::pointer_pixels([pos[0] + size[0] - 10.0, pos[1] + 10.0]);
    syn_click(world, close_btn);
    world.pump(Vec::new());
}

#[then("the dialog closes and the accepted curve shape returns")]
fn dialog_closes_accepted_returns(world: &mut ApplicationWorld) {
    assert!(world.state().spline_tension.is_none());
    let t = first_spline(world).tension();
    assert!((35..=65).contains(&t));
}

#[then("the dialog closes and Ready returns")]
#[then("the unchanged tension dialog closes")]
fn dialog_closes_ready(world: &mut ApplicationWorld) {
    assert!(world.state().spline_tension.is_none());
    assert!(world.state().sketch_polygon.is_none());
    world.expect_ready();
}

#[when("the user presses Ctrl+Z and reopen Spline Tension")]
fn undo_and_reopen_tension(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    open_or_reopen_tension(world);
}

#[when("the user presses Escape and Ctrl+Y")]
fn escape_and_redo(world: &mut ApplicationWorld) {
    syn_escape(world);
    world.redo();
    world.pump(Vec::new());
}

#[when("the user accepts with the green check")]
fn accept_with_green_check(world: &mut ApplicationWorld) {
    if super::super::assembly_constraint_dialog::handle_accept_green_check(world) {
        return;
    }
    click_run(world, "OK");
}

#[when("the user creates and accepts a separate spline through (60, 0), (80, 10) and (100, 0) mm")]
fn create_second_spline_60_80_100(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
    for mm in [[60., 0.], [80., 10.], [100., 0.]] {
        let p = mm_pixel(world, mm);
        syn_click(world, p);
    }
    click_run(world, "OK");
}

#[when("the user opens Spline Tension for that new spline")]
fn open_tension_for_new_spline(world: &mut ApplicationWorld) {
    let spline = last_spline(world);
    open_tension_for_spline(world, &spline);
}
