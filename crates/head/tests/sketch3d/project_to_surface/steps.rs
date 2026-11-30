// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Project to Surface (`sketch3d/project-to-surface`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::{
    GuiSpatialProjectOutputMode, GuiSpatialProjectPickMode, GuiSpatialSketchAction,
};
use oblikovati_model::spatial_sketch::SpatialProjectDirection;

#[given(
    "the user creates 3D Sketch3 with a line from (-30, -18, 30) mm to (-10, -8, 30) mm and exits Line"
)]
fn create_3d_sketch3_with_source_line(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let doc = active_doc(world);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, SOURCE_START_CM, SOURCE_END_CM);
    world.pump(Vec::new());
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
    assert!(!spatial_state(world).active, "expected Line exited");
}

#[given("3D Sketch3 remains active")]
fn sketch3_remains_active(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
}

#[given("Solid1 is visible in the viewport")]
fn solid1_is_visible_in_viewport(world: &mut ApplicationWorld) {
    frame_top_face_and_source_line(world);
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

#[given("3D Sketch3 contains a visible curve")]
fn sketch3_contains_visible_curve(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible(), "expected 3D Sketch3 visible");
    assert!(!sketch.lines().is_empty(), "expected visible curve in 3D Sketch3");
}

#[given("the source line in 3D Sketch3 is visible above the solid top face")]
fn source_line_visible_above_top_face(world: &mut ApplicationWorld) {
    frame_top_face_and_source_line(world);
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected source line");
    let (a, b) = sketch.line_endpoints(line).expect("expected line endpoints");
    assert!(a[2] > 2.0 && b[2] > 2.0, "expected source line above top face z=2.0 cm");
}

#[when("the user clicks Project to Surface in the 3D Sketch ribbon's Draw panel")]
fn click_project_to_surface_in_draw_panel(world: &mut ApplicationWorld) {
    click_ribbon_project_to_surface(world);
}

#[then("a Project Curve to Surface dialog opens")]
#[then("the Project Curve to Surface dialog reopens")]
fn project_curve_to_surface_dialog_opens(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).project_to_surface.active,
        "expected Project to Surface tool active"
    );
    assert!(
        diagnostics::window_geometry(DIALOG_TITLE).is_some(),
        "expected Project Curve to Surface dialog window"
    );
}

#[then("Faces and Curves selectors are displayed")]
fn faces_and_curves_selectors_displayed(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(DIALOG_TITLE, "Faces");
    let _ = world.run_in_window(DIALOG_TITLE, "Curves");
}

#[then("Faces is the active selector and Curves is inactive")]
fn faces_active_and_curves_inactive(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).project_to_surface.pick_mode,
        GuiSpatialProjectPickMode::Faces
    );
}

#[then("three Output icon choices are displayed")]
fn three_output_choices_displayed(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(DIALOG_TITLE, "Output");
    let _ = world.run_in_window(DIALOG_TITLE, "1");
    let _ = world.run_in_window(DIALOG_TITLE, "2");
    let _ = world.run_in_window(DIALOG_TITLE, "3");
}

#[then("the first Output icon is selected with a blue background")]
fn first_output_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).project_to_surface.output_mode,
        GuiSpatialProjectOutputMode::AlongVector
    );
}

#[then("the second Output icon is selected with a blue background")]
fn second_output_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).project_to_surface.output_mode,
        GuiSpatialProjectOutputMode::ClosestPoint
    );
}

#[then("the third Output icon is selected with a blue background")]
fn third_output_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).project_to_surface.output_mode,
        GuiSpatialProjectOutputMode::WrapToSurface
    );
}

#[then("a Help control is displayed at the lower-left of the dialog")]
fn help_control_at_lower_left(world: &mut ApplicationWorld) {
    let help = world.run_in_window(DIALOG_TITLE, "?").center();
    let ok = world.run_in_window(DIALOG_TITLE, "OK").center();
    assert!(
        help[0] < ok[0],
        "expected Help control to the left of OK, saw help={help:?}, ok={ok:?}"
    );
}

