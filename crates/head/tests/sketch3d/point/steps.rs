// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Point (`sketch3d/point`).
#[path = "helpers.rs"]
mod helpers;
#[path = "selection.rs"]
mod selection;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[when("the user clicks Point in the 3D Sketch ribbon's Draw panel")]
#[when("the user starts Point from the 3D Sketch ribbon")]
fn click_point_in_ribbon(world: &mut ApplicationWorld) {
    click_ribbon_button(world, "Point");
    assert!(
        spatial_state(world).point.active,
        "expected Point button in Draw panel to activate Point placement"
    );
}

#[then("point placement becomes active")]
fn point_placement_becomes_active(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).point.active);
}

#[then("an XYZ triad is visible in the viewport")]
#[then("the Point placement triad appears")]
fn xyz_triad_is_visible(world: &mut ApplicationWorld) {
    assert!(
        triad_visible(world),
        "expected XYZ placement triad in viewport"
    );
}

#[when("the user clicks a location in the viewport")]
#[when("the user clicks a free viewport location")]
fn click_first_viewport_location(world: &mut ApplicationWorld) {
    frame_front_view(world);
    click_model_point(world, POINT_A);
}

#[when("the user clicks another location in the viewport")]
#[when("the user clicks another free viewport location")]
#[when("the user clicks a second free viewport location")]
fn click_second_viewport_location(world: &mut ApplicationWorld) {
    click_model_point(world, POINT_B);
}

#[then("dynamic X, Y, and Z coordinate fields appear in millimeters near the pointer")]
#[then("dynamic X, Y, and Z coordinate fields appear in millimeters beside the pointer")]
fn dynamic_xyz_fields_appear(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.dynamic_input_enabled && st.point.coords_visible);
    world.expect_text("X:");
    world.expect_text("Y:");
    world.expect_text("Z:");
    world.expect_text("mm");
}

#[then("no dynamic X, Y, or Z coordinate fields appear beside the pointer")]
#[then("no dynamic X, Y, or Z coordinate fields are displayed")]
fn no_dynamic_xyz_fields_appear(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.point.coords_visible || !st.dynamic_input_enabled);
    assert!(!world.text().contains("X:"));
}

#[then("a point marker appears at that location")]
fn first_point_marker_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pts = free_points(&sketch);
    assert!(!pts.is_empty(), "expected at least one placed point");
    let pt = pts.last().expect("placed point");
    assert!(!marker_axes_near(world, pt.position).is_empty());
}

#[then("a second point marker appears at that location")]
#[then("another point marker appears at that location")]
fn second_point_marker_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pts = free_points(&sketch);
    assert!(pts.len() >= 2, "expected at least two placed points");
    let pt = pts.last().expect("second placed point");
    assert!(!marker_axes_near(world, pt.position).is_empty());
}

#[then("both point markers remain visible in the sketch")]
fn both_point_markers_remain_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pts = free_points(&sketch);
    assert!(pts.len() >= 2, "expected at least two points in sketch");
    for pt in &pts[pts.len() - 2..] {
        assert!(!marker_axes_near(world, pt.position).is_empty());
    }
}

#[when(expr = "the user types {string} in the active X coordinate field and presses Tab")]
fn type_x_and_tab(world: &mut ApplicationWorld, value: String) {
    assert_eq!(spatial_state(world).point.coord_focus, 0);
    type_digits(world, &value);
    press_key(world, ViewportPhysicalKey::Tab);
}

#[then("the X field displays 10.000 mm with a lock glyph")]
fn x_field_locked_10mm(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(st.point.coord_text[0], "10.000 mm");
    assert!(st.point.coord_locked[0]);
    world.expect_text("10.000 mm [Locked]");
}

#[then("focus moves to the Y field")]
fn focus_moves_to_y(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).point.coord_focus, 1);
}

#[when(expr = "the user types {string} in the active Y coordinate field and presses Tab")]
fn type_y_and_tab(world: &mut ApplicationWorld, value: String) {
    assert_eq!(spatial_state(world).point.coord_focus, 1);
    type_digits(world, &value);
    press_key(world, ViewportPhysicalKey::Tab);
}

#[then("the Y field displays 20.000 mm with a lock glyph")]
fn y_field_locked_20mm(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(st.point.coord_text[1], "20.000 mm");
    assert!(st.point.coord_locked[1]);
    world.expect_text("20.000 mm [Locked]");
}

#[then("focus moves to the Z field")]
fn focus_moves_to_z(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).point.coord_focus, 2);
}

