// SPDX-License-Identifier: GPL-2.0-only
//! Curvature display and Curvature Settings steps for `features/sketch/bridge-curve`.
use super::super::super::{ApplicationWorld, diagnostics, world::CurvatureObservation};
use super::{bridge_spline_mid_world, spline_count, syn_right_click};
use cucumber::{given, then, when};
use oblikovati_gui::GuiCurvatureSettings;
use oblikovati_viewport::ViewportSketchCurvature;

const WINDOW: &str = "Curvature Settings";

fn current_comb(world: &mut ApplicationWorld) -> Option<ViewportSketchCurvature> {
    let scene = world.app().window.native.sketch_scene_status().unwrap();
    scene
        .sketches
        .iter()
        .flat_map(|sketch| &sketch.curvature)
        .next()
        .copied()
}

fn open_bridge_context_menu(world: &mut ApplicationWorld) {
    let mid = bridge_spline_mid_world(world);
    let px = world.sketch_pixel_of(mid);
    syn_right_click(world, px);
    if !world.shows("Display Curvature") {
        syn_right_click(world, px);
    }
    world.run("Display Curvature");
}

fn settings(world: &mut ApplicationWorld) -> GuiCurvatureSettings {
    world
        .state()
        .curvature_settings
        .expect("expected active Curvature Settings state")
}

fn slider_track_point(world: &mut ApplicationWorld, index: usize, fraction: f32) -> [i32; 2] {
    let minima: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "Minimum")
        .collect();
    let maxima: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "Maximum")
        .collect();
    assert_eq!((minima.len(), maxima.len()), (2, 2));
    let low = minima[index].maximum[0] + 12.0;
    let high = maxima[index].minimum[0] - 12.0;
    let y = minima[index].center()[1];
    diagnostics::pointer_pixels([low + (high - low) * fraction, y])
}

#[given(
    "the user enables Display Curvature, previews changes to both sliders and cancels the settings"
)]
fn enable_preview_and_cancel_both(world: &mut ApplicationWorld) {
    open_bridge_context_menu(world);
    world.click_text("Display Curvature");
    world.pump(Vec::new());
    open_bridge_context_menu(world);
    world.click_text("Setup Curvature Display");
    world.pump(Vec::new());
    let initial = settings(world);
    let comb = current_comb(world).expect("expected initial comb");
    world.curvature_initial = Some(CurvatureObservation {
        sliders: initial.preview,
        comb,
    });
    let upper = slider_track_point(world, 0, 0.72);
    world.click(upper);
    world.pump(Vec::new());
    let lower = slider_track_point(world, 1, 0.72);
    world.click(lower);
    world.pump(Vec::new());
    let cancel = diagnostics::pointer_pixels(world.run_in_window(WINDOW, "Cancel").center());
    world.click(cancel);
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(WINDOW).is_none());
}

#[when("the user open its context menu and select Display Curvature")]
fn open_menu_select_display_curvature(world: &mut ApplicationWorld) {
    open_bridge_context_menu(world);
    assert!(!world.checked("Display Curvature"));
    world.click_text("Display Curvature");
    world.pump(Vec::new());
}

#[when("the user reopen its context menu")]
fn reopen_bridge_context_menu(world: &mut ApplicationWorld) {
    open_bridge_context_menu(world);
}

#[when("the user click the recorded upper and lower slider tracks separately")]
fn click_both_slider_tracks(world: &mut ApplicationWorld) {
    let initial = settings(world);
    let comb = current_comb(world).expect("expected comb before slider click");
    world.curvature_initial = Some(CurvatureObservation {
        sliders: initial.preview,
        comb,
    });
    let upper = slider_track_point(world, 0, 0.72);
    world.click(upper);
    world.pump(Vec::new());
    let lower = slider_track_point(world, 1, 0.72);
    world.click(lower);
    world.pump(Vec::new());
}

#[when("the user cancel")]
fn cancel_curvature_settings(world: &mut ApplicationWorld) {
    let win = if world.state().sketch_circular_pattern.is_some() {
        "Circular Pattern###sketch-circular-pattern"
    } else if diagnostics::window_geometry("Dimension Properties").is_some() {
        "Dimension Properties"
    } else {
        WINDOW
    };
    let cancel = diagnostics::pointer_pixels(world.run_in_window(win, "Cancel").center());
    world.click(cancel);
    world.pump(Vec::new());
}

#[when("the user cancel this unchanged inspection and uncheck Display Curvature")]
fn cancel_unchanged_and_uncheck(world: &mut ApplicationWorld) {
    cancel_curvature_settings(world);
    assert!(diagnostics::window_geometry(WINDOW).is_none());
    open_bridge_context_menu(world);
    assert!(world.checked("Display Curvature"));
    world.click_text("Display Curvature");
    world.pump(Vec::new());
}

#[then("green display lines appear")]
fn green_display_lines_appear(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        current_comb(world).is_some(),
        "expected curvature comb to be active"
    );
}

#[then("Display Curvature is checked and Setup Curvature Display is available")]
fn display_checked_and_setup_available(world: &mut ApplicationWorld) {
    assert!(world.checked("Display Curvature"));
    world.run("Setup Curvature Display");
}

#[then("a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders")]
fn separate_dialog_shows_two_sliders(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(WINDOW).is_some());
    let text = world.window_text(WINDOW);
    assert_eq!(text.matches("Minimum").count(), 2, "window text {text:?}");
    assert_eq!(text.matches("Maximum").count(), 2, "window text {text:?}");
}

#[then("OK, Cancel, and Apply controls are visible")]
fn ok_cancel_apply_visible(world: &mut ApplicationWorld) {
    world.run_in_window(WINDOW, "OK");
    world.run_in_window(WINDOW, "Cancel");
    world.run_in_window(WINDOW, "Apply");
}

#[then("each thumb moves and the green display changes before Apply")]
fn thumbs_moved_and_comb_changed(world: &mut ApplicationWorld) {
    let initial = world
        .curvature_initial
        .expect("expected initial observation");
    let current = settings(world);
    assert_ne!(current.preview.density, initial.sliders.density);
    assert_ne!(current.preview.scale, initial.sliders.scale);
    let comb = current_comb(world).expect("expected live preview comb");
    assert_ne!(comb.intervals, initial.comb.intervals);
    assert!((comb.envelope_ratio - initial.comb.envelope_ratio).abs() > 1e-6);
}

#[then("the dialog closes and the expanded display extent recedes")]
fn dialog_closes_and_extent_recedes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(WINDOW).is_none());
    let initial = world
        .curvature_initial
        .expect("expected initial observation");
    let comb = current_comb(world).expect("expected restored comb");
    assert_eq!(comb.intervals, initial.comb.intervals);
    assert!((comb.envelope_ratio - initial.comb.envelope_ratio).abs() < 1e-6);
}

#[then("both thumbs match their initial near-minimum positions")]
fn thumbs_match_initial(world: &mut ApplicationWorld) {
    let initial = world
        .curvature_initial
        .expect("expected initial observation");
    let current = settings(world);
    assert_eq!(current.preview, initial.sliders);
}

#[then("OK and Apply are disabled until a change is made")]
fn ok_and_apply_disabled(world: &mut ApplicationWorld) {
    let current = settings(world);
    assert_eq!(current.applied, current.preview);
    assert!(world.run_in_window(WINDOW, "OK").alpha < u8::MAX);
    assert!(world.run_in_window(WINDOW, "Apply").alpha < u8::MAX);
}

#[then("the extra green display lines disappear and the bridge remains")]
fn comb_disappears_bridge_remains(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(current_comb(world).is_none());
    assert!(spline_count(world) >= 1);
}
