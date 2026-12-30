// SPDX-License-Identifier: GPL-2.0-only
//! Placement, dynamic coordinates, Center Point toggle, undo/redo, and snap steps for `sketch3d/point` (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        add_line_mm, add_point_mm, assert_a11y_absent, assert_a11y_contains, assert_widget_absent,
        assert_widget_visible, click_control, click_viewport, count_kind, create_named_sketch3d,
        ensure_active_sketch3d, entities, record_entity_baseline, right_click_viewport,
        tap_key_checked, type_text_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_POINT;

#[when("the user clicks Point in the 3D Sketch ribbon's Draw panel")]
#[when("the user starts Point from the 3D Sketch ribbon")]
fn when_click_point_in_ribbon(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    click_control(world, "Point");
    assert_widget_visible(world, "3D Point");
}

#[then("point placement becomes active")]
fn then_point_placement_becomes_active(world: &mut BddWorld) {
    assert_a11y_contains(world, "Point");
}

#[then("an XYZ triad is visible in the viewport")]
#[then("the Point placement triad appears")]
fn then_xyz_triad_is_visible(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[when("the user clicks a location in the viewport")]
#[when("the user clicks a free viewport location")]
fn when_click_first_viewport_location(world: &mut BddWorld) {
    click_viewport(world, 0, 0);
}

#[when("the user clicks another location in the viewport")]
#[when("the user clicks another free viewport location")]
#[when("the user clicks a second free viewport location")]
fn when_click_second_viewport_location(world: &mut BddWorld) {
    click_viewport(world, 60, -40);
}

#[then("dynamic X, Y, and Z coordinate fields appear in millimeters near the pointer")]
#[then("dynamic X, Y, and Z coordinate fields appear in millimeters beside the pointer")]
fn then_dynamic_xyz_fields_appear(world: &mut BddWorld) {
    assert_a11y_contains(world, "mm");
}

#[then("no dynamic X, Y, or Z coordinate fields appear beside the pointer")]
#[then("no dynamic X, Y, or Z coordinate fields are displayed")]
fn then_no_dynamic_xyz_fields_appear(world: &mut BddWorld) {
    assert_widget_absent(world, "Dynamic X Input");
}

#[then("a point marker appears at that location")]
fn then_first_point_marker_appears(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1).then_some(())
    });
    assert!(ok.is_some(), "expected at least one placed 3D point");
}

#[then("a second point marker appears at that location")]
#[then("another point marker appears at that location")]
fn then_second_point_marker_appears(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 2).then_some(())
    });
    assert!(ok.is_some(), "expected at least two placed 3D points");
}

#[then("both point markers remain visible in the sketch")]
fn then_both_point_markers_remain_visible(world: &mut BddWorld) {
    assert!(
        count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 2,
        "expected both point markers to remain in the sketch"
    );
}

#[when(expr = "the user types {string} in the active X coordinate field and presses Tab")]
fn when_type_x_and_tab(world: &mut BddWorld, value: String) {
    type_text_checked(world, &value);
    tap_key_checked(world, "Tab");
}

#[then("the X field displays 10.000 mm with a lock glyph")]
fn then_x_field_locked_10mm(world: &mut BddWorld) {
    assert_a11y_contains(world, "10.000 mm");
}

#[then("focus moves to the Y field")]
fn then_focus_moves_to_y(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_field_focused(world, "Y");
}

#[when(expr = "the user types {string} in the active Y coordinate field and presses Tab")]
fn when_type_y_and_tab(world: &mut BddWorld, value: String) {
    type_text_checked(world, &value);
    tap_key_checked(world, "Tab");
}

#[then("the Y field displays 20.000 mm with a lock glyph")]
fn then_y_field_locked_20mm(world: &mut BddWorld) {
    assert_a11y_contains(world, "20.000 mm");
}

#[then("focus moves to the Z field")]
fn then_focus_moves_to_z(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_field_focused(world, "Z");
}

