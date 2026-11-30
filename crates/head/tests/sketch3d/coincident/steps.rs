// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Coincident (`sketch3d/coincident`).
#[path = "helpers.rs"]
mod helpers;
#[path = "selection.rs"]
mod selection;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[given("the user creates and edits 3D Sketch1")]
fn create_and_edit_3d_sketch1(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch1"));
}

#[given("the active 3D sketch environment is visible")]
fn active_3d_sketch_environment_visible(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.run_in_window("##application-ribbon", "Finish3DSketch");
    world.run_in_window("##application-ribbon", "Coincident");
}

#[when("the user clicks Command Search and types \"Coincident\"")]
fn click_command_search_and_type_coincident(world: &mut ApplicationWorld) {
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
    let events: Vec<_> = "Coincident"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first command result appears under \"3D Sketch > Constrain > Coincident\"")]
fn first_result_is_3d_coincident(world: &mut ApplicationWorld) {
    let y_3d = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Coincident"))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Coincident in {:?}",
                world.frame.runs
            )
        });
    let y_other = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.text.contains("Route>Constrain>Coincident")
                || (!run.text.contains("3DSketch>Constrain>Coincident")
                    && run.text.contains("Sketch>Constrain>Coincident"))
        })
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        y_3d < y_other,
        "expected 3D Sketch > Constrain > Coincident first ({y_3d} < {y_other})"
    );
}

#[then("the next command result appears under \"Route > Constrain > Coincident\"")]
fn next_result_is_route_coincident(world: &mut ApplicationWorld) {
    let y_3d = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Coincident"))
        .expect("expected 3D Sketch > Constrain > Coincident")
        .minimum[1];
    let y_route = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Route>Constrain>Coincident"))
        .unwrap_or_else(|| {
            panic!(
                "expected Route > Constrain > Coincident in {:?}",
                world.frame.runs
            )
        })
        .minimum[1];
    assert!(
        y_route > y_3d,
        "expected Route > Constrain > Coincident after 3D Sketch ({y_route} > {y_3d})"
    );
}

#[then("the \"Sketch > Constrain > Coincident\" result is disabled")]
fn sketch_coincident_result_disabled(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            !run.text.contains("3DSketch>Constrain>Coincident")
                && run.text.contains("Sketch>Constrain>Coincident")
        }),
        "expected disabled Sketch > Constrain > Coincident in {:?}",
        world.frame.runs
    );
    assert!(
        world.state().active_sketch.is_none(),
        "expected 2D sketch inactive so Sketch > Constrain > Coincident is disabled"
    );
}

#[then("the active 3D sketch remains visible")]
fn active_3d_sketch_remains_visible(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    assert!(active_spatial_sketch(world).visible());
}

#[given(
    "the user creates two separate free 3D sketch points at (10, 10, 10) mm and (20, 20, 20) mm"
)]
fn create_two_free_3d_points(world: &mut ApplicationWorld) {
    frame_front_view(world, [1.5, 1.5, 1.5], 6.0);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_free_point_for_test(doc, [1.0, 1.0, 1.0], false);
    world
        .app()
        .owner
        .add_spatial_free_point_for_test(doc, [2.0, 2.0, 2.0], false);
    world.pump(Vec::new());
    let pts = free_points(&active_spatial_sketch(world));
    assert_eq!(pts.len(), 2, "expected 2 free 3D sketch points");
}

#[when("the user clicks Coincident in the 3D Sketch ribbon's Constrain panel")]
fn click_coincident_in_constrain_panel(world: &mut ApplicationWorld) {
    click_ribbon_coincident(world);
}

#[then("the status prompt reads \"Select sketch geometry to be constrained\"")]
#[then("the status prompt again reads \"Select sketch geometry to be constrained\"")]
fn status_prompt_select_first(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(
        prompt.as_deref(),
        Some("Select sketch geometry to be constrained")
    );
    world.expect_text("Select sketch geometry to be constrained");
}

#[when("the user clicks the first point")]
fn click_first_free_point(world: &mut ApplicationWorld) {
    let pts = free_points(&active_spatial_sketch(world));
    assert!(pts.len() >= 2, "expected at least 2 free points");
    click_model_point(world, pts[0].position);
}

#[then("the status prompt reads \"Select geometry to constrain to\"")]
fn status_prompt_select_second(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select geometry to constrain to"));
    world.expect_text("Select geometry to constrain to");
}

