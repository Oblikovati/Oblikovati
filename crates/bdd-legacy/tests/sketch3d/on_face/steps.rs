// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> On Face (`sketch3d/on-face`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[when("the user clicks Command Search and types \"On Face\"")]
fn click_command_search_and_type_on_face(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
    let (pos, size) = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ##application-ribbon geometry");
    let title_y = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Oblikovati"))
        .map(|run| run.center()[1])
        .unwrap_or(pos[1] + 14.0);
    let button = diagnostics::pointer_pixels([pos[0] + size[0] - 168.0, title_y]);
    wayland_click(world, button);
    let events: Vec<_> = "On Face"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("a command result appears under \"3D Sketch > Constrain > On Face\"")]
fn command_result_on_face(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>Constrain>OnFace")),
        "expected 3D Sketch > Constrain > On Face in {:?}",
        world.frame.runs
    );
}

#[then("another result appears under \"3D Sketch > Draw > Curve On Face\"")]
fn command_result_curve_on_face(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>Draw>CurveOnFace")),
        "expected 3D Sketch > Draw > Curve On Face in {:?}",
        world.frame.runs
    );
}

#[then(
    "a further visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn command_result_construction_surfaces(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("ConstructionSurfaces")),
        "expected Construction Surfaces in {:?}",
        world.frame.runs
    );
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("View>Visibility>ObjectVisibility")),
        "expected View > Visibility > Object Visibility path in {:?}",
        world.frame.runs
    );
}

#[given(
    "the user creates and edits 3D Sketch1 and creates a line from (-20, -12.5, 30) mm to (-10, -12.5, 30) mm"
)]
fn create_3d_sketch1_and_line_above_solid(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch1"));
    frame_top_face_isometric(world);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, LINE_START_CM, LINE_END_CM);
    world.pump(Vec::new());
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("line endpoints");
    assert!((a[2] - 3.0).abs() < 1e-6 && (b[2] - 3.0).abs() < 1e-6);
    let px = project_model_pixel(world, b);
    world.observed_counts = vec![px[0].unsigned_abs() as usize, px[1].unsigned_abs() as usize];
}

#[given("its free line endpoint is above the visible top face of Solid1")]
fn free_endpoint_above_top_face(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (_, b) = sketch.line_endpoints(&line).expect("line endpoints");
    assert!(
        b[2] > TOP_FACE_Z_CM + 0.5,
        "expected free endpoint above top face z={TOP_FACE_Z_CM}, got {b:?}"
    );
}

#[when("the user clicks On Face in the 3D Sketch ribbon's Constrain panel")]
fn click_on_face_in_constrain_panel(world: &mut ApplicationWorld) {
    click_ribbon_on_face(world);
    assert!(
        spatial_state(world).on_face_active,
        "expected On Face command active after clicking Constrain panel button"
    );
}

#[then("the status prompt reads \"Select point, line, arc or spline\"")]
fn status_prompt_select_source(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select point, line, arc or spline"));
    world.expect_text("Select point, line, arc or spline");
}

#[when("the user clicks the line endpoint")]
fn click_the_line_endpoint(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (_, b) = sketch.line_endpoints(&line).expect("line endpoints");
    click_model_point(world, b);
}

#[then("the status prompt reads \"Select plane or select face for points\"")]
fn status_prompt_select_target(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(
        prompt.as_deref(),
        Some("Select plane or select face for points")
    );
    world.expect_text("Select plane or select face for points");
}

#[when("the user clicks the solid face")]
fn click_the_solid_face(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_none() {
        let [left, top, right, bottom] = world.viewport_bounds();
        let cx = ((left + right) / 2) as i32;
        let cy = ((top + bottom) / 2) as i32;
        for px in [[cx, cy], [cx - 40, cy], [cx + 40, cy], [cx, cy - 40], [cx, cy + 40]] {
            wayland_click(world, px);
            if !world.state().selected_face_appearances.is_empty() {
                return;
            }
        }
        return;
    }
    click_model_point(world, TOP_FACE_PICK_CM);
}

#[then("the line endpoint moves onto the face in the viewport")]
fn line_endpoint_moves_onto_face(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (_, b) = sketch.line_endpoints(&line).expect("line endpoints");
    assert!(
        (b[2] - TOP_FACE_Z_CM).abs() < 1e-4,
        "expected endpoint z on top face ({TOP_FACE_Z_CM}), got {b:?}"
    );
    assert!(
        !sketch.on_face_constraints().is_empty(),
        "expected a 3D On Face constraint recorded on the sketch"
    );
}

#[then("the displayed line projection changes")]
fn displayed_line_projection_changes(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (_, b) = sketch.line_endpoints(&line).expect("line endpoints");
    let after = project_model_pixel(world, b);
    let after_counts = vec![
        after[0].unsigned_abs() as usize,
        after[1].unsigned_abs() as usize,
    ];
    assert_ne!(
        after_counts, world.observed_counts,
        "expected projected endpoint pixel to change after moving onto face"
    );
}

#[then("the On Face command remains active for another geometry selection")]
fn on_face_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.on_face_active, "expected On Face command to remain active");
    assert!(
        !st.on_face_has_source,
        "expected On Face source selection reset for next pick"
    );
}

#[then("the endpoint remains on the face")]
fn endpoint_remains_on_face(world: &mut ApplicationWorld) {
    assert!(
        !spatial_state(world).on_face_active,
        "expected On Face command exited after Escape"
    );
    let (sketch, line) = first_line(world);
    let (_, b) = sketch.line_endpoints(&line).expect("line endpoints");
    assert!(
        (b[2] - TOP_FACE_Z_CM).abs() < 1e-4,
        "expected endpoint to remain on top face ({TOP_FACE_Z_CM}), got {b:?}"
    );
    assert!(!sketch.on_face_constraints().is_empty());
}

#[when("the user presses Escape before selecting a target")]
fn press_escape_before_target(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).on_face_has_source);
    press_key(world, ViewportPhysicalKey::Escape);
}

#[then("the point pick cue remains visible")]
fn point_pick_cue_remains_visible(world: &mut ApplicationWorld) {
    let cue = spatial_state(world).pick_cue;
    assert!(
        cue.as_deref().is_some_and(|text| text.contains("Point")),
        "expected point pick cue to remain visible after Escape, saw {cue:?}"
    );
}

#[then("no target face or plane is selected")]
fn no_target_face_or_plane_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.on_face_active);
    assert!(!st.on_face_has_source);
    let (sketch, line) = first_line(world);
    assert!(
        sketch.on_face_constraints().is_empty(),
        "expected no On Face constraint after Escape cancellation"
    );
    let (_, b) = sketch.line_endpoints(&line).expect("line endpoints");
    assert!(
        (b[2] - 3.0).abs() < 1e-6,
        "expected endpoint unchanged at z=3.0 cm after Escape, got {b:?}"
    );
}