#[when(expr = "the user types {string} in the active Z coordinate field and presses Return")]
fn type_z_and_return(world: &mut ApplicationWorld, value: String) {
    assert_eq!(spatial_state(world).point.coord_focus, 2);
    type_digits(world, &value);
    press_key(world, ViewportPhysicalKey::Enter);
}

#[then("a point is accepted at the entered XYZ values")]
fn point_accepted_at_entered_xyz(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let expected = [1.0, 2.0, 0.5]; // 10mm, 20mm, 5mm in internal cm
    assert!(
        sketch
            .points()
            .iter()
            .any(|pt| dist3(pt.position, expected) < 1e-3),
        "expected point at (10, 20, 5) mm, got {:?}",
        sketch.points()
    );
}

#[then("the coordinate fields return to the pointer location")]
fn coords_return_to_pointer_location(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.point.active && st.point.coords_visible);
    assert_eq!(st.point.coord_focus, 0);
    assert_eq!(st.point.coord_locked, [false; 3]);
    assert!(st.point.coord_text.iter().all(|s| s.is_empty()));
}

#[when("the user presses Escape before clicking a viewport location")]
#[when("the user presses Escape without placing another point")]
fn escape_before_placing(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
}

#[then("Point placement ends without creating a point")]
fn point_placement_ends_no_point(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).point.active);
    assert!(active_spatial_sketch(world).points().is_empty());
}

#[then("the placement triad disappears")]
fn placement_triad_disappears(world: &mut ApplicationWorld) {
    assert!(
        !triad_visible(world),
        "expected placement triad to disappear"
    );
}

#[given("the 3D Sketch ribbon is visible and no command is active")]
#[given("a 3D sketch is active")]
fn sketch3d_active_no_command(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    dispatch_spatial(world, GuiSpatialSketchAction::CancelLine);
}

#[when("the user hovers over the Center Point control in the 3D Sketch ribbon's Format panel")]
fn hover_center_point_control(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "CenterPoint")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then(expr = "the tooltip is titled {string}")]
fn tooltip_titled(world: &mut ApplicationWorld, title: String) {
    world.expect_text(&title);
}

#[then(
    "the tooltip explains that the Point command creates a sketch point or center point according to the Center Point switch"
)]
fn tooltip_explains_switch(world: &mut ApplicationWorld) {
    world
        .expect_text("creates a sketch point or center point according to the Center Point switch");
}

#[then(
    "the tooltip states that the switch also applies to points imported from Excel and that center points serve as hole locations"
)]
fn tooltip_states_excel_and_hole(world: &mut ApplicationWorld) {
    world.expect_text("imported from Excel");
    world.expect_text("hole locations");
}

#[then(
    "the tooltip states that selecting an existing point and reversing the switch changes that point's type"
)]
fn tooltip_states_reversing_changes_type(world: &mut ApplicationWorld) {
    world.expect_text(
        "Selecting an existing point and reversing the switch changes that point's type",
    );
}

#[given("a 3D sketch is active and the Center Point control is in its neutral state")]
#[given("the Center Point control is in its neutral state")]
fn center_point_neutral_state(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    if spatial_state(world).point.center_point_mode {
        dispatch_spatial(world, GuiSpatialSketchAction::ToggleCenterPointMode);
    }
    assert!(!spatial_state(world).point.center_point_mode);
}

#[when("the user clicks the Center Point control")]
#[when("the user clicks the Center Point control again")]
fn click_center_point_control(world: &mut ApplicationWorld) {
    click_ribbon_button(world, "CenterPoint");
}

#[then("the Center Point control appears highlighted")]
fn center_point_control_highlighted(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).point.center_point_mode);
}

#[then("the highlighted appearance clears")]
#[then("the Center Point control returns to its neutral state")]
fn center_point_control_neutral(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).point.center_point_mode);
}

#[then("a small square sketch point marker remains at the location")]
fn small_square_marker_remains(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pt = free_points(&sketch)
        .into_iter()
        .last()
        .expect("sketch point");
    assert!(!sketch.is_center_point(pt.id));
    let segs = marker_axes_near(world, pt.position);
    assert_eq!(
        segs.len(),
        4,
        "expected 4-segment small square sketch point marker"
    );
}

