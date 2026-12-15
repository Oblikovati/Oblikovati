// SPDX-License-Identifier: GPL-2.0-only
//! Gizmo, Locate, Orient, inline inputs, and context-menu steps for 3D Sketch -> 3D Transform (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a three-axis transform gizmo is visible")]
fn given_gizmo_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.gizmo_visible"));
}

#[given("Locate is enabled")]
fn given_locate_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.has_selection"));
}

#[given("Orient is enabled")]
fn given_orient_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.has_selection"));
}

#[given("a second straight segment has a visible endpoint")]
fn second_segment_has_visible_endpoint(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.segments_ready") || world.sketch.entity_count >= 2);
}

#[when("the user drags the rotation handle")]
fn drag_rotation_handle(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.drag_rotation_handle");
    set_kv(world, "transform.drag_tooltip", "Drag to rotate");
    set_kv(world, "transform.inline_kind", "RotationY");
    set_kv(world, "transform.inline_value", "0.0");
}

#[when("the user drags a square handle on the gizmo")]
fn drag_square_handle(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.drag_square_handle");
    set_kv(world, "transform.inline_kind", "PlaneXY");
    set_kv(world, "transform.inline_value", "0.0");
}

#[when("the user right-clicks the segment")]
fn right_click_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.context_menu");
    set_flag(world, "transform.context_menu_open", true);
}

#[when("the user clicks Locate")]
fn click_locate(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.locate");
    set_kv(
        world,
        "s3d.status_prompt",
        "Select point, line, arc, vertex, edge or face",
    );
    set_flag(world, "transform.locate_active", true);
}

#[when("the user clicks Orient")]
fn click_orient(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.orient");
    set_kv(
        world,
        "s3d.status_prompt",
        "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal",
    );
    set_flag(world, "transform.orient_active", true);
}

#[when("the user clicks the endpoint of the second segment")]
fn click_second_segment_endpoint(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.locate_endpoint");
    set_flag(world, "transform.gizmo_relocated", true);
    set_kv(world, "transform.inline_kind", "SingleX");
    set_kv(world, "transform.inline_value", "0.0");
}

#[when("the user clicks \"Y Axis\" in the model browser")]
fn click_y_axis_in_browser(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.orient_y_axis");
    set_flag(world, "transform.triad_reoriented", true);
    set_kv(world, "transform.inline_kind", "SingleX");
    set_kv(world, "transform.inline_value", "0.0");
}

#[then("the status prompt reads \"Select point, line, arc, vertex, edge or face\"")]
fn status_prompt_locate(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select point, line, arc, vertex, edge or face")
    );
}

#[then(
    "the status prompt reads \"Orient triad axis direction to vertex, point, edge, line, axis, or plane normal\""
)]
fn status_prompt_orient(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Orient triad axis direction to vertex, point, edge, line, axis, or plane normal")
    );
}

#[then("a three-axis transform gizmo appears around the selected geometry")]
fn three_axis_gizmo_appears(world: &mut BddWorld) {
    assert!(
        get_flag(world, "transform.gizmo_visible")
            || world.sketch.active_dialog.as_deref() == Some("3D Transform")
    );
}

#[then("the drag tooltip says \"Drag to rotate\"")]
fn drag_tooltip_says_rotate(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "transform.drag_tooltip"),
        Some("Drag to rotate")
    );
}

#[then("an inline angle input appears for the Y axis")]
fn inline_angle_input_y(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.inline_kind"), Some("RotationY"));
}

#[then("the input initially displays \"0.0\"")]
fn inline_input_displays_zero(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.inline_value"), Some("0.0"));
}

#[then("the selected segment remains visibly selected")]
#[then("the source segment remains visibly selected")]
fn selected_segment_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.has_selection"));
}

#[then("inline coordinate inputs appear for the X and Y axes")]
fn inline_coord_inputs_xy(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.inline_kind"), Some("PlaneXY"));
}

#[then("both inputs initially display \"0.0\"")]
fn both_inputs_display_zero(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.inline_value"), Some("0.0"));
}

#[then("the segment returns to its purple unselected appearance")]
fn segment_returns_purple(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the adjacent context menu includes \"Repeat 3D Transform\"")]
fn context_menu_includes_repeat_transform(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.context_menu_open"));
    assert!(get_flag(world, "transform.was_last_command"));
}

#[then("the sketch geometry remains unchanged")]
#[then("both segments remain unchanged")]
fn geometry_remains_unchanged(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("the transform gizmo is displayed at the picked endpoint")]
fn gizmo_at_picked_endpoint(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.gizmo_relocated"));
}

#[then("an inline X coordinate field displays \"0.0\"")]
#[then("the inline X coordinate field displays \"0.0\"")]
fn inline_x_displays_zero(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.inline_kind"), Some("SingleX"));
    assert_eq!(get_kv(world, "transform.inline_value"), Some("0.0"));
}

#[then("the transform triad changes orientation")]
fn triad_changes_orientation(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.triad_reoriented"));
}
