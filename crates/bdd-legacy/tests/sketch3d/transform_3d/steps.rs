// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> 3D Transform (`sketch3d/3d-transform`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::{
    GuiSpatialTransformInlineInput, GuiSpatialTransformMode, GuiSpatialTransformSpace,
};

#[given(
    "the user creates connected straight segments through (-20, 0, 0), (0, 0, 0), (0, 20, 10), and (20, 20, 0) mm"
)]
fn create_connected_segments(world: &mut ApplicationWorld) {
    seed_connected_segments(world);
    assert_eq!(active_spatial_sketch(world).lines().len(), 3);
}

#[given("the user creates a standalone sketch point at (20, 0, 10) mm")]
fn create_standalone_point(world: &mut ApplicationWorld) {
    seed_standalone_point(world);
    assert_eq!(active_spatial_sketch(world).points().len(), 5);
}

#[given("a 3D sketch is being edited")]
fn spatial_sketch_being_edited(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected an active 3D sketch"
    );
}

#[given("no other command is active")]
fn no_other_command_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.active && !st.transform.active && !st.mirror.active);
}

#[given("3D Transform is active in a 3D sketch")]
#[given("3D Transform is active with no geometry selected")]
fn transform_active_empty(world: &mut ApplicationWorld) {
    click_transform_ribbon_button(world);
    let tr = spatial_state(world).transform;
    assert!(tr.active, "expected 3D Transform to be active");
    assert!(!tr.has_selection, "expected no geometry selected");
}

#[given("no geometry is selected")]
fn no_geometry_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_none());
    assert!(!st.transform.has_selection);
}

#[given("the toolbar Space value reads \"World\"")]
fn given_toolbar_space_world(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.space,
        GuiSpatialTransformSpace::World
    );
}

#[given("a visible sketch segment is available to select")]
#[given("a sketch segment is visible in the viewport")]
fn visible_segment_available(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).visible());
    assert!(!active_spatial_sketch(world).lines().is_empty());
}

#[given("3D Transform is active and a straight sketch segment is selected")]
#[given("3D Transform is active with a straight segment selected")]
#[given("3D Transform is active with one straight segment selected")]
fn transform_active_with_segment_selected(world: &mut ApplicationWorld) {
    click_transform_ribbon_button(world);
    click_first_segment(world);
    let tr = spatial_state(world).transform;
    assert!(tr.active && tr.has_selection && tr.gizmo_visible);
}

#[given("a three-axis transform gizmo is visible")]
fn given_gizmo_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).transform.gizmo_visible);
    assert!(has_three_axis_gizmo(world));
}

#[given("3D Transform was the most recently invoked command and is no longer active")]
fn transform_was_last_command(world: &mut ApplicationWorld) {
    click_transform_ribbon_button(world);
    assert!(spatial_state(world).transform.active);
    press_escape(world);
    assert!(!spatial_state(world).transform.active);
}

#[given("the in-canvas toolbar shows its red X cancel control")]
fn toolbar_shows_red_x(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    let run = world.run_in_window(TOOLBAR_WINDOW, "X");
    assert_eq!(run.alpha, u8::MAX);
}

#[given("Locate is enabled")]
fn given_locate_enabled(world: &mut ApplicationWorld) {
    let run = world.run_in_window(TOOLBAR_WINDOW, "Locate");
    assert_eq!(run.alpha, u8::MAX, "expected Locate enabled");
}

#[given("Orient is enabled")]
fn given_orient_enabled(world: &mut ApplicationWorld) {
    let run = world.run_in_window(TOOLBAR_WINDOW, "Orient");
    assert_eq!(run.alpha, u8::MAX, "expected Orient enabled");
}

#[given("a second straight segment has a visible endpoint")]
fn second_segment_has_visible_endpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().len() >= 2);
}

#[when("the user clicks 3D Transform in the 3D Sketch ribbon's Modify panel")]
fn click_3d_transform_ribbon(world: &mut ApplicationWorld) {
    click_transform_ribbon_button(world);
}