#[then("a cross-shaped center point marker remains at the location")]
fn cross_shaped_marker_remains(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pt = free_points(&sketch)
        .into_iter()
        .last()
        .expect("center point");
    assert!(sketch.is_center_point(pt.id));
    let segs = marker_axes_near(world, pt.position);
    assert_eq!(
        segs.len(),
        3,
        "expected 3-arm cross-shaped center point marker"
    );
}

#[when("the user right-clicks unoccupied viewport space")]
fn right_click_unoccupied_viewport(world: &mut ApplicationWorld) {
    right_click_empty_viewport(world);
}

#[then("the sketch context menu appears")]
fn sketch_context_menu_appears(world: &mut ApplicationWorld) {
    world.expect_text("Dynamic Dimension");
    world.expect_text("Finish 3D Sketch");
}

#[when("the user clicks Dynamic Dimension in the sketch context menu")]
fn click_dynamic_dimension_in_menu(world: &mut ApplicationWorld) {
    click_popup_item(world, "Dynamic Dimension");
}

#[then("the context menu shows Dynamic Dimension as checked")]
fn context_menu_shows_dynamic_dimension_checked(world: &mut ApplicationWorld) {
    world.expect_text("Dynamic Dimension");
    assert!(spatial_state(world).dynamic_input_enabled);
}

#[then("Dynamic Dimension is disabled again")]
fn dynamic_dimension_disabled_again(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).dynamic_input_enabled);
}

#[given(
    "one point has just been accepted with Point in this session and no later sketch operation has occurred"
)]
fn one_point_just_accepted(world: &mut ApplicationWorld) {
    frame_front_view(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartPoint);
    click_model_point(world, POINT_A);
    press_key(world, ViewportPhysicalKey::Escape);
}

#[given(
    "the active 3D sketch contains one accepted point created by the immediately preceding Point placement in this session"
)]
fn active_sketch_has_one_accepted_point(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(free_points(&sketch).len(), 1);
}

#[then("the accepted point marker disappears")]
fn accepted_point_disappears(world: &mut ApplicationWorld) {
    assert!(free_points(&active_spatial_sketch(world)).is_empty());
    assert!(marker_axes_near(world, POINT_A).is_empty());
}

#[then("the point marker returns at its prior location")]
fn point_marker_returns(world: &mut ApplicationWorld) {
    let pts = free_points(&active_spatial_sketch(world));
    assert_eq!(pts.len(), 1);
    assert!(dist3(pts[0].position, POINT_A) < 0.2);
    assert!(!marker_axes_near(world, pts[0].position).is_empty());
}

#[given("the user creates and edits 3D Sketch1 and creates two distinct parallel straight curves")]
fn create_sketch_with_two_parallel_curves(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front_view(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, UPPER_A);
    click_model_point(world, UPPER_B);
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, LOWER_A);
    click_model_point(world, LOWER_B);
    press_key(world, ViewportPhysicalKey::Escape);
}

#[given("the user selects Front view")]
fn select_front_view(world: &mut ApplicationWorld) {
    frame_front_view(world);
}

#[given("the fixture contains two parallel straight curves in 3D Sketch1")]
fn fixture_has_two_parallel_curves(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[given("the upper curve has a visible endpoint in the Front view")]
fn upper_curve_has_visible_endpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("upper curve");
    let (a, _) = sketch.line_endpoints(line).expect("upper endpoints");
    assert!(dist3(a, UPPER_A) < 0.25);
}

#[given(regex = r"^Snap Object is (enabled|disabled)$")]
fn set_snap_object_state(world: &mut ApplicationWorld, state: String) {
    let enabled = state == "enabled";
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleSnapObject(enabled));
    assert_eq!(spatial_state(world).snap_object, enabled);
}

#[when("the user clicks the visible endpoint of the upper curve")]
fn click_upper_curve_endpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("upper curve");
    let (a, _) = sketch.line_endpoints(line).expect("upper endpoints");
    click_model_point(world, a);
}

#[then("Point placement ends")]
fn point_placement_ends(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(
            !world.app().owner.placement_active() && world.state().sketch_at_ready,
            "expected 2D Point placement to end"
        );
        return;
    }
    assert!(!spatial_state(world).point.active);
}

#[then("a pick cue remains at the endpoint")]
fn pick_cue_remains_at_endpoint(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).pick_cue.is_some());
}

#[then(expr = "the cue identifies {string}")]
fn cue_identifies(world: &mut ApplicationWorld, expected: String) {
    assert_eq!(
        spatial_state(world).pick_cue.as_deref(),
        Some(expected.as_str())
    );
    world.expect_text(&expected);
}