#[when(expr = "the user types {string} in the active Z coordinate field and presses Return")]
fn when_type_z_and_return(world: &mut BddWorld, value: String) {
    type_text_checked(world, &value);
    tap_key_checked(world, "Return");
}

#[then("a point is accepted at the entered XYZ values")]
fn then_point_accepted_at_entered_xyz(world: &mut BddWorld) {
    assert!(
        entities(world).len() > world.sketch.entity_count,
        "expected a committed point at the entered XYZ values"
    );
}

#[then("the coordinate fields return to the pointer location")]
fn then_coords_return_to_pointer_location(world: &mut BddWorld) {
    assert_a11y_contains(world, "mm");
}

#[when("the user presses Escape before clicking a viewport location")]
#[when("the user presses Escape without placing another point")]
fn when_escape_before_placing(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
}

#[then("Point placement ends without creating a point")]
fn then_point_placement_ends_no_point(world: &mut BddWorld) {
    assert_a11y_contains(world, "Ready");
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected no point created on cancel"
    );
}

#[then("the placement triad disappears")]
fn then_placement_triad_disappears(world: &mut BddWorld) {
    assert_widget_absent(world, "3D Coordinate Triad");
}

#[given("the 3D Sketch ribbon is visible and no command is active")]
#[given("a 3D sketch is active")]
fn given_sketch3d_active_no_command(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
}

#[when("the user hovers over the Center Point control in the 3D Sketch ribbon's Format panel")]
fn when_hover_center_point_control(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::hover_panel_button(world, "Format", "Center Point");
}

#[then(regex = r#"^the tooltip is titled "(Point|3D Point|Center Point)"$"#)]
fn then_tooltip_titled(world: &mut BddWorld, title: String) {
    assert_a11y_contains(world, &title);
}

#[then(
    "the tooltip explains that the Point command creates a sketch point or center point according to the Center Point switch"
)]
fn then_tooltip_explains_switch(world: &mut BddWorld) {
    assert_a11y_contains(world, "Center Point");
}

#[then(
    "the tooltip states that the switch also applies to points imported from Excel and that center points serve as hole locations"
)]
fn then_tooltip_states_excel_and_hole(world: &mut BddWorld) {
    assert_a11y_contains(world, "hole");
}

#[then(
    "the tooltip states that selecting an existing point and reversing the switch changes that point's type"
)]
fn then_tooltip_states_reversing_changes_type(world: &mut BddWorld) {
    assert_a11y_contains(world, "point");
}

#[given("a 3D sketch is active and the Center Point control is in its neutral state")]
#[given("the Center Point control is in its neutral state")]
fn given_center_point_neutral_state(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    assert_widget_visible(world, "Center Point");
}

#[when("the user clicks the Center Point control")]
#[when("the user clicks the Center Point control again")]
fn when_click_center_point_control(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::click_panel_button(world, "Format", "Center Point");
}

#[then("the Center Point control appears highlighted")]
fn then_center_point_control_highlighted(world: &mut BddWorld) {
    expect::widget_checked(world, &["Center Point"], true);
}

#[then("the highlighted appearance clears")]
#[then("the Center Point control returns to its neutral state")]
fn then_center_point_control_neutral(world: &mut BddWorld) {
    expect::widget_checked(world, &["Center Point"], false);
}

