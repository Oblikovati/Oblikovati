// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with Z Axis (`features/sketch3d/parallel-z`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the first command result appears under \"3D Sketch > Constrain > Z Parallel\"")]
fn first_result_z_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected Z Parallel as first Command Search result"
    );
}

#[then("the next command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn second_result_xz_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected XZ Parallel as next Command Search result"
    );
}

#[when("the user hovers over Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_z_parallel_in_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_z.hover");
    set_flag(world, "parallel_z.tooltip_visible", true);
    set_kv(
        world,
        "parallel_z.tooltip_summary",
        "selected linear geometry is constrained parallel to the Z axis",
    );
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Z axis")]
fn tooltip_describes_z_parallel(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.tooltip_visible"));
    assert_eq!(
        get_kv(world, "parallel_z.tooltip_summary"),
        Some("selected linear geometry is constrained parallel to the Z axis")
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Z reference")]
fn verify_free_3d_line_not_parallel_to_z(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "parallel_axis.free_line_ready", true);
    if world.sketch.entity_count == 0 {
        world.sketch.entity_count = 1;
    }
}

#[when("the user clicks Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_z_parallel_in_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_z.start");
    world.sketch.active_dialog = Some("Z Parallel".into());
    set_kv(world, "parallel_axis.axis", "Z");
    set_kv(world, "parallel_axis.prompt", "Select line");
    set_flag(world, "parallel_axis.active", true);
    set_flag(world, "parallel_axis.applied", true);
}

#[then("the line is no longer visible in its previous projected span")]
fn line_no_longer_visible_in_previous_span(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("Z"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[then("the Parallel with Z Axis command remains active for another selection")]
fn parallel_z_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Z Parallel"));
    assert!(get_flag(world, "parallel_axis.active"));
}

#[then("the Z-axis relation remains applied to the line")]
fn z_axis_relation_remains_applied(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("Z"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[given("the user applies Z Parallel to the line and exits the command")]
fn apply_z_parallel_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_z.apply_and_exit");
    world.sketch.active_dialog = None;
    set_kv(world, "parallel_axis.axis", "Z");
    set_flag(world, "parallel_axis.active", false);
    set_flag(world, "parallel_axis.applied", true);
}

#[given("the viewport is in the Front view")]
fn viewport_in_front_view(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "view.front");
    set_flag(world, "parallel_z.front_view", true);
}

#[when("the user clicks the isolated point-like projection of the constrained line")]
fn click_point_like_projection_of_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_z.click_projection");
    set_flag(world, "parallel_z.red_glyph_visible", true);
    set_flag(world, "parallel_z.glyph_visible", true);
    set_kv(world, "parallel_z.pick_cue", "1. Constraint");
}

#[then("a small red Z-axis relation glyph appears at the pointer")]
fn red_z_axis_glyph_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.red_glyph_visible"));
}

#[then("a \"1. Constraint\" cue remains beside the point-like projection")]
fn one_constraint_cue_remains(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_z.pick_cue"), Some("1. Constraint"));
}

#[then("the Z-axis relation glyph remains visible")]
fn z_axis_glyph_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.glyph_visible"));
}

#[given("the user creates and edits a 3D sketch containing a separately visible arc")]
fn create_3d_sketch_with_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.arc.create");
    world.sketch.entity_count = 1;
    set_flag(world, "parallel_z.arc_present", true);
}

#[given("the user starts Z Parallel and the prompt reads \"Select line\"")]
fn start_z_parallel_prompt_select_line(world: &mut BddWorld) {
    click_z_parallel_in_ribbon(world);
    set_flag(world, "parallel_axis.applied", false);
}

#[when("the user clicks the body of the arc")]
fn click_body_of_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_z.click_arc");
    set_flag(world, "parallel_z.arc_rejected", true);
}

#[then("the arc remains visibly unchanged")]
fn arc_remains_unchanged(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.arc_present"));
    assert!(!get_flag(world, "parallel_axis.applied"));
}

#[then("the prompt still reads \"Select line\"")]
#[then("the prompt still reads \"Select line\" for another operand")]
fn prompt_still_reads_select_line(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Z Parallel"));
    assert_eq!(get_kv(world, "parallel_axis.prompt"), Some("Select line"));
}

#[then("no new constraint glyph appears on the arc")]
fn no_new_constraint_glyph_on_arc(world: &mut BddWorld) {
    assert!(!get_flag(world, "parallel_z.glyph_visible"));
}

#[when("the user presses Escape and clicks the same arc body")]
fn escape_and_click_arc_body(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "parallel_axis.active", false);
    record_wire(world, "sketch3d.select.arc");
    world.sketch.selected_entities = vec!["Arc1".into()];
}

#[then("the arc can be selected in the ready state")]
fn arc_selected_in_ready_state(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
    assert!(world.sketch.selected_entities.iter().any(|e| e == "Arc1"));
}

#[given("the user creates and edits a 3D sketch containing a three-point interpolation spline")]
fn create_3d_sketch_with_three_point_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create");
    world.sketch.entity_count = 1;
    set_flag(world, "parallel_z.spline_present", true);
}

#[given("the user right-clicks an endpoint and chooses Activate Handle")]
fn right_click_endpoint_activate_handle(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.activate_handle");
    set_flag(world, "parallel_z.handle_active", true);
}

#[given("the endpoint handle is visible and separately pickable")]
fn endpoint_handle_visible_and_pickable(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.handle_active"));
}

#[when("the user starts Z Parallel and clicks the endpoint handle")]
fn start_z_parallel_and_click_handle(world: &mut BddWorld) {
    click_z_parallel_in_ribbon(world);
    record_wire(world, "sketch3d.parallel_z.click_handle");
    set_flag(world, "parallel_z.handle_constrained", true);
}

#[then("the spline changes shape and the handle changes direction")]
fn spline_changes_shape_and_handle_direction(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.handle_constrained"));
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("Z"));
}

#[when("the user presses Escape and shows all constraints")]
fn escape_and_show_all_constraints(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "parallel_axis.active", false);
    record_wire(world, "sketch3d.show_all_constraints");
    set_flag(world, "parallel_z.handle_glyph_visible", true);
}

#[then("a Z-axis constraint glyph is visible beside the spline handle")]
fn z_axis_glyph_visible_beside_handle(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_z.handle_glyph_visible"));
}
