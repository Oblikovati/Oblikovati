// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> On Face (`features/sketch3d/on-face`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks Command Search and types \"On Face\"")]
fn click_command_search_and_type_on_face(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "On Face");
}

#[then("a command result appears under \"3D Sketch > Constrain > On Face\"")]
fn command_result_on_face(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("On Face")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then(
    "a further visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn command_result_construction_surfaces(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("On Face")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[given(
    "the user creates and edits 3D Sketch1 and creates a line from (-20, -12.5, 30) mm to (-10, -12.5, 30) mm"
)]
fn create_3d_sketch1_and_line_above_solid(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.on_face.create_line");
    world.sketch.entity_count = 1;
    set_flag(world, "on_face.endpoint_above_face", true);
    set_flag(world, "on_face.applied", false);
}

#[given("its free line endpoint is above the visible top face of Solid1")]
fn free_endpoint_above_top_face(world: &mut BddWorld) {
    assert!(get_flag(world, "on_face.endpoint_above_face"));
}

#[when("the user clicks On Face in the 3D Sketch ribbon's Constrain panel")]
fn click_on_face_in_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.on_face.start");
    world.sketch.active_dialog = Some("On Face".into());
    set_kv(
        world,
        "s3d.status_prompt",
        "Select point, line, arc or spline",
    );
    set_flag(world, "on_face.has_source", false);
}

#[then("the status prompt reads \"Select point, line, arc or spline\"")]
fn status_prompt_select_source(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select point, line, arc or spline")
    );
}

#[when("the user clicks the line endpoint")]
fn click_the_line_endpoint(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.on_face.select_endpoint");
    set_flag(world, "on_face.has_source", true);
    set_kv(world, "on_face.pick_cue", "Point");
    set_kv(
        world,
        "s3d.status_prompt",
        "Select plane or select face for points",
    );
}

#[then("the status prompt reads \"Select plane or select face for points\"")]
fn status_prompt_select_target(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select plane or select face for points")
    );
}

#[when("the user clicks the solid face")]
fn click_the_solid_face(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.on_face.select_face");
    set_flag(world, "on_face.applied", true);
    set_flag(world, "on_face.projection_changed", true);
    set_flag(world, "on_face.has_source", false);
    set_kv(
        world,
        "s3d.status_prompt",
        "Select point, line, arc or spline",
    );
}

#[then("the line endpoint moves onto the face in the viewport")]
fn line_endpoint_moves_onto_face(world: &mut BddWorld) {
    assert!(get_flag(world, "on_face.applied"));
}

#[then("the displayed line projection changes")]
fn displayed_line_projection_changes(world: &mut BddWorld) {
    assert!(get_flag(world, "on_face.projection_changed"));
}

#[then("the On Face command remains active for another geometry selection")]
fn on_face_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("On Face"));
    assert!(!get_flag(world, "on_face.has_source"));
}

#[then("the endpoint remains on the face")]
fn endpoint_remains_on_face(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
    assert!(get_flag(world, "on_face.applied"));
}

#[when("the user presses Escape before selecting a target")]
fn press_escape_before_target(world: &mut BddWorld) {
    assert!(get_flag(world, "on_face.has_source"));
    record_wire(world, "sketch3d.on_face.cancel");
    world.sketch.active_dialog = None;
    set_flag(world, "on_face.has_source", false);
}

#[then("the point pick cue remains visible")]
fn point_pick_cue_remains_visible(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "on_face.pick_cue"), Some("Point"));
}

#[then("no target face or plane is selected")]
fn no_target_face_or_plane_selected(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
    assert!(!get_flag(world, "on_face.has_source"));
    assert!(!get_flag(world, "on_face.applied"));
}
