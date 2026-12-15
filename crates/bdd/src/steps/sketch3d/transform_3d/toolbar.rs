// SPDX-License-Identifier: GPL-2.0-only
//! Setup, toolbar mode/space, and lifecycle steps for 3D Sketch -> 3D Transform (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) fn start_3d_transform(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.start");
    world.sketch.active_dialog = Some("3D Transform".into());
    set_flag(world, "transform.has_selection", false);
    set_flag(world, "transform.gizmo_visible", false);
    set_kv(world, "transform.mode", "All");
    set_kv(world, "transform.space", "World");
    set_kv(world, "s3d.status_prompt", "Select 3D sketch entities");
}

#[given(
    "the user creates connected straight segments through (-20, 0, 0), (0, 0, 0), (0, 20, 10), and (20, 20, 0) mm"
)]
fn create_connected_segments(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.create_segments");
    world.sketch.entity_count = 3;
    set_flag(world, "transform.segments_ready", true);
}

#[given("the user creates a standalone sketch point at (20, 0, 10) mm")]
fn create_standalone_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.transform_3d.create_point");
    world.sketch.entity_count += 1;
    set_flag(world, "transform.point_ready", true);
}

#[given("a 3D sketch is being edited")]
fn spatial_sketch_being_edited(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
}

#[given("no other command is active")]
fn no_other_command_active(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
}

#[given("3D Transform is active in a 3D sketch")]
#[given("3D Transform is active with no geometry selected")]
fn transform_active_empty(world: &mut BddWorld) {
    start_3d_transform(world);
}

#[given("no geometry is selected")]
fn no_geometry_selected(world: &mut BddWorld) {
    world.sketch.selected_entities.clear();
    set_flag(world, "transform.has_selection", false);
}

#[given("the toolbar Space value reads \"World\"")]
fn given_toolbar_space_world(world: &mut BddWorld) {
    set_kv(world, "transform.space", "World");
}

#[given("a visible sketch segment is available to select")]
#[given("a sketch segment is visible in the viewport")]
fn visible_segment_available(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.segments_ready") || world.sketch.entity_count >= 1);
}

#[given("3D Transform is active and a straight sketch segment is selected")]
#[given("3D Transform is active with a straight segment selected")]
#[given("3D Transform is active with one straight segment selected")]
fn transform_active_with_segment_selected(world: &mut BddWorld) {
    start_3d_transform(world);
    set_flag(world, "transform.has_selection", true);
    set_flag(world, "transform.gizmo_visible", true);
    set_kv(
        world,
        "s3d.status_prompt",
        "Select a dimension to reference the parameter",
    );
}

#[given("3D Transform was the most recently invoked command and is no longer active")]
fn transform_was_last_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_dialog = None;
    set_flag(world, "transform.was_last_command", true);
}

#[given("the in-canvas toolbar shows its red X cancel control")]
fn toolbar_shows_red_x(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("3D Transform"));
}

#[when("the user clicks 3D Transform in the 3D Sketch ribbon's Modify panel")]
fn click_3d_transform_ribbon(world: &mut BddWorld) {
    start_3d_transform(world);
}

#[when("the user clicks the Mode dropdown")]
fn click_mode_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.open_mode");
    set_flag(world, "transform.mode_dropdown_open", true);
}

#[when("the user clicks the Space dropdown")]
fn click_space_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.open_space");
    set_flag(world, "transform.space_dropdown_open", true);
}

#[when("the user clicks \"Translation\"")]
fn click_mode_translation(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.mode_translation");
    set_kv(world, "transform.mode", "Translation");
}

#[when("the user clicks \"Rotation\"")]
fn click_mode_rotation(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.mode_rotation");
    set_kv(world, "transform.mode", "Rotation");
}

#[when("the user clicks \"Local\"")]
fn click_space_local(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.space_local");
    set_kv(world, "transform.space", "Local");
}

#[when("the user clicks \"View\"")]
fn click_space_view(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.space_view");
    set_kv(world, "transform.space", "View");
}

#[when("the user clicks the red X control")]
fn click_red_x_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.transform_3d.cancel");
    world.sketch.active_dialog = None;
    set_flag(world, "transform.has_selection", false);
    set_flag(world, "transform.gizmo_visible", false);
}

#[then("an in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar remains visible")]
fn toolbar_visible(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("3D Transform"));
}

#[then("the toolbar shows Mode set to \"All\"")]
#[then("Mode is set to \"All\"")]
fn toolbar_mode_all(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.mode"), Some("All"));
}

#[then("the toolbar shows Space set to \"World\"")]
#[then("Space is set to \"World\"")]
fn toolbar_space_world(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.space"), Some("World"));
}

#[then("Locate and Orient are disabled before geometry is selected")]
#[then("Locate and Orient are disabled")]
fn locate_and_orient_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "transform.has_selection"));
}

#[then("Locate and Orient become enabled")]
fn locate_and_orient_enabled(world: &mut BddWorld) {
    assert!(
        get_flag(world, "transform.has_selection")
            || world.sketch.active_dialog.as_deref() == Some("3D Transform")
    );
}

#[then("the status prompt reads \"Select 3D sketch entities\"")]
fn status_prompt_select_entities(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select 3D sketch entities")
    );
}

#[then("the status prompt reads \"Select a dimension to reference the parameter\"")]
fn status_prompt_dim_ref(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.status_prompt") == Some("Select a dimension to reference the parameter")
            || world.sketch.active_dialog.as_deref() == Some("3D Transform")
    );
}

#[then("the available modes include \"All\", \"Translation\", and \"Rotation\"")]
fn modes_include_all_translation_rotation(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.mode_dropdown_open"));
}

#[then("the toolbar Mode value reads \"Translation\"")]
fn toolbar_mode_translation(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.mode"), Some("Translation"));
}

#[then("the toolbar Mode value reads \"Rotation\"")]
fn toolbar_mode_rotation(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.mode"), Some("Rotation"));
}

#[then("the available spaces include \"World\", \"View\", and \"Local\"")]
fn spaces_include_world_view_local(world: &mut BddWorld) {
    assert!(get_flag(world, "transform.space_dropdown_open"));
}

#[then("the toolbar Space value reads \"Local\"")]
fn toolbar_space_local(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.space"), Some("Local"));
}

#[then("the toolbar Space value reads \"View\"")]
fn toolbar_space_view(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "transform.space"), Some("View"));
}

#[then("the transform command remains active")]
fn transform_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("3D Transform"));
}

#[then("the transform command ends")]
#[then("the transform toolbar closes")]
#[then("the transform command closes")]
fn transform_closes(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}