#[when("the user clicks the Mode dropdown")]
fn click_mode_dropdown(world: &mut ApplicationWorld) {
    let current = spatial_state(world).transform.mode.label();
    click_toolbar_control(world, current);
}

#[when("the user clicks the Space dropdown")]
fn click_space_dropdown(world: &mut ApplicationWorld) {
    let current = spatial_state(world).transform.space.label();
    click_toolbar_control(world, current);
}

#[when("the user clicks \"Translation\"")]
fn click_mode_translation(world: &mut ApplicationWorld) {
    let center = world.run("Translation").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when("the user clicks \"Rotation\"")]
fn click_mode_rotation(world: &mut ApplicationWorld) {
    let center = world.run("Rotation").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when("the user clicks \"Local\"")]
fn click_space_local(world: &mut ApplicationWorld) {
    let center = world.run("Local").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when("the user clicks \"View\"")]
fn click_space_view(world: &mut ApplicationWorld) {
    let center = world.run("View").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when("the user drags the rotation handle")]
fn drag_rotation_handle(world: &mut ApplicationWorld) {
    let tr = spatial_state(world).transform;
    let handle_world = rotation_y_handle_world(tr.triad_origin, tr.triad_axes);
    let from = project_model_pixel(world, handle_world);
    let to = [from[0] + 18, from[1] - 12];
    drag_pixel(world, from, to);
}

#[when("the user drags a square handle on the gizmo")]
fn drag_square_handle(world: &mut ApplicationWorld) {
    let tr = spatial_state(world).transform;
    let handle_world = plane_xy_handle_world(tr.triad_origin, tr.triad_axes);
    let from = project_model_pixel(world, handle_world);
    let to = [from[0] + 16, from[1] - 14];
    drag_pixel(world, from, to);
}

#[when("the user right-clicks the segment")]
fn right_click_segment(world: &mut ApplicationWorld) {
    right_click_first_segment(world);
}

#[when("the user clicks the red X control")]
fn click_red_x_control(world: &mut ApplicationWorld) {
    click_toolbar_control(world, "X");
}

#[when("the user clicks Locate")]
fn click_locate(world: &mut ApplicationWorld) {
    click_toolbar_control(world, "Locate");
}

#[when("the user clicks Orient")]
fn click_orient(world: &mut ApplicationWorld) {
    click_toolbar_control(world, "Orient");
}

#[when("the user clicks the endpoint of the second segment")]
fn click_second_segment_endpoint(world: &mut ApplicationWorld) {
    let px = project_model_pixel(world, BASELINE_POINTS_CM[2]);
    click_pixel(world, px);
}

#[when("the user clicks \"Y Axis\" in the model browser")]
fn click_y_axis_in_browser(world: &mut ApplicationWorld) {
    if !world.shows("Y Axis") {
        world.press_disclosure("Origin");
        world.pump(Vec::new());
    }
    let center = world.run_in_window("Model", "YAxis").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("an in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar remains visible")]
fn toolbar_visible(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(TOOLBAR_WINDOW).is_some(),
        "expected in-canvas 3D Transform toolbar to be visible"
    );
    assert!(spatial_state(world).transform.active);
}

#[then("the toolbar shows Mode set to \"All\"")]
#[then("Mode is set to \"All\"")]
fn toolbar_mode_all(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.mode,
        GuiSpatialTransformMode::All
    );
    assert!(world.window_text(TOOLBAR_WINDOW).contains("All"));
}

#[then("the toolbar shows Space set to \"World\"")]
#[then("Space is set to \"World\"")]
fn toolbar_space_world(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.space,
        GuiSpatialTransformSpace::World
    );
    assert!(world.window_text(TOOLBAR_WINDOW).contains("World"));
}

#[then("Locate and Orient are disabled before geometry is selected")]
#[then("Locate and Orient are disabled")]
fn locate_and_orient_disabled(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).transform.has_selection);
    let loc = world.run_in_window(TOOLBAR_WINDOW, "Locate");
    let ori = world.run_in_window(TOOLBAR_WINDOW, "Orient");
    assert!(loc.alpha < u8::MAX, "expected Locate disabled");
    assert!(ori.alpha < u8::MAX, "expected Orient disabled");
}

