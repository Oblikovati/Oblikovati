// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Show Constraints (`sketch3d/show-constraints`).
#[path = "filters.rs"]
mod filters;
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates and finishes 3D Sketch1 and 3D Sketch2, then creates and edits 3D Sketch3")]
fn create_and_edit_three_spatial_sketches(world: &mut ApplicationWorld) {
    create_and_edit_sketch3(world);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
}

#[when("the user clicks Command Search and types \"Constraint Visibility\"")]
fn click_command_search_constraint_visibility(world: &mut ApplicationWorld) {
    click_command_search_and_type(world, "Constraint Visibility");
}

#[then("one command result appears under \"3D Sketch > Constrain > Constraint Visibility\"")]
fn one_constraint_visibility_search_result(world: &mut ApplicationWorld) {
    let matches: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("3DSketch>Constrain>ConstraintVisibility"))
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one Constraint Visibility result, saw {:?}",
        world.frame.runs
    );
}

#[given("no sketch geometry is selected")]
fn no_sketch_geometry_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_none());
    assert!(st.selected_arc.is_none());
    assert!(st.selected_spline.is_none());
    assert!(st.selected_point.is_none());
}

#[then("the status remains Ready")]
fn status_remains_ready(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.show_constraints_pick,
        "expected Show Constraints pick mode inactive on empty sketch"
    );
    assert!(st.status_prompt.is_none(), "expected no active status prompt");
    world.expect_ready();
}

#[then("the visible sketch geometry does not change")]
fn visible_sketch_geometry_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().is_empty());
    assert!(sketch.arcs().is_empty());
    assert!(sketch.splines().is_empty());
    assert!(sketch.points().is_empty());
}

#[when("the user hovers over Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn hover_show_constraints_button(world: &mut ApplicationWorld) {
    let center = locate_show_constraints_button(world);
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says the command displays constraint information for selected sketch geometry")]
fn tooltip_displays_constraint_info(world: &mut ApplicationWorld) {
    world.expect_text("Displays constraint information for selected sketch geometry.");
}

#[then("the tooltip says Constraint Visibility applies display filters")]
fn tooltip_mentions_constraint_visibility(world: &mut ApplicationWorld) {
    world.expect_text("Constraint Visibility applies display filters.");
}

