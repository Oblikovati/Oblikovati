// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Fix (`features/sketch3d/fix`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_arc3d, add_constraint3d, add_entity3d, add_line3d,
    aim_and_click_nth_entity, assert_status_contains, assert_ui_contains, constraints3d,
    drag_viewport, entities3d, first_entity_of_kind, search_commands, start_tool,
};
use super::curve_look::{self, Stroke, WHITE};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    GEO3_D_GROUND, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT,
};

const FIX_PROMPT: &str = "Select sketch geometry to be constrained";

fn has_fix_on_kind(world: &BddWorld, sid: i64, kind: &str) -> bool {
    let ent = first_entity_of_kind(world, sid, kind);
    if ent.moveable_status == "fixed" {
        return true;
    }
    constraints3d(world, sid).iter().any(|c| {
        c.kind == GEO3_D_GROUND.0.as_ref() && c.entities.as_deref().unwrap_or(&[]).contains(&ent.id)
    })
}

#[given("the user creates a free point, a separate free straight segment and a separate free arc")]
fn create_free_point_segment_and_arc(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_entity3d(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![-2.0, 0.0, 0.0]],
    );
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 1.0, 0.0]);
    let _ = add_arc3d(
        world,
        sid,
        [4.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
        [4.0, 1.0, 0.0],
    );
    world.sketch.entity_count = entities3d(world, sid).len();
}

#[given("the active 3D sketch contains visible free geometry")]
fn active_3d_sketch_has_free_geometry(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!entities3d(world, sid).is_empty());
}

#[when("the user clicks the Constrain gallery in the 3D Sketch ribbon's Constrain panel")]
fn open_constrain_gallery(world: &mut BddWorld) {
    world
        .click_widget("Constrain")
        .expect("open Constrain gallery");
}

#[when("the user clicks Fix in the gallery")]
#[when("the user clicks Fix in the 3D Sketch ribbon's Constrain gallery")]
fn click_fix_in_gallery(world: &mut BddWorld) {
    start_tool(world, "Fix", "Fix");
}

#[then("the status bar asks the user to select sketch geometry to constrain")]
#[then("the status prompt asks to select sketch geometry to be constrained")]
fn status_asks_select_geometry_to_constrain(world: &mut BddWorld) {
    assert_status_contains(world, FIX_PROMPT);
}

#[then("Fix ends and the status returns to Ready")]
fn fix_ends_and_status_ready(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
    assert_status_contains(world, "Ready");
}

#[given("the free point is visible in 3D Sketch1")]
fn free_point_visible_in_sketch3d(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_POINT.0.as_ref());
}

#[when("the user clicks the point")]
fn click_the_free_point(world: &mut BddWorld) {
    // The free point is the first item of the sketch.
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_POINT.0.as_ref(), 0);
}

#[when("the user clicks the fixed segment")]
fn click_the_fixed_segment(world: &mut BddWorld) {
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
}

#[then("the point marker appears as a small white cross")]
fn point_marker_is_white_cross(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref()
    ));
    curve_look::point_has(world, WHITE);
}

#[given("the active 3D sketch contains a free straight segment")]
fn segment_is_not_fixed(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
}

#[then("the Fix lock glyph disappears")]
fn lock_glyph_disappears(world: &mut BddWorld) {
    super::marks::is_shown(world, "Fix", false);
    let sid = active_sketch3d(world);
    let line = SKETCH3_D_ENTITY_LINE.0.as_ref();
    assert!(
        !has_fix_on_kind(world, sid, line),
        "Fix: expected no relation on the segment"
    );
}

#[then("a lock glyph appears beside the segment")]
#[then("the lock glyph remains visible")]
fn lock_glyph_is_visible(world: &mut BddWorld) {
    super::marks::is_shown(world, "Fix", true);
}

#[then("the segment appears white")]
#[then("the fixed segment remains white")]
#[then("the segment returns to white")]
fn fixed_segment_is_white(world: &mut BddWorld) {
    segment_is_fixed_and_visible(world);
    curve_look::has(world, "line", WHITE, Stroke::Solid);
}

#[given("the active 3D sketch contains a fixed straight segment")]
#[given("the active 3D sketch contains a straight segment with a Fix relation")]
fn segment_is_fixed_and_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_LINE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "fix-segment-fixed");
}

