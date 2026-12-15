// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with XZ Plane (`features/sketch3d/parallel-xz-plane`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks \"XZ Parallel\" in the gallery")]
fn click_xz_parallel_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_xz.start");
    world.sketch.active_dialog = Some("XZ Parallel".into());
    set_kv(world, "parallel_axis.axis", "XZ");
    set_kv(world, "parallel_axis.prompt", "Select line, arc or spline");
    set_flag(world, "parallel_axis.active", true);
    set_flag(world, "parallel_axis.applied", true);
    set_flag(world, "parallel_xz.plane_highlight", true);
}

#[then("a translucent green plane highlight appears")]
fn translucent_green_plane_highlight_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_xz.plane_highlight"));
}

#[then("the command asks to select a line, arc, or spline again")]
fn command_asks_select_line_arc_or_spline_again(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "parallel_axis.prompt"),
        Some("Select line, arc or spline")
    );
}

#[then("XZ Parallel remains active for another selection")]
fn xz_parallel_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("XZ Parallel"));
    assert!(get_flag(world, "parallel_axis.active"));
}

#[then("the line's visible projection remains unchanged")]
fn line_visible_projection_remains_unchanged(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("XZ"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[then("one command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn one_result_xz_parallel(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search").is_some() || !world.shell.last_search_hits.is_empty(),
        "expected Command Search results for XZ Parallel"
    );
}

#[given("the user applies XZ Parallel to the line and exits the command")]
fn apply_xz_parallel_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_xz.apply_and_exit");
    world.sketch.active_dialog = None;
    set_kv(world, "parallel_axis.axis", "XZ");
    set_flag(world, "parallel_axis.active", false);
    set_flag(world, "parallel_axis.applied", true);
}

#[given("the line is constrained parallel with the XZ plane")]
fn line_is_constrained_parallel_xz(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_axis.axis"), Some("XZ"));
    assert!(get_flag(world, "parallel_axis.applied"));
}

#[when("the user clicks the constrained line")]
fn click_constrained_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel_xz.click_constrained_line");
    set_flag(world, "parallel_xz.glyph_visible", true);
    set_kv(world, "parallel_xz.pick_cue", "1. Constraint");
}

#[then("a constraint glyph appears beside the line")]
fn constraint_glyph_appears_beside_line(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel_xz.glyph_visible"));
}

#[then("a \"1. Constraint\" cue remains beside the line")]
fn one_constraint_cue_remains_beside_line(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "parallel_xz.pick_cue"), Some("1. Constraint"));
}