#[when("the user clicks the second point")]
fn click_second_free_point(world: &mut ApplicationWorld) {
    let pts = free_points(&active_spatial_sketch(world));
    assert!(pts.len() >= 2, "expected at least 2 free points");
    click_model_point(world, pts[1].position);
}

#[then("the two point markers occupy one visible location")]
#[then("the two points return to one visible location")]
#[then("the two point markers remain coincident")]
fn two_points_occupy_one_location(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pts = free_points(&sketch);
    assert_eq!(pts.len(), 2);
    let d = dist3(pts[0].position, pts[1].position);
    assert!(
        d < 1e-6,
        "expected coincident points at one location, distance={d}"
    );
    assert!(
        !sketch.constraints().is_empty(),
        "expected a 3D Coincident constraint"
    );
}

#[given(
    "the user applies Coincident to the two points and exits the command in this session without a later sketch operation"
)]
fn apply_coincident_and_exit(world: &mut ApplicationWorld) {
    click_ribbon_coincident(world);
    click_first_free_point(world);
    click_second_free_point(world);
    press_key(world, ViewportPhysicalKey::Escape);
    assert!(!spatial_state(world).coincident_active);
    two_points_occupy_one_location(world);
}

#[then("the two points become visually separate")]
fn two_points_visually_separate(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pts = free_points(&sketch);
    assert_eq!(pts.len(), 2);
    let d = dist3(pts[0].position, pts[1].position);
    assert!(
        d > 1.0,
        "expected separated points after Undo, distance={d}"
    );
}

#[when("the user hovers over Coincident in the 3D Sketch ribbon's Constrain panel")]
fn hover_coincident_button(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "Coincident")
        .center();
    let pixel = diagnostics::pointer_pixels(center);
    world.hover(pixel);
    world.pump(Vec::new());
    world.hover(pixel);
    world.pump(Vec::new());
}

#[then("a tooltip identifies the command as Coincident")]
fn tooltip_identifies_coincident(world: &mut ApplicationWorld) {
    world.expect_text("Coincident");
}

#[then("the tooltip says it constrains points to other geometry in 2D and 3D sketches")]
fn tooltip_says_2d_and_3d(world: &mut ApplicationWorld) {
    world.expect_text("Constrains points to other geometry in 2D and 3D sketches");
}

#[then(
    "the tooltip describes endpoints, work points, curves, and other geometry as supported 3D sketch references"
)]
fn tooltip_describes_references(world: &mut ApplicationWorld) {
    world.expect_text("endpoints, work points, curves, and other geometry");
}

#[then(
    "the tooltip says successive curves placed with Line receive an automatic coincident constraint at their endpoints"
)]
fn tooltip_describes_line_auto_coincident(world: &mut ApplicationWorld) {
    world.expect_text("Successive curves placed with Line receive an automatic coincident constraint at their endpoints");
}

#[given("the user creates a straight 3D segment, applies Fix to it and shows its constraint glyph")]
fn create_fixed_segment_with_glyph(world: &mut ApplicationWorld) {
    frame_front_view(world, [2.0, 0.0, 0.0], 8.0);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, [0.0, 0.0, 0.0]);
    click_model_point(world, [4.0, 0.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    click_model_point(world, [2.0, 0.0, 0.0]);
    dispatch_spatial(world, GuiSpatialSketchAction::ApplyFixToSelected);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    assert_eq!(sketch.fix_constraints().len(), 1);
}

#[then("the \"3D Sketch > Constrain > Coincident\" result appears")]
fn search_shows_3d_coincident(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>Constrain>Coincident")),
        "expected 3D Sketch > Constrain > Coincident in {:?}",
        world.frame.runs
    );
}

#[when("the user clicks the \"3D Sketch > Constrain > Coincident\" result")]
fn click_3d_coincident_search_result(world: &mut ApplicationWorld) {
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Coincident"))
        .expect("expected 3D Sketch > Constrain > Coincident")
        .center();
    wayland_click(world, diagnostics::pointer_pixels(center));
    assert!(spatial_state(world).coincident_active);
}

#[then("the fixed segment remains visible without a new Coincident result")]
fn fixed_segment_remains_without_coincident(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    assert!(
        sketch.constraints().is_empty(),
        "expected no Coincident constraint after Escape cancellation"
    );
}

#[then("its existing Fix glyph remains visible")]
fn fix_glyph_remains_visible(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    assert!(spatial_state(world).show_constraints);
    let glyphs = world.app().owner.fix_constraint_glyph_points_for_test(doc);
    assert_eq!(glyphs.len(), 1, "expected 1 visible Fix glyph");
}
