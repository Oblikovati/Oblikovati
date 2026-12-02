// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Line (`sketch3d/line`).
#[path = "cross_sketch_and_junctions.rs"]
mod cross_sketch_and_junctions;
#[path = "helpers.rs"]
mod helpers;
#[path = "numeric_and_context.rs"]
mod numeric_and_context;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates and enters an empty 3D Sketch1 in Front view")]
fn create_empty_3d_sketch_front(world: &mut ApplicationWorld) {
    create_and_enter_empty_3d_sketch(world, true);
}

#[given("the user creates and enters an empty 3D Sketch1")]
fn create_empty_3d_sketch(world: &mut ApplicationWorld) {
    create_and_enter_empty_3d_sketch(world, false);
}

#[given("the user creates two connected 3D line segments and exits Line")]
fn create_two_connected_and_exit(world: &mut ApplicationWorld) {
    create_two_connected_segments_and_exit(world);
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[given("the user creates one 3D line segment, exits Line and clears its selection")]
fn create_one_and_clear(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [-2.0, 0.0, 0.0]);
    click_model_point(world, [2.0, 0.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
}

#[given(
    "the user creates two connected 3D line segments, exits Line, selects one segment and moves the pointer away"
)]
#[given("the user creates two connected 3D line segments, exits Line and selects one segment")]
fn create_two_and_select_one(world: &mut ApplicationWorld) {
    create_two_connected_segments_and_exit(world);
    click_model_point(world, [-1.0, 0.0, 0.0]);
    let st = spatial_line_state(world);
    assert!(st.selected_line.is_some(), "expected segment selected");
    let away = project_model_pixel(world, [0.0, 4.0, 0.0]);
    world.hover(away);
    world.pump(Vec::new());
}

#[given("the user starts Line and the initial triad and guide orientation is visible")]
fn start_line_initial_triad(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    let st = spatial_line_state(world);
    assert!(st.active, "expected Line active");
    assert_eq!(st.plane_index, 0);
}

#[given("Line is active")]
fn line_is_active(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    assert!(spatial_line_state(world).active);
    let count = active_spatial_sketch(world).lines().len();
    world.observed_counts = vec![count];
}

#[given("the user starts Line")]
#[when("the user starts Line")]
#[when("the user clicks Line in the 3D Sketch ribbon's Draw panel")]
fn click_line_in_draw_panel(world: &mut ApplicationWorld) {
    let count = active_spatial_sketch(world).lines().len();
    world.observed_counts = vec![count];
    click_3d_line_button(world);
    assert!(spatial_line_state(world).active);
}

#[given("the user starts Line and selects a first point")]
fn start_line_and_select_first(world: &mut ApplicationWorld) {
    click_line_in_draw_panel(world);
    click_model_point(world, [-1.5, 0.0, 0.0]);
    assert!(spatial_line_state(world).first_point.is_some());
}

#[given("the user starts Line with Ortho guides visible")]
fn start_line_ortho_visible(world: &mut ApplicationWorld) {
    click_line_in_draw_panel(world);
    if !spatial_line_state(world).ortho_guides {
        dispatch_spatial(world, GuiSpatialSketchAction::ToggleOrthoMode);
    }
    assert!(spatial_line_state(world).ortho_guides);
}

#[given(expr = "the user starts Line and sets Ortho Mode guide lines to {word}")]
fn start_line_set_ortho(world: &mut ApplicationWorld, visibility: String) {
    click_line_in_draw_panel(world);
    let want_visible = visibility == "visible";
    if spatial_line_state(world).ortho_guides != want_visible {
        dispatch_spatial(world, GuiSpatialSketchAction::ToggleOrthoMode);
    }
    assert_eq!(spatial_line_state(world).ortho_guides, want_visible);
}

#[when("the user presses Escape before clicking a first point")]
#[when("the user presses Escape before choosing a second point")]
fn press_escape_spatial(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
}

#[when("the user presses Shift+Space")]
#[when("the user presses Shift+Space again")]
fn press_shift_space(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Space, false, true);
}

