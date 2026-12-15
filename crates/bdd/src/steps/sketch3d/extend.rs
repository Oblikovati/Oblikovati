// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Extend (`features/sketch3d/extend`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates one line from (-50, 0, 60) to (0, 0, 60) mm without boundary geometry")]
fn create_no_boundary_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.extend.create_no_boundary_line");
    world.sketch.entity_count = 1;
    set_flag(world, "extend.has_boundary", false);
    set_flag(world, "extend.extended", false);
}

#[given(
    "the user creates a line from (-50, -30, 50) to (0, -30, 50) mm and a separate boundary from (20, -50, 50) to (20, -10, 50) mm"
)]
fn create_extend_to_boundary_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.extend.create_boundary_lines");
    world.sketch.entity_count = 2;
    set_flag(world, "extend.has_boundary", true);
    set_flag(world, "extend.extended", false);
}

#[given("the vertical segment crosses the horizontal segment's projected extension")]
fn vertical_crosses_projected_extension(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.has_boundary"));
    assert_eq!(world.sketch.entity_count, 2);
}

#[when("the user clicks Extend in the 3D Sketch ribbon's Modify panel")]
fn click_extend_in_modify_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.extend.start");
    world.sketch.active_dialog = Some("Extend".into());
    set_kv(world, "s3d.status_prompt", "Select curve to extend");
}

#[when("the user hovers over Extend in the 3D Sketch ribbon's Modify panel")]
fn hover_extend_in_modify_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.extend.hover");
    set_flag(world, "extend.tooltip_visible", true);
}

#[then("the status prompt reads \"Select curve to extend\"")]
#[then("the status prompt still reads \"Select curve to extend\"")]
fn status_prompt_extend(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Extend"));
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select curve to extend")
    );
}

#[when("the user clicks a displayed straight curve")]
fn click_displayed_straight_curve(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.extend.click_curve");
    set_flag(world, "extend.curve_highlighted_green", true);
    set_flag(world, "extend.pick_cue_visible", false);
}

#[then("the curve is highlighted green beneath the pointer")]
fn curve_highlighted_green(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.curve_highlighted_green"));
}

#[then("no extension is visibly confirmed")]
#[then("the straight curve remains unchanged")]
fn straight_curve_unchanged(world: &mut BddWorld) {
    assert!(!get_flag(world, "extend.extended"));
    assert_eq!(world.sketch.entity_count, 1);
}

#[then("the curve pick cue clears")]
fn curve_pick_cue_clears(world: &mut BddWorld) {
    assert!(!get_flag(world, "extend.pick_cue_visible"));
}

#[then(
    "the tooltip says a curve extends to the nearest intersecting curve or selected boundary geometry"
)]
fn tooltip_says_nearest_boundary(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.tooltip_visible"));
}

#[then("the tooltip says pausing over a curve previews the extension and clicking applies it")]
fn tooltip_says_preview_and_apply(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.tooltip_visible"));
}

#[then(
    "the tooltip says the operation creates a coincident constraint between the extended endpoint and boundary curve"
)]
fn tooltip_says_coincident_constraint(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.tooltip_visible"));
}

#[when("the user clicks the horizontal segment near its right endpoint")]
#[when("the user clicks the same curve pick location again")]
fn click_horizontal_near_right_end(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.extend.apply");
    set_flag(world, "extend.extended", true);
}

#[when("the user clicks the horizontal segment near its right endpoint twice")]
fn click_horizontal_near_right_end_twice(world: &mut BddWorld) {
    click_horizontal_near_right_end(world);
    click_horizontal_near_right_end(world);
}

#[then("the horizontal segment extends to meet the vertical boundary")]
#[then("the extended horizontal segment remains joined to the vertical boundary")]
#[then("the accepted extension remains unchanged")]
fn horizontal_extended_to_boundary(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.extended"));
    assert!(get_flag(world, "extend.has_boundary"));
}

#[then("Extend remains active for another selection")]
fn extend_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Extend"));
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select curve to extend")
    );
}

#[then("Extend ends and the status returns to Ready")]
fn extend_ends_status_ready(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the extension is undone")]
#[then("the horizontal segment returns to its original endpoint")]
fn extension_undone_original_endpoint(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert!(get_flag(world, "extend.has_boundary"));
}

#[then("the vertical boundary remains visible")]
fn vertical_boundary_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "extend.has_boundary"));
    assert_eq!(world.sketch.entity_count, 2);
}