#[then("Locate and Orient become enabled")]
fn locate_and_orient_enabled(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).transform.has_selection);
    let loc = world.run_in_window(TOOLBAR_WINDOW, "Locate");
    let ori = world.run_in_window(TOOLBAR_WINDOW, "Orient");
    assert_eq!(loc.alpha, u8::MAX, "expected Locate enabled");
    assert_eq!(ori.alpha, u8::MAX, "expected Orient enabled");
}

#[then("the status prompt reads \"Select 3D sketch entities\"")]
fn status_prompt_select_entities(world: &mut ApplicationWorld) {
    assert_status_prompt(world, "Select 3D sketch entities");
}

#[then("the status prompt reads \"Select a dimension to reference the parameter\"")]
fn status_prompt_dim_ref(world: &mut ApplicationWorld) {
    assert_status_prompt(world, "Select a dimension to reference the parameter");
}

#[then("the status prompt reads \"Select point, line, arc, vertex, edge or face\"")]
fn status_prompt_locate(world: &mut ApplicationWorld) {
    assert_status_prompt(world, "Select point, line, arc, vertex, edge or face");
}

#[then(
    "the status prompt reads \"Orient triad axis direction to vertex, point, edge, line, axis, or plane normal\""
)]
fn status_prompt_orient(world: &mut ApplicationWorld) {
    assert_status_prompt(
        world,
        "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal",
    );
}

#[then("the available modes include \"All\", \"Translation\", and \"Rotation\"")]
fn modes_include_all_translation_rotation(world: &mut ApplicationWorld) {
    world.expect_text("All");
    world.expect_text("Translation");
    world.expect_text("Rotation");
}

#[then("the toolbar Mode value reads \"Translation\"")]
fn toolbar_mode_translation(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.mode,
        GuiSpatialTransformMode::Translation
    );
    assert!(world.window_text(TOOLBAR_WINDOW).contains("Translation"));
}

#[then("the toolbar Mode value reads \"Rotation\"")]
fn toolbar_mode_rotation(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.mode,
        GuiSpatialTransformMode::Rotation
    );
    assert!(world.window_text(TOOLBAR_WINDOW).contains("Rotation"));
}

#[then("the available spaces include \"World\", \"View\", and \"Local\"")]
fn spaces_include_world_view_local(world: &mut ApplicationWorld) {
    world.expect_text("World");
    world.expect_text("View");
    world.expect_text("Local");
}

#[then("the toolbar Space value reads \"Local\"")]
fn toolbar_space_local(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.space,
        GuiSpatialTransformSpace::Local
    );
    assert!(world.window_text(TOOLBAR_WINDOW).contains("Local"));
}

#[then("the toolbar Space value reads \"View\"")]
fn toolbar_space_view(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.space,
        GuiSpatialTransformSpace::View
    );
    assert!(world.window_text(TOOLBAR_WINDOW).contains("View"));
}

#[then("the transform command remains active")]
fn transform_remains_active(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).transform.active);
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
}

#[then("a three-axis transform gizmo appears around the selected geometry")]
fn three_axis_gizmo_appears(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).transform.gizmo_visible);
    assert!(
        has_three_axis_gizmo(world),
        "expected three-axis transform gizmo in viewport overlay"
    );
}

#[then("the drag tooltip says \"Drag to rotate\"")]
fn drag_tooltip_says_rotate(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.drag_tooltip.as_deref(),
        Some("Drag to rotate")
    );
    world.expect_text("Drag to rotate");
}

#[then("an inline angle input appears for the Y axis")]
fn inline_angle_input_y(world: &mut ApplicationWorld) {
    assert!(matches!(
        spatial_state(world).transform.inline_input,
        GuiSpatialTransformInlineInput::RotationY { .. }
    ));
    let text = world.window_text(INLINE_WINDOW);
    assert!(text.contains('Y'), "expected Y inline angle input, got {text:?}");
}