#[when("the user presses Shift+Space twice more")]
fn press_shift_space_twice(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Space, false, true);
    press_key(world, ViewportPhysicalKey::Space, false, true);
}

#[when("the user presses Ctrl+R")]
#[when("the user presses Ctrl+R again")]
fn press_ctrl_r(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::R, true, false);
}

#[when("the user clicks a first point in the viewport")]
fn click_first_point(world: &mut ApplicationWorld) {
    if spatial_line_state(world).arc_mode.is_some() {
        click_model_point(world, [1.0, 0.0, 0.0]);
        assert_eq!(spatial_line_state(world).arc_stage, 1);
        return;
    }
    click_model_point(world, [-2.0, 0.0, 0.0]);
    assert!(spatial_line_state(world).first_point.is_some());
}

#[when("the user clicks a second point")]
#[when("the user clicks a distinct second point")]
#[when("the user clicks a distinct second location")]
fn click_second_point(world: &mut ApplicationWorld) {
    click_model_point(world, [2.0, 0.5, 0.0]);
}

#[when("the user clicks a third point")]
fn click_third_point(world: &mut ApplicationWorld) {
    click_model_point(world, [3.0, 2.0, 0.0]);
}

#[then("a 3D coordinate triad appears in the viewport")]
#[then("translucent plane markers appear around the triad")]
#[then("the 3D coordinate triad and translucent plane markers appear in the viewport")]
fn triad_and_planes_visible(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(st.active || st.arc_mode.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.len() >= 3, "expected 3D coordinate triad axes");
    assert!(
        overlay.planes.len() >= 3,
        "expected translucent plane markers"
    );
}

#[then("no dynamic length input is visible before a point is clicked")]
fn no_dynamic_input_before_first_point(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(st.first_point.is_none());
    assert!(!st.dynamic_input_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_none());
}

#[then("the coordinate triad and plane markers disappear")]
#[then("the triad and plane markers disappear")]
fn triad_and_planes_gone(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).active);
}

#[then("the 3D sketch remains active")]
fn spatial_sketch_remains_active(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[then("the status bar returns to Ready")]
#[then("the status returns to Ready")]
fn status_returns_ready(world: &mut ApplicationWorld) {
    assert!(
        world.window_text("##status-bar").contains("Ready"),
        "expected Ready in status bar, saw {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the existing sketch geometry remains visible")]
#[then("the existing sketch segments remain visible")]
fn existing_geometry_visible(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        assert!(!world.edited_geometry().equation_curves().is_empty());
        return;
    }
    assert!(!active_spatial_sketch(world).lines().is_empty());
}

#[then("no new straight segment is added")]
#[then("no additional straight segment is accepted")]
#[then("no additional line is accepted")]
fn no_new_segment_added(world: &mut ApplicationWorld) {
    let before = world.observed_counts.first().copied().unwrap_or(0);
    assert_eq!(active_spatial_sketch(world).lines().len(), before);
}

#[then("the guide orientation changes")]
fn guide_orientation_changed(world: &mut ApplicationWorld) {
    assert_eq!(spatial_line_state(world).plane_index, 1);
}

#[then("one translucent plane marker changes to amber")]
fn plane_marker_amber(world: &mut ApplicationWorld) {
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .planes
            .iter()
            .any(|p| p.fill.r > 0.8 && p.fill.g > 0.5 && p.fill.b < 0.3),
        "expected an amber plane marker"
    );
}

#[then("the guide orientation changes to another configuration")]
fn guide_orientation_second_config(world: &mut ApplicationWorld) {
    assert_eq!(spatial_line_state(world).plane_index, 2);
}

#[then("the initial guide orientation and plane-marker appearance return")]
fn guide_orientation_returned(world: &mut ApplicationWorld) {
    assert_eq!(spatial_line_state(world).plane_index, 0);
}

#[then("a dynamic length input is visible")]
#[then("the dynamic length input is displayed")]
fn dynamic_length_input_visible(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).dynamic_input_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_some());
}