#[given(
    regex = r"^the user creates the specified (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) and its single required relation in the active sketch$"
)]
fn create_specified_geometry_with_relation(world: &mut ApplicationWorld, geometry: String) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleInferConstraints(false));
    let doc = active_doc(world);
    match geometry.as_str() {
        "a constrained sketch curve" => {
            draw_line(world, [0.0, 0.0, 0.0], [2.5, 1.5, 0.5]);
            let line = active_spatial_sketch(world).lines()[0];
            dispatch_spatial(world, GuiSpatialSketchAction::StartFix);
            let (a, b) = active_spatial_sketch(world).line_endpoints(&line).unwrap();
            click_model_point(world, midpoint(a, b));
            press_key(world, ViewportPhysicalKey::Escape);
        }
        "one of two parallel line segments" => {
            draw_line(world, [0.0, 0.0, 0.0], [1.2, 2.0, 0.6]);
            draw_line(world, [2.5, 0.0, 0.0], [4.0, 1.0, 0.4]);
            let sk = active_spatial_sketch(world);
            let (a, b) = sk.line_endpoints(&sk.lines()[0]).unwrap();
            let (c, d) = sk.line_endpoints(&sk.lines()[1]).unwrap();
            dispatch_spatial(world, GuiSpatialSketchAction::StartParallel);
            click_model_point(world, midpoint(a, b));
            click_model_point(world, midpoint(c, d));
            press_key(world, ViewportPhysicalKey::Escape);
        }
        "a line constrained parallel to X" => {
            draw_line(world, [0.0, 0.0, 0.0], [3.0, 0.0, 0.0]);
            let id = active_spatial_sketch(world).lines()[0].id;
            world
                .app()
                .owner
                .add_spatial_axis_constraint_for_test(doc, id, SpatialAxis::X);
            world.pump(Vec::new());
        }
        "a line constrained parallel to Y" => {
            draw_line(world, [0.0, 0.0, 0.0], [0.0, 3.0, 0.0]);
            let id = active_spatial_sketch(world).lines()[0].id;
            world
                .app()
                .owner
                .add_spatial_axis_constraint_for_test(doc, id, SpatialAxis::Y);
            world.pump(Vec::new());
        }
        "a line constrained parallel to Z" => {
            draw_line(world, [0.0, 0.0, 0.0], [0.0, 0.0, 3.0]);
            let id = active_spatial_sketch(world).lines()[0].id;
            world
                .app()
                .owner
                .add_spatial_axis_constraint_for_test(doc, id, SpatialAxis::Z);
            world.pump(Vec::new());
        }
        "a line constrained parallel to XZ" => {
            draw_line(world, [0.0, 0.0, 0.0], [2.2, 0.0, 2.2]);
            let id = active_spatial_sketch(world).lines()[0].id;
            world
                .app()
                .owner
                .add_spatial_axis_constraint_for_test(doc, id, SpatialAxis::Xz);
            world.pump(Vec::new());
        }
        "one of two perpendicular line segments" => {
            draw_line(world, LINE_A_START, LINE_A_END);
            draw_line(world, LINE_B_START, LINE_B_END);
            let sk = active_spatial_sketch(world);
            let (a, b) = sk.line_endpoints(&sk.lines()[0]).unwrap();
            let (c, d) = sk.line_endpoints(&sk.lines()[1]).unwrap();
            dispatch_spatial(world, GuiSpatialSketchAction::StartPerpendicular);
            click_model_point(world, midpoint(a, b));
            click_model_point(world, midpoint(c, d));
            press_key(world, ViewportPhysicalKey::Escape);
        }
        other => panic!("unsupported geometry example: {other}"),
    }
}

#[given(
    regex = r"^the active 3D sketch contains (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) with one visible constraint$"
)]
fn active_sketch_contains_geometry_with_constraint(world: &mut ApplicationWorld, _geom: String) {
    let sk = active_spatial_sketch(world);
    assert!(
        !sk.lines().is_empty(),
        "expected at least one line in active 3D sketch"
    );
}

#[when(
    regex = r"^the user clicks (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments)$"
)]
fn click_specified_geometry(world: &mut ApplicationWorld, _geometry: String) {
    let sk = active_spatial_sketch(world);
    let line = sk.lines().first().expect("expected target line");
    let (a, b) = sk.line_endpoints(line).expect("expected line endpoints");
    click_model_point(world, midpoint(a, b));
}

#[given(
    "the user creates and edits 3D Sketch1, creates a line and constrains one endpoint On Face to a visible solid face"
)]
fn create_sketch1_line_on_face(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_view(world);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleInferConstraints(false));
    draw_line(world, [0.5, 0.5, 0.5], [2.5, 1.5, 0.5]);
    let doc = active_doc(world);
    let sk = active_spatial_sketch(world);
    let endpoint_id = sk.lines()[0].endpoints[0];
    world
        .app()
        .owner
        .add_spatial_on_face_constraint_for_test(doc, endpoint_id, 0)
        .expect("add On Face constraint");
    world.pump(Vec::new());
}

#[when("the user clicks the constrained line endpoint")]
fn click_constrained_line_endpoint(world: &mut ApplicationWorld) {
    let sk = active_spatial_sketch(world);
    let endpoint_id = sk.on_face_constraints()[0].point;
    let pos = sk.point(endpoint_id).expect("expected endpoint").position;
    click_model_point(world, pos);
}

#[then("the status reads \"1 constraints\"")]
fn status_reads_one_constraint(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("1 constraints"));
    world.expect_text("1 constraints");
}

#[then("a constraint glyph appears for the selected geometry")]
#[then("a constraint glyph appears for the endpoint")]
#[then("the constraint glyph remains visible")]
fn constraint_glyph_is_visible(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        total_visible_glyphs(&st) >= 1,
        "expected at least one visible constraint glyph"
    );
}