#[then("the segment remains at its original position")]
fn segment_remains_at_original_position(world: &mut BddWorld) {
    super::geometry_trace::is_unchanged(world);
}

#[then("the Fix command remains active for another selection")]
fn fix_remains_active(world: &mut BddWorld) {
    assert!(
        !crate::steps::sketch3d::shared_live::status_text(world).eq_ignore_ascii_case("Ready"),
        "expected {} active",
        "Fix"
    );
    assert_status_contains(world, FIX_PROMPT);
}

#[given("the user applies Fix to the straight segment and exits the command")]
fn apply_fix_to_segment_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let line = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).id;
    add_constraint3d(world, sid, GEO3_D_GROUND.0.as_ref(), vec![line]);
}

#[when("the user drags the fixed segment toward another location")]
fn drag_fixed_segment(world: &mut BddWorld) {
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
    drag_viewport(world);
}

#[when("the user drags the fixed arc toward another location")]
fn drag_fixed_arc(world: &mut BddWorld) {
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), 0);
    drag_viewport(world);
}

#[then("the segment is highlighted blue while under the pointer")]
#[then("the arc is highlighted blue while under the pointer")]
fn fixed_entity_blue_under_pointer(world: &mut BddWorld) {
    super::pick_colour::is_highlighted(world);
}

#[given("the active 3D sketch contains a free arc")]
fn active_sketch_has_free_arc(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_fix_on_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_ARC.0.as_ref()
    ));
}

#[then("the arc appears white")]
#[then("the fixed arc remains white")]
#[then("the arc returns to white")]
fn fixed_arc_is_white(world: &mut BddWorld) {
    arc_is_fixed_and_visible(world);
    curve_look::has(world, "arc", WHITE, Stroke::Solid);
}

#[then("the arc remains at its original position")]
fn arc_remains_at_original_position(world: &mut BddWorld) {
    super::geometry_trace::is_unchanged(world);
}

#[given("the active 3D sketch contains a fixed arc")]
fn arc_is_fixed_and_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_fix_on_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "fix-arc-fixed");
}

#[given("the user applies Fix to the arc and exits the command")]
fn apply_fix_to_arc_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let arc = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).id;
    add_constraint3d(world, sid, GEO3_D_GROUND.0.as_ref(), vec![arc]);
}

#[when("the user clicks Command Search and types \"Fix\"")]
fn click_command_search_and_type_fix(world: &mut BddWorld) {
    search_commands(world, "Fix");
}

#[then("a command result appears under \"3D Sketch > Constrain > Fix\"")]
fn command_result_3d_fix(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[when("the user right-clicks the fixed segment")]
fn right_click_fixed_segment(world: &mut BddWorld) {
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
    super::shared_live::right_click_viewport_offset(world, 0, 0);
}

#[then("the context menu offers Remove Fix Constraints")]
fn context_menu_offers_remove_fix(world: &mut BddWorld) {
    assert_ui_contains(world, &["Remove Fix Constraints"]);
}

#[then("the context menu offers Delete Constraints")]
fn context_menu_offers_delete_constraints(world: &mut BddWorld) {
    assert_ui_contains(world, &["Delete Constraints"]);
}

#[when("the user clicks \"Remove Fix Constraints\"")]
fn click_remove_fix_constraints(world: &mut BddWorld) {
    world
        .click_widget("Remove Fix Constraints")
        .expect("click Remove Fix Constraints");
}

#[then("the segment remains visible")]
fn segment_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
}

#[then("the context menu offers Show Constraints")]
fn context_menu_offers_show_constraints(world: &mut BddWorld) {
    assert_ui_contains(world, &["Show Constraints"]);
}

#[when("the user clicks Show Constraints")]
fn click_show_constraints_context_item(world: &mut BddWorld) {
    let row = world.click_widget("Show Constraints");
    row.expect("click Show Constraints in the context menu");
}

#[then("the status prompt reads \"Select curve or point to show constraints\"")]
fn status_prompt_show_constraints(world: &mut BddWorld) {
    assert_status_contains(world, "Select curve or point to show constraints");
}