#[then("the status hint includes Ctrl+R for Ortho Mode and Shift+Space to switch sketch plane")]
fn status_hint_shortcuts(world: &mut ApplicationWorld) {
    let bar = world.window_text("##status-bar");
    assert!(bar.contains("Ctrl+R"), "expected Ctrl+R hint, saw {bar:?}");
    assert!(
        bar.contains("Shift+Space"),
        "expected Shift+Space hint, saw {bar:?}"
    );
}

#[then("a straight segment remains visible in the sketch")]
#[then("an accepted straight segment remains visible in the sketch")]
#[then("a straight segment is accepted in the sketch")]
#[then("a straight segment is created")]
fn straight_segment_visible(world: &mut ApplicationWorld) {
    assert!(!active_spatial_sketch(world).lines().is_empty());
}

#[then("Line remains active for another placement")]
#[then("Line remains active for another segment")]
fn line_remains_active(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).active);
}

#[then("Line ends and the status returns to Ready")]
fn line_ends_status_ready(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).active);
    status_returns_ready(world);
}

#[then("Line ends and the accepted segment remains visible")]
fn line_ends_segment_visible(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).active);
    assert!(!active_spatial_sketch(world).lines().is_empty());
}

#[then("the Line command ends")]
fn line_command_ends(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).active);
}

#[then("the accepted straight segment remains visible")]
#[then("the accepted segment remains visible")]
fn accepted_segment_visible(world: &mut ApplicationWorld) {
    if world.state().authoring == oblikovati_gui::GuiAuthoringContext::Sketch {
        world.expect_ready();
        assert_eq!(world.edited_geometry().lines().len(), 1, "segment count");
        let [from, to] = world.last_line_pixels();
        world.expect_segment_drawn(from, to);
        return;
    }
    assert!(!active_spatial_sketch(world).lines().is_empty());
}

#[then("no dynamic length field is visible in the captured interface state")]
fn no_dynamic_length_field_hidden(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleDynamicInput(false));
    assert!(!spatial_line_state(world).dynamic_input_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_none());
}

#[then("the temporary straight segment is removed")]
#[then("the temporary segment is removed")]
fn temporary_segment_removed(world: &mut ApplicationWorld) {
    let before = world.observed_counts.first().copied().unwrap_or(0);
    assert_eq!(active_spatial_sketch(world).lines().len(), before);
}

#[then("the dynamic placement input closes")]
fn dynamic_placement_closes(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).dynamic_input_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_none());
}

#[then("the pending segment is canceled")]
fn pending_segment_canceled(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).first_point.is_none());
}

#[then(expr = "the guide lines are {word}")]
#[then(expr = "the guide lines return to {word}")]
fn guide_lines_visibility(world: &mut ApplicationWorld, visibility: String) {
    assert_eq!(
        spatial_line_state(world).ortho_guides,
        visibility == "visible"
    );
}

#[then("the Ortho guide lines disappear")]
fn ortho_guides_disappear(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).ortho_guides);
}

#[then("the triad vertical axis appears dashed")]
fn triad_vertical_dashed(world: &mut ApplicationWorld) {
    assert!(!spatial_line_state(world).ortho_guides);
    let overlay = world.app().owner.datum_overlay_for_test();
    // Dashed Y axis produces 6 green segments instead of 1 solid segment.
    let green_segments = overlay
        .axes
        .iter()
        .filter(|a| a.color.g > 0.75 && a.color.r < 0.3 && a.color.b < 0.35)
        .count();
    assert!(green_segments >= 4, "expected dashed green vertical axis");
}

#[then("the Ortho guide lines reappear")]
#[then("the triad returns to its initial crosshair appearance")]
fn ortho_guides_reappear(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).ortho_guides);
}

#[then("two connected straight segments remain visible in the sketch")]
fn two_connected_segments_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    assert_eq!(
        sketch.lines()[0].endpoints[1],
        sketch.lines()[1].endpoints[0]
    );
}