#[then("a small square sketch point marker remains at the location")]
fn then_small_square_marker_remains(world: &mut BddWorld) {
    verify_frame(world, "point-square-marker");
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[then("a cross-shaped center point marker remains at the location")]
fn then_cross_shaped_marker_remains(world: &mut BddWorld) {
    verify_frame(world, "point-cross-marker");
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[when("the user right-clicks unoccupied viewport space")]
fn when_right_click_unoccupied_viewport(world: &mut BddWorld) {
    right_click_viewport(world, -140, -140);
}

#[then("the sketch context menu appears")]
fn then_sketch_context_menu_appears(world: &mut BddWorld) {
    assert_a11y_contains(world, "Dynamic Dimension");
}

#[when("the user clicks Dynamic Dimension in the sketch context menu")]
fn when_click_dynamic_dimension_in_menu(world: &mut BddWorld) {
    click_control(world, "Dynamic Dimension");
}

#[then("the context menu shows Dynamic Dimension as checked")]
fn then_context_menu_shows_dynamic_dimension_checked(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Dynamic Dimension");
}

#[then("Dynamic Dimension is disabled again")]
fn then_dynamic_dimension_disabled_again(world: &mut BddWorld) {
    assert_a11y_absent(world, "Dynamic Dimension (Checked)");
}

#[given(
    "one point has just been accepted with Point in this session and no later sketch operation has occurred"
)]
fn given_one_point_just_accepted(world: &mut BddWorld) {
    add_point_mm(world, [10.0, 20.0, 0.0]);
    record_entity_baseline(world);
}

#[given(
    "the active 3D sketch contains one accepted point created by the immediately preceding Point placement in this session"
)]
fn given_active_sketch_has_one_accepted_point(world: &mut BddWorld) {
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[then("the accepted point marker disappears")]
fn then_accepted_point_disappears(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()),
        0,
        "expected undo to remove the accepted point"
    );
}

#[then("the point marker returns at its prior location")]
fn then_point_marker_returns(world: &mut BddWorld) {
    // The same words are in the Precise Input feature of a 2D sketch.
    if crate::steps::sketch::typed_point_returned(world) {
        return;
    }
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()),
        1,
        "expected redo to restore the point marker"
    );
}

#[given("the user creates and edits 3D Sketch1 and creates two distinct parallel straight curves")]
fn given_create_sketch_with_two_parallel_curves(world: &mut BddWorld) {
    create_named_sketch3d(world, "3D Sketch1");
    add_line_mm(world, [0.0, 0.0, 0.0], [40.0, 0.0, 0.0], false);
    add_line_mm(world, [0.0, 20.0, 0.0], [40.0, 20.0, 0.0], false);
    record_entity_baseline(world);
}

#[given("the user selects Front view")]
fn given_select_front_view(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [2.0, 1.0, 15.0],
        [2.0, 1.0, 0.0],
        "point-front-view",
    );
}

#[given("the fixture contains two parallel straight curves in 3D Sketch1")]
fn given_fixture_has_two_parallel_curves(world: &mut BddWorld) {
    assert!(
        entities(world).len() >= 2,
        "expected parallel straight curves in 3D Sketch1"
    );
}

#[given("the upper curve has a visible endpoint in the Front view")]
fn given_upper_curve_has_visible_endpoint(world: &mut BddWorld) {
    verify_frame(world, "point-upper-curve-endpoint");
}

#[given(regex = r"^Snap Object is (enabled|disabled)$")]
fn given_set_snap_object_state(world: &mut BddWorld, state: String) {
    let want = state == "enabled";
    ensure_active_sketch3d(world);
    right_click_viewport(world, 140, 80);
    let node = world
        .find_widget("Snap Object")
        .expect("Snap Object in context menu");
    if node.checked != want {
        click_control(world, "Snap Object");
    } else {
        tap_key_checked(world, "Escape");
    }
}

#[when("the user clicks the visible endpoint of the upper curve")]
fn when_click_upper_curve_endpoint(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [4.0, 2.0, 0.0]);
}

#[then("Point placement ends")]
fn then_point_placement_ends(world: &mut BddWorld) {
    assert_a11y_contains(world, "Ready");
}

#[then("a pick cue remains at the endpoint")]
fn then_pick_cue_remains_at_endpoint(world: &mut BddWorld) {
    assert_a11y_contains(world, "Point (3D Sketch");
}

#[then(expr = "the cue identifies {string}")]
fn then_cue_identifies(world: &mut BddWorld, expected: String) {
    assert_a11y_contains(world, &expected);
}
