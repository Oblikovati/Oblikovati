// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Curve On Face (`sketch3d/curve-on-face`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;

#[given("the user creates and enters an empty 3D Sketch3")]
fn create_and_enter_empty_3d_sketch3(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    assert!(sketch.points().is_empty() && sketch.curves_on_face().is_empty());
}

#[given("Solid1 has a visible planar face")]
fn solid1_has_visible_planar_face(world: &mut ApplicationWorld) {
    frame_top_face_isometric(world);
    let browser = world.state().browser.expect("expected part model browser");
    assert!(
        browser
            .bodies
            .iter()
            .any(|b| b.name == "Solid1" && b.visible && b.faces > 0),
        "expected visible Solid1 with faces, saw {:?}",
        browser.bodies
    );
}

#[when("the user clicks Curve On Face in the 3D Sketch ribbon's Draw panel")]
fn click_curve_on_face_in_draw_panel(world: &mut ApplicationWorld) {
    click_ribbon_curve_on_face(world);
    assert!(
        spatial_state(world).curve_on_face.active,
        "expected Curve On Face command active after clicking Draw panel button"
    );
}

#[then("the command prompts for a first point on a face or a face vertex")]
fn prompts_for_first_point_on_face(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world)
        .status_prompt
        .expect("expected active Curve On Face prompt");
    let lower = prompt.to_ascii_lowercase();
    assert!(
        lower.contains("first point") && lower.contains("face") && lower.contains("vertex"),
        "expected prompt for first point on a face or face vertex, saw {prompt:?}"
    );
}

#[when("the user clicks a point on the face")]
fn click_first_point_on_face(world: &mut ApplicationWorld) {
    click_model_point(world, FACE_PT_1_CM);
}

#[then("the face is highlighted green")]
fn face_is_highlighted_green(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).curve_on_face.face_highlighted,
        "expected target face to be highlighted green"
    );
}

#[then(
    "the prompt reads \"Select next point on face, snap vertex on face or double click to end spline.\""
)]
fn prompt_reads_select_next_point(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).status_prompt.as_deref(),
        Some("Select next point on face, snap vertex on face or double click to end spline.")
    );
}

#[when("the user clicks additional points on the face")]
fn click_additional_points_on_face(world: &mut ApplicationWorld) {
    click_model_point(world, FACE_PT_2_CM);
    let hover_px = project_model_pixel(world, FACE_PT_3_CM);
    hover_pixel(world, hover_px);
}

#[then("a spline preview follows the selected points on the face")]
fn spline_preview_follows_selected_points(world: &mut ApplicationWorld) {
    let cof = spatial_state(world).curve_on_face;
    assert!(
        cof.preview_active && cof.point_count >= 2,
        "expected active spline preview following selected points, saw {cof:?}"
    );
}

#[then("cyan point markers appear at the selected points")]
fn cyan_point_markers_appear(world: &mut ApplicationWorld) {
    let cof = spatial_state(world).curve_on_face;
    assert!(
        cof.point_count >= 2,
        "expected cyan point markers at selected points, saw count {}",
        cof.point_count
    );
}

#[when("the user double-clicks a new endpoint on the face")]
fn double_click_new_endpoint_on_face(world: &mut ApplicationWorld) {
    double_click_model_point(world, FACE_PT_3_CM);
}

#[then("a Curve On Face1 entry appears under 3D Sketch3")]
#[then("Curve On Face1 appears under 3D Sketch3")]
fn curve_on_face1_appears_under_3d_sketch3(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let cof = spatial_state(world).curve_on_face;
    let px3 = project_model_pixel(world, FACE_PT_3_CM);
    assert_eq!(
        sketch.curves_on_face().len(),
        1,
        "expected Curve On Face1; cof={cof:?}, px3={px3:?}"
    );
    assert_eq!(sketch.curves_on_face()[0].display_name(), "Curve On Face1");
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser
            .curves_on_face
            .iter()
            .any(|row| row.sketch == sketch.id() && row.ordinal == 1),
        "expected Curve On Face1 in model browser, saw {:?}",
        browser.curves_on_face
    );
    world.expect_text("Curve On Face1");
}

#[then("the curve remains visible on the face")]
#[then("Curve On Face1 is visible on Solid1")]
fn curve_remains_visible_on_face(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible(), "expected 3D Sketch3 visible");
    let curve = sketch
        .curves_on_face()
        .first()
        .expect("expected Curve On Face1");
    let pts = sketch
        .curve_on_face_positions(curve)
        .expect("expected fit point positions");
    assert!(pts.len() >= 3, "expected at least 3 fit points, saw {pts:?}");
    assert!(
        pts.iter().all(|p| (p[2] - 2.0).abs() < 1e-3),
        "expected all fit points on top face z=2.0 cm, saw {pts:?}"
    );
}

#[then("Curve On Face remains active for another placement")]
fn curve_on_face_remains_active(world: &mut ApplicationWorld) {
    let cof = spatial_state(world).curve_on_face;
    assert!(cof.active, "expected Curve On Face to remain active");
    assert_eq!(cof.point_count, 0, "expected placement cleared for next curve");
}

#[given("3D Sketch3 is empty and the solid top face is visible")]
fn sketch3_empty_and_top_face_visible(world: &mut ApplicationWorld) {
    frame_top_face_isometric(world);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    assert!(sketch.curves_on_face().is_empty());
}

