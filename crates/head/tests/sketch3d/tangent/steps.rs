// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Tangent (`sketch3d/tangent`).
#[path = "helpers.rs"]
mod helpers;

use super::super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[given(
    "the user creates a Control Vertex Spline using (-50, 0, 0), (-40, 15, 5), and (-30, 0, 0) mm"
)]
fn create_control_vertex_spline(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_control_vertex_spline_for_test(doc, &SPLINE_CVS, false);
    world.pump(Vec::new());
}

#[given(
    "the user creates a line from the spline endpoint to (-10, -10, 5) mm, snapping its start to the spline endpoint"
)]
fn create_line_snapped_to_spline_endpoint(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sketch = active_spatial_sketch(world);
    let end_pt_id = *sketch.splines()[0]
        .control_vertices
        .last()
        .expect("expected spline end control vertex");
    world
        .app()
        .owner
        .add_spatial_connected_line_for_test(doc, end_pt_id, LINE_FREE_END);
    frame_view(world, [-3.0, 0.2, 0.2], [-3.0, 2.5, 11.0]);
    let updated = active_spatial_sketch(world);
    world.observed_counts = vec![updated.lines().len(), updated.arcs().len()];
}

#[when("the user clicks Command Search and types \"Tangent\"")]
fn click_command_search_and_type_tangent(world: &mut ApplicationWorld) {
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
    click_pixel(world, button);
    let events: Vec<_> = "Tangent"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first visible result is \"Tangent\" under \"3D Sketch > Constrain > Tangent\"")]
fn first_visible_result_tangent_3d_sketch(world: &mut ApplicationWorld) {
    let y_first = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Tangent"))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Tangent in {:?}",
                world.frame.runs
            )
        });
    let y_other = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("TangenttoSurfaceandParalleltoPlane"))
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        y_first < y_other,
        "expected 3D Sketch > Constrain > Tangent first ({y_first} < {y_other})"
    );
}

#[then("two further visible results are named \"Tangent to Surface and Parallel to Plane\"")]
fn two_further_results_tangent_to_surface(world: &mut ApplicationWorld) {
    let count = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("TangenttoSurfaceandParalleltoPlane"))
        .count();
    assert_eq!(
        count, 2,
        "expected two Tangent to Surface and Parallel to Plane results in {:?}",
        world.frame.runs
    );
}

#[then("one further result path begins with \"3D Sketch > Work Features\"")]
fn one_result_3d_sketch_work_features(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>WorkFeatures")),
        "expected 3D Sketch > Work Features result in {:?}",
        world.frame.runs
    );
}

#[then("another further result path begins with \"3D Model > Work Features\"")]
fn another_result_3d_model_work_features(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DModel>WorkFeatures")),
        "expected 3D Model > Work Features result in {:?}",
        world.frame.runs
    );
}

#[given("3D Sketch1 is active and the control-vertex spline is connected to the line")]
fn sketch1_active_spline_connected_to_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch1"));
    assert_eq!(sketch.splines().len(), 1);
    assert_eq!(sketch.lines().len(), 1);
    let end_id = *sketch.splines()[0].control_vertices.last().unwrap();
    let line = &sketch.lines()[0];
    assert!(
        line.endpoints.contains(&end_id),
        "expected line connected to spline endpoint"
    );
    assert!(sketch.tangent_constraints().is_empty());
}

#[when("the user clicks Tangent")]
fn click_tangent_in_gallery(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "Tangent")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    assert!(
        spatial_state(world).tangent_active,
        "expected Tangent command active"
    );
}

#[then("the status prompt reads \"Select spline\"")]
fn status_prompt_select_spline(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select spline"));
    world.expect_text("Select spline");
}

#[when("the user clicks the spline")]
fn click_the_spline(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let mid = spline_midpoint(&sketch);
    click_model_point(world, mid);
}

#[then("the spline is highlighted blue")]
fn spline_is_highlighted_blue(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).tangent_has_first,
        "expected first spline selected in Tangent mode"
    );
    let sketch = active_spatial_sketch(world);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        spline_has_color(&overlay, &sketch, |c| c.b > 0.85 && c.r < 0.35),
        "expected spline highlighted blue"
    );
}

#[then("the status prompt reads \"Select connected curve\"")]
fn status_prompt_select_connected_curve(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select connected curve"));
    world.expect_text("Select connected curve");
}

#[when("the user clicks the connected line")]
fn click_the_connected_line(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    click_model_point(world, midpoint(a, b));
}

#[then("the projected arrangement of the connected curves changes")]
fn projected_arrangement_changes(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(
        sketch.tangent_constraints().len(),
        1,
        "expected one 3D Tangent constraint recorded"
    );
    let (_, free_end) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    let before_px = project_model_pixel(world, LINE_FREE_END);
    let after_px = project_model_pixel(world, free_end);
    assert!(
        dist3(free_end, LINE_FREE_END) > 0.5 && before_px != after_px,
        "expected projected arrangement change: before={before_px:?} after={after_px:?} free={free_end:?}"
    );
}

#[then("the command returns to the \"Select spline\" prompt")]
fn command_returns_to_select_spline(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.tangent_active, "expected Tangent command still active");
    assert!(
        !st.tangent_has_first,
        "expected Tangent first pick cleared for next pair"
    );
    assert_eq!(st.status_prompt.as_deref(), Some("Select spline"));
    world.expect_text("Select spline");
}

#[when("the user presses Escape before selecting the connected curve")]
fn press_escape_before_connected_curve(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
}

#[then("the Tangent command ends")]
fn tangent_command_ends(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.tangent_active, "expected Tangent command inactive");
    assert!(
        !st.tangent_has_first,
        "expected Tangent first pick cleared on cancel"
    );
}

#[then("the status prompt returns to \"Ready\"")]
fn status_prompt_returns_to_ready(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).status_prompt.is_none(),
        "expected no active status prompt"
    );
    assert!(
        world.window_text("##status-bar").contains("Ready"),
        "expected Ready in status bar, saw {:?}",
        world.window_text("##status-bar")
    );
}

#[then("no relation-induced change in the projected curve arrangement is visible")]
fn no_relation_induced_change_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        sketch.tangent_constraints().is_empty(),
        "expected no tangent constraint created"
    );
    let (_, free_end) = sketch.line_endpoints(&sketch.lines()[0]).unwrap();
    assert!(
        dist3(free_end, LINE_FREE_END) < 1e-6,
        "expected line endpoint unchanged, got {free_end:?}"
    );
}

#[then("the selected spline remains highlighted green")]
fn selected_spline_remains_highlighted_green(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        spline_has_color(&overlay, &sketch, |c| c.g > 0.7 && c.r < 0.35 && c.b < 0.4),
        "expected canceled spline highlighted green"
    );
}