#[then("a Direction selector is displayed below the Output choices")]
fn direction_selector_below_output(world: &mut ApplicationWorld) {
    let out = world.run_in_window(DIALOG_TITLE, "Output").center();
    let dir = world.run_in_window(DIALOG_TITLE, "Direction").center();
    assert!(
        dir[1] > out[1],
        "expected Direction below Output, saw out={out:?}, dir={dir:?}"
    );
}

#[then("OK and Apply are disabled while Cancel is enabled")]
fn ok_and_apply_disabled_cancel_enabled(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Helical Curve").is_some() {
        assert!(world.run_in_window("Helical Curve", "OK").alpha < u8::MAX);
        assert!(world.run_in_window("Helical Curve", "Apply").alpha < u8::MAX);
        assert_eq!(
            world.run_in_window("Helical Curve", "Cancel").alpha,
            u8::MAX
        );
        return;
    }
    if diagnostics::window_geometry("Create Silhouette Curve").is_some() {
        let sil = spatial_state(world).silhouette;
        assert!(!sil.can_ok && !sil.can_apply);
        assert!(world.run_in_window("Create Silhouette Curve", "OK").alpha < u8::MAX);
        assert!(world.run_in_window("Create Silhouette Curve", "Apply").alpha < u8::MAX);
        assert_eq!(
            world.run_in_window("Create Silhouette Curve", "Cancel").alpha,
            u8::MAX
        );
        return;
    }
    let pts = spatial_state(world).project_to_surface;
    assert!(!pts.can_ok, "expected OK disabled");
    assert!(!pts.can_apply, "expected Apply disabled");
    let _ = world.run_in_window(DIALOG_TITLE, "Cancel");
}

#[then("OK and Cancel are enabled while Apply is disabled")]
fn ok_and_cancel_enabled_apply_disabled(world: &mut ApplicationWorld) {
    let pts = spatial_state(world).project_to_surface;
    assert!(pts.can_ok, "expected OK enabled in edit mode");
    assert!(!pts.can_apply, "expected Apply disabled in edit mode");
    let _ = world.run_in_window(DIALOG_TITLE, "Cancel");
}

#[when("the user clicks a face on Solid1")]
fn click_face_on_solid1(world: &mut ApplicationWorld) {
    click_model_point(world, TOP_FACE_PICK_CM);
}

#[then("the face is highlighted blue")]
fn face_is_highlighted_blue(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).project_to_surface.face_selected,
        "expected target face selected and highlighted blue"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.planes.iter().any(|p| p.fill.b > 0.8 && p.fill.r < 0.4),
        "expected blue face highlight plane in viewport overlay"
    );
}

#[then("a \"1. Face\" cue appears")]
fn face_cue_appears(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).pick_cue.as_deref(), Some("1. Face"));
    world.expect_text("1. Face");
}

#[when("the user clicks the Curves selector")]
fn click_curves_selector(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Curves");
    assert_eq!(
        spatial_state(world).project_to_surface.pick_mode,
        GuiSpatialProjectPickMode::Curves
    );
}

#[when("the user clicks the visible 3D curve")]
fn click_visible_3d_curve(world: &mut ApplicationWorld) {
    click_model_point(world, SOURCE_MID_CM);
}

#[then("the curve is highlighted blue")]
fn curve_is_highlighted_blue(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).project_to_surface.curve_selected,
        "expected source 3D curve selected and highlighted blue"
    );
}

#[when("the user clicks the Direction selector")]
fn click_direction_selector(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Direction");
    assert_eq!(
        spatial_state(world).project_to_surface.pick_mode,
        GuiSpatialProjectPickMode::Direction
    );
}

#[when("the user clicks Z Axis in the model browser")]
fn click_z_axis_in_model_browser(world: &mut ApplicationWorld) {
    click_z_axis_in_browser(world);
}

#[then("a blue axis line appears across the solid with yellow endpoint markers")]
fn blue_axis_line_with_yellow_markers(world: &mut ApplicationWorld) {
    let pts = spatial_state(world).project_to_surface;
    assert_eq!(
        pts.direction,
        Some(SpatialProjectDirection::OriginZ),
        "expected Z Axis direction selected"
    );
    assert!(pts.direction_enabled, "expected direction axis active");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8),
        "expected blue axis line in viewport overlay"
    );
    assert!(
        overlay
            .axes
            .iter()
            .any(|a| a.color.r > 0.9 && a.color.g > 0.8 && a.color.b < 0.3),
        "expected yellow endpoint markers in viewport overlay"
    );
}