#[when("the user clicks two distinct points on the face")]
fn click_two_distinct_points_on_face(world: &mut ApplicationWorld) {
    click_model_point(world, FACE_PT_1_CM);
    click_model_point(world, FACE_PT_2_CM);
}

#[then("the second point is the current spline endpoint")]
fn second_point_is_current_endpoint(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).curve_on_face.point_count, 2);
}

#[when("the user double-clicks that same endpoint")]
fn double_click_same_endpoint(world: &mut ApplicationWorld) {
    double_click_model_point(world, FACE_PT_2_CM);
}

#[then("a Create Curve on Face error dialog opens")]
fn create_curve_on_face_error_dialog_opens(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).curve_on_face.duplicate_error,
        "expected duplicate_error flag set"
    );
    assert!(
        diagnostics::window_geometry("Create Curve on Face").is_some(),
        "expected Create Curve on Face error dialog to open"
    );
}

#[then("the dialog says \"Failed to create a spline because two adjoining points were the same\"")]
fn dialog_says_adjoining_duplicate(world: &mut ApplicationWorld) {
    world.expect_text("Failed to create a spline because two adjoining points were the same");
}

#[then("the error dialog closes")]
fn error_dialog_closes(world: &mut ApplicationWorld) {
    assert!(
        !spatial_state(world).curve_on_face.duplicate_error,
        "expected duplicate_error cleared after Cancel"
    );
    assert!(
        !spatial_state(world).intersection_curve.error_open,
        "expected intersection_curve error_open cleared"
    );
    assert!(
        diagnostics::window_geometry("Create Curve on Face").is_none(),
        "expected Create Curve on Face error dialog to close"
    );
    assert!(
        diagnostics::window_geometry("Create Intersection Curve").is_none(),
        "expected Create Intersection Curve error dialog to close"
    );
}

#[then("Curve On Face remains active and prompts for a first point on a face or a face vertex")]
fn remains_active_and_prompts_for_first_point(world: &mut ApplicationWorld) {
    curve_on_face_remains_active(world);
    prompts_for_first_point_on_face(world);
}

#[given("3D Sketch3 is empty and active")]
fn sketch3_empty_and_active(world: &mut ApplicationWorld) {
    frame_top_face_isometric(world);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    assert!(sketch.curves_on_face().is_empty());
}

#[when(
    "the user creates a Curve On Face spline with a first point, an additional point, and a double-clicked endpoint"
)]
#[when("the user creates a Curve On Face spline on Solid1")]
fn create_curve_on_face_spline(world: &mut ApplicationWorld) {
    create_three_point_curve_on_face(world);
}

#[when("the user right-clicks Curve On Face1 in the model browser")]
fn right_click_curve_on_face1_in_browser(world: &mut ApplicationWorld) {
    press_escape(world);
    let run = world.run("CurveOnFace1").clone();
    wayland_right_click(world, diagnostics::pointer_pixels(run.center()));
}

#[then("the context menu offers Repeat Curve on Face")]
fn context_menu_offers_repeat(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Curve on Face");
}

#[then("the context menu offers Insert Point and Close Spline")]
fn context_menu_offers_insert_and_close(world: &mut ApplicationWorld) {
    world.expect_text("Insert Point");
    world.expect_text("Close Spline");
}

#[then("the context menu offers Break Link")]
fn context_menu_offers_break_link(world: &mut ApplicationWorld) {
    world.expect_text("Break Link");
}

#[then("the context menu offers Delete and Finish 3D Sketch")]
fn context_menu_offers_delete_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Delete");
    world.expect_text("Finish 3D Sketch");
}

#[when("the user clicks along Curve On Face1 away from a visible point marker")]
fn click_along_curve_on_face1(world: &mut ApplicationWorld) {
    press_escape(world);
    click_model_point(world, FACE_PT_MID_CM);
}

#[then("the pick cue identifies \"1. Curve (3D Sketch3)\"")]
fn pick_cue_identifies_curve_3d_sketch3(world: &mut ApplicationWorld) {
    if world.app().owner.part_overlap_state_for_test().cue.as_deref()
        == Some("1. Curve (3D Sketch3)")
    {
        return;
    }
    assert_eq!(
        spatial_state(world).pick_cue.as_deref(),
        Some("1. Curve (3D Sketch3)")
    );
    world.expect_text("1. Curve (3D Sketch3)");
}

#[given("the 3D Sketch tab is active and no command is active")]
fn sketch3d_tab_active_no_command(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.active && !st.curve_on_face.active,
        "expected no active 3D sketch command"
    );
    let _ = world.run_in_window("##application-ribbon", "CurveOnFace");
}

#[when("the pointer hovers over the Curve On Face ribbon command")]
fn hover_curve_on_face_ribbon_command(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "CurveOnFace")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says it creates an associative 3D curve directly on a face")]
fn tooltip_says_associative_curve_on_face(world: &mut ApplicationWorld) {
    world.expect_text("associative 3D curve directly on a face");
}

#[then("the tooltip says the curve can be associated with edges or vertices using constraints")]
fn tooltip_says_associated_with_edges_or_vertices(world: &mut ApplicationWorld) {
    world.expect_text("associated with edges or vertices using constraints");
}

#[then("the tooltip says the curve is constrained to the part face")]
fn tooltip_says_constrained_to_part_face(world: &mut ApplicationWorld) {
    world.expect_text("constrained to the part face");
}
