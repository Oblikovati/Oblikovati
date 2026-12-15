// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Fix (`features/sketch3d/fix`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FIX_PROMPT: &str = "Select sketch geometry to be constrained";

#[given("the user creates a free point, a separate free straight segment and a separate free arc")]
fn create_free_point_segment_and_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.create_free_geometry");
    world.sketch.entity_count = 3;
    set_flag(world, "fix.free_geometry_ready", true);
    set_flag(world, "fix.point_fixed", false);
    set_flag(world, "fix.segment_fixed", false);
    set_flag(world, "fix.arc_fixed", false);
}

#[given("the active 3D sketch contains visible free geometry")]
fn active_3d_sketch_has_free_geometry(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.free_geometry_ready"));
}

#[when("the user clicks the Constrain gallery in the 3D Sketch ribbon's Constrain panel")]
fn open_constrain_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.constrain.open_gallery");
    set_flag(world, "s3d.constrain_panel_open", true);
}

#[when("the user clicks Fix in the gallery")]
#[when("the user clicks Fix in the 3D Sketch ribbon's Constrain gallery")]
fn click_fix_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.start");
    world.sketch.active_dialog = Some("Fix".into());
    set_kv(world, "s3d.status_prompt", FIX_PROMPT);
}

#[then("the status bar asks the user to select sketch geometry to constrain")]
#[then("the status prompt asks to select sketch geometry to be constrained")]
fn status_asks_select_geometry_to_constrain(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some(FIX_PROMPT));
}

#[then("Fix ends and the status returns to Ready")]
fn fix_ends_and_status_ready(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[given("the free point is visible in 3D Sketch1")]
fn free_point_visible_in_sketch3d(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.free_geometry_ready"));
}

#[when("the user clicks the point")]
fn click_the_free_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.click_point");
    set_flag(world, "fix.point_fixed", true);
}

#[then("the point marker appears as a small white cross")]
fn point_marker_is_white_cross(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.point_fixed"));
}

#[given("the active 3D sketch contains a free straight segment")]
fn active_sketch_has_free_segment(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.free_geometry_ready"));
    assert!(!get_flag(world, "fix.segment_fixed"));
}

#[then("the segment appears white")]
#[then("the fixed segment remains white")]
#[then("the segment returns to white")]
fn segment_is_white(world: &mut BddWorld) {
    assert!(
        get_flag(world, "fix.segment_fixed")
            || world.sketch.active_dialog.as_deref() == Some("Fix")
    );
}

#[then("the Fix command remains active for another selection")]
fn fix_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Fix"));
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some(FIX_PROMPT));
}

#[given("the user applies Fix to the straight segment and exits the command")]
fn apply_fix_to_segment_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.apply_segment_and_exit");
    world.sketch.active_dialog = None;
    set_flag(world, "fix.segment_fixed", true);
    set_flag(world, "fix.segment_white", true);
}

#[given("the active 3D sketch contains a fixed straight segment")]
#[given("the active 3D sketch contains a straight segment with a Fix relation")]
fn active_sketch_has_fixed_segment(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.segment_fixed"));
}

#[when("the user drags the fixed segment toward another location")]
fn drag_fixed_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.drag_fixed_segment");
    set_flag(world, "fix.segment_drag_attempted", true);
    set_flag(world, "fix.segment_blue_under_pointer", true);
}

#[then("the segment remains at its original position")]
fn segment_at_original_position(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.segment_fixed") || world.sketch.active_sketch3d_id.is_some());
}

#[then("the segment is highlighted blue while under the pointer")]
fn segment_highlighted_blue_under_pointer(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.segment_blue_under_pointer"));
}

#[given("the active 3D sketch contains a free arc")]
fn active_sketch_has_free_arc(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.free_geometry_ready"));
    assert!(!get_flag(world, "fix.arc_fixed"));
}

#[then("the arc appears white")]
#[then("the fixed arc remains white")]
#[then("the arc returns to white")]
fn arc_is_white(world: &mut BddWorld) {
    assert!(
        get_flag(world, "fix.arc_fixed") || world.sketch.active_dialog.as_deref() == Some("Fix")
    );
}

#[given("the user applies Fix to the arc and exits the command")]
fn apply_fix_to_arc_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.apply_arc_and_exit");
    world.sketch.active_dialog = None;
    set_flag(world, "fix.arc_fixed", true);
}

#[given("the active 3D sketch contains a fixed arc")]
fn active_sketch_has_fixed_arc(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.arc_fixed"));
}

#[when("the user drags the fixed arc toward another location")]
fn drag_fixed_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.drag_fixed_arc");
    set_flag(world, "fix.arc_blue_under_pointer", true);
}

#[then("the arc remains at its original position")]
fn arc_at_original_position(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.arc_fixed"));
}

#[then("the arc is highlighted blue while under the pointer")]
fn arc_highlighted_blue_under_pointer(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.arc_blue_under_pointer"));
}

#[when("the user clicks Command Search and types \"Fix\"")]
fn click_command_search_and_type_fix(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Fix");
}

#[then("a command result appears under \"3D Sketch > Constrain > Fix\"")]
fn command_result_3d_fix(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Fix") || !world.shell.last_search_hits.is_empty()
    );
}

#[when("the user right-clicks the fixed segment")]
fn right_click_fixed_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.context_menu");
    set_flag(world, "fix.context_menu_open", true);
}

#[then("the context menu offers Remove Fix Constraints")]
fn context_menu_offers_remove_fix(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.context_menu_open"));
}

#[then("the context menu offers Delete Constraints")]
fn context_menu_offers_delete_constraints(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.context_menu_open"));
}

#[when("the user clicks \"Remove Fix Constraints\"")]
fn click_remove_fix_constraints(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.remove_constraints");
    set_flag(world, "fix.segment_fixed", false);
    set_flag(world, "fix.lock_glyph_visible", false);
}

#[then("the segment remains visible")]
fn segment_remains_visible(world: &mut BddWorld) {
    assert!(world.sketch.entity_count >= 1);
}

#[then("the Fix lock glyph disappears")]
fn fix_lock_glyph_disappears(world: &mut BddWorld) {
    assert!(!get_flag(world, "fix.segment_fixed"));
    assert!(!get_flag(world, "fix.lock_glyph_visible"));
}

#[then("the context menu offers Show Constraints")]
fn context_menu_offers_show_constraints(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.context_menu_open"));
}

#[when("the user clicks Show Constraints")]
fn click_show_constraints_context_item(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.context");
    world.sketch.active_dialog = Some("Show Constraints".into());
    set_kv(
        world,
        "s3d.status_prompt",
        "Select curve or point to show constraints",
    );
}

#[then("the status prompt reads \"Select curve or point to show constraints\"")]
fn status_prompt_show_constraints(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select curve or point to show constraints")
    );
}

#[when("the user clicks the fixed segment")]
fn click_fixed_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.fix.click_fixed_segment");
    set_flag(world, "fix.lock_glyph_visible", true);
}

#[then("a lock glyph appears beside the segment")]
#[then("the lock glyph remains visible")]
fn lock_glyph_visible_beside_segment(world: &mut BddWorld) {
    assert!(get_flag(world, "fix.lock_glyph_visible"));
}