#[then("the input initially displays \"0.0\"")]
fn inline_input_displays_zero(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.inline_input,
        GuiSpatialTransformInlineInput::RotationY {
            value: "0.0".to_owned()
        }
    );
    assert!(world.window_text(INLINE_WINDOW).contains("0.0"));
}

#[then("the selected segment remains visibly selected")]
#[then("the source segment remains visibly selected")]
fn selected_segment_remains_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).transform.has_selection);
    assert!(
        has_blue_selected_segment(world),
        "expected selected segment to remain blue"
    );
}

#[then("inline coordinate inputs appear for the X and Y axes")]
fn inline_coord_inputs_xy(world: &mut ApplicationWorld) {
    assert!(matches!(
        spatial_state(world).transform.inline_input,
        GuiSpatialTransformInlineInput::PlaneXY { .. }
    ));
    let text = world.window_text(INLINE_WINDOW);
    assert!(
        text.contains('X') && text.contains('Y'),
        "expected X and Y inline inputs, got {text:?}"
    );
}

#[then("both inputs initially display \"0.0\"")]
fn both_inputs_display_zero(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.inline_input,
        GuiSpatialTransformInlineInput::PlaneXY {
            x: "0.0".to_owned(),
            y: "0.0".to_owned(),
        }
    );
    let text = world.window_text(INLINE_WINDOW);
    assert!(text.contains("0.0"), "expected 0.0 in inline inputs, got {text:?}");
}

#[then("the transform command ends")]
#[then("the transform toolbar closes")]
#[then("the transform command closes")]
fn transform_closes(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).transform.active);
    assert!(
        diagnostics::window_geometry(TOOLBAR_WINDOW).is_none(),
        "expected 3D Transform toolbar closed"
    );
}

#[then("the segment returns to its purple unselected appearance")]
fn segment_returns_purple(world: &mut ApplicationWorld) {
    assert!(!has_blue_selected_segment(world));
    assert!(
        has_purple_unselected_segments(world),
        "expected segments to return to purple unselected appearance"
    );
}

#[then("the adjacent context menu includes \"Repeat 3D Transform\"")]
fn context_menu_includes_repeat_transform(world: &mut ApplicationWorld) {
    world.expect_text("Repeat 3D Transform");
}

#[then("the sketch geometry remains unchanged")]
#[then("both segments remain unchanged")]
fn geometry_remains_unchanged(world: &mut ApplicationWorld) {
    assert_geometry_unchanged(world);
}

#[then("the transform gizmo is displayed at the picked endpoint")]
fn gizmo_at_picked_endpoint(world: &mut ApplicationWorld) {
    let origin = spatial_state(world).transform.triad_origin;
    let expected = BASELINE_POINTS_CM[2];
    for c in 0..3 {
        assert!(
            (origin[c] - expected[c]).abs() < 1e-6,
            "expected gizmo origin at {expected:?}, got {origin:?}"
        );
    }
    assert!(has_three_axis_gizmo(world));
}

#[then("an inline X coordinate field displays \"0.0\"")]
#[then("the inline X coordinate field displays \"0.0\"")]
fn inline_x_displays_zero(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).transform.inline_input,
        GuiSpatialTransformInlineInput::SingleX {
            value: "0.0".to_owned()
        }
    );
    let text = world.window_text(INLINE_WINDOW);
    assert!(
        text.contains('X') && text.contains("0.0"),
        "expected inline X field displaying 0.0, got {text:?}"
    );
}

#[then("the transform triad changes orientation")]
fn triad_changes_orientation(world: &mut ApplicationWorld) {
    let axes = spatial_state(world).transform.triad_axes;
    let world_axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert_ne!(axes, world_axes, "expected triad orientation to change");
    assert!(
        (axes[0][1] - 1.0).abs() < 1e-6,
        "expected triad primary axis aligned to Y Axis, got {:?}",
        axes[0]
    );
    assert!(has_three_axis_gizmo(world));
}