#[then("green direction arrows appear along the axis")]
fn green_direction_arrows_appear(world: &mut ApplicationWorld) {
    let pts = spatial_state(world).project_to_surface;
    assert!(
        pts.direction.is_some() && pts.direction_enabled,
        "expected green direction arrows rendered along active axis"
    );
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|a| a.color.g > 0.75 && a.color.r < 0.3 && a.color.b < 0.4),
        "expected green direction arrows in viewport overlay"
    );
}

#[then(
    "the status prompt reads \"Select planar face, workplane, linear edge, sketch line or workaxis\""
)]
fn status_prompt_reads_direction_hint(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).status_prompt.as_deref(),
        Some("Select planar face, workplane, linear edge, sketch line or workaxis")
    );
}

#[then("a Project to Surface1 entry appears under 3D Sketch3")]
#[then("Project to Surface1 remains in the model browser")]
fn project_to_surface1_in_browser(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.projected_curves().len(), 1);
    assert_eq!(
        sketch.projected_curves()[0].display_name(),
        "Project to Surface1"
    );
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser
            .projected_curves
            .iter()
            .any(|row| row.sketch == sketch.id() && row.ordinal == 1),
        "expected Project to Surface1 in model browser, saw {:?}",
        browser.projected_curves
    );
    world.expect_text("Project to Surface1");
}

#[then("yellow projected curve geometry appears on the solid")]
#[then("its projected geometry remains visible")]
fn yellow_projected_curve_on_solid(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible(), "expected 3D Sketch3 visible");
    let curve = sketch
        .projected_curves()
        .first()
        .expect("expected Project to Surface1");
    assert_eq!(curve.projected_points.len(), 2);
    assert!(
        curve
            .projected_points
            .iter()
            .all(|p| (p[2] - 2.0).abs() < 1e-3),
        "expected projected geometry on top face z=2.0 cm, saw {:?}",
        curve.projected_points
    );
}

#[when(
    "the user creates Project to Surface1 by selecting the solid face, the source curve, and the Z Axis, then clicks OK"
)]
fn create_project_to_surface1_end_to_end(world: &mut ApplicationWorld) {
    click_ribbon_project_to_surface(world);
    click_model_point(world, TOP_FACE_PICK_CM);
    click_dialog_control(world, "Curves");
    click_model_point(world, SOURCE_MID_CM);
    click_dialog_control(world, "Direction");
    click_z_axis_in_browser(world);
    click_dialog_control(world, "OK");
}

#[then("Project to Surface1 appears under 3D Sketch3 with its projected geometry visible")]
fn project_to_surface1_with_geometry_visible(world: &mut ApplicationWorld) {
    project_to_surface1_in_browser(world);
    yellow_projected_curve_on_solid(world);
}

#[when("the user double-clicks Project to Surface1 in the model browser")]
fn double_click_project_to_surface1_in_browser(world: &mut ApplicationWorld) {
    let run = world.run("ProjecttoSurface1").clone();
    wayland_double_click(world, diagnostics::pointer_pixels(run.center()));
}

#[then("the face, curve, and direction are represented in the viewport")]
fn face_curve_and_direction_represented(world: &mut ApplicationWorld) {
    let pts = spatial_state(world).project_to_surface;
    assert!(pts.face_selected, "expected face represented on reopen");
    assert!(pts.curve_selected, "expected curve represented on reopen");
    assert_eq!(
        pts.direction,
        Some(SpatialProjectDirection::OriginZ),
        "expected Z Axis direction represented on reopen"
    );
}

#[when("the user clicks the second Output icon")]
fn click_second_output_icon(world: &mut ApplicationWorld) {
    click_dialog_control(world, "2");
}

#[when("the user clicks the third Output icon")]
fn click_third_output_icon(world: &mut ApplicationWorld) {
    click_dialog_control(world, "3");
}

#[then("the Direction selector appears disabled")]
fn direction_selector_appears_disabled(world: &mut ApplicationWorld) {
    assert!(
        !spatial_state(world).project_to_surface.direction_enabled,
        "expected Direction selector disabled"
    );
}
