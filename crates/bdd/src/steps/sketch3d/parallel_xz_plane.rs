// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with XZ Plane (`features/sketch3d/parallel-xz-plane`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_XZ_PLANE, SKETCH3_D_ENTITY_LINE},
    wire::{AddSketch3DConstraintArgs, SearchCommandsArgs, Sketch3DArgs},
};

fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .last()
        .expect("expected an active 3D sketch")
        .index
}

fn first_line_id(world: &BddWorld, sid: i64) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref())
        .expect("expected a 3D line entity")
        .id
}

fn has_xz_parallel(world: &BddWorld, sid: i64) -> bool {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.kind == GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref())
}

#[when("the user clicks \"XZ Parallel\" in the gallery")]
fn click_xz_parallel_in_gallery(world: &mut BddWorld) {
    world
        .click_widget("XZ Parallel")
        .expect("click XZ Parallel in Constrain gallery");
    world.sketch.active_dialog = Some("XZ Parallel".into());
}

#[then("a translucent green plane highlight appears")]
fn translucent_green_plane_highlight_appears(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_xz_parallel(world, sid),
        "expected XZ Parallel constraint before plane highlight check"
    );
    capture_and_verify_vulkan_frame(world, "parallel-xz-plane-highlight");
}

#[then("the command asks to select a line, arc, or spline again")]
fn command_asks_select_line_arc_or_spline_again(world: &mut BddWorld) {
    let text = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        text.contains("Select line, arc or spline"),
        "expected prompt \"Select line, arc or spline\", got {text:?}"
    );
}

#[then("XZ Parallel remains active for another selection")]
fn xz_parallel_remains_active(world: &mut BddWorld) {
    let text = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("XZ Parallel"));
    assert!(
        !text.eq_ignore_ascii_case("Ready"),
        "expected XZ Parallel command to remain active, got status {text:?}"
    );
}

#[then("the line's visible projection remains unchanged")]
fn line_visible_projection_remains_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_xz_parallel(world, sid),
        "expected XZ Parallel constraint to remain on 3D sketch {sid}"
    );
    capture_and_verify_vulkan_frame(world, "parallel-xz-unchanged");
}

#[then("one command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn one_result_xz_parallel(world: &mut BddWorld) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "XZ Parallel".into(),
        })
        .expect("ui.search(XZ Parallel)")
        .commands
        .unwrap_or_default();
    assert!(
        hits.iter().any(|c| c.display_name.contains("XZ Parallel")),
        "expected XZ Parallel in command search hits, got {hits:?}"
    );
}

#[given("the user applies XZ Parallel to the line and exits the command")]
fn apply_xz_parallel_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let line_id = first_line_id(world, sid);
    let _ = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_PARALLEL_TO_XZ_PLANE.0.into_owned(),
            entities: Some(vec![line_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelToXZPlane)");
    world.sketch.active_dialog = None;
}

#[given("the line is constrained parallel with the XZ plane")]
fn line_is_constrained_parallel_xz(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_xz_parallel(world, sid),
        "expected parallelToXZPlane constraint in 3D sketch {sid}"
    );
}

#[when("the user clicks the constrained line")]
fn click_constrained_line(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(has_xz_parallel(world, sid));
    world
        .click_widget("Viewport")
        .expect("click constrained line in viewport");
}

#[then("a constraint glyph appears beside the line")]
fn constraint_glyph_appears_beside_line(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        has_xz_parallel(world, sid),
        "expected XZ Parallel constraint to display glyph"
    );
    capture_and_verify_vulkan_frame(world, "parallel-xz-glyph");
}

#[then("a \"1. Constraint\" cue remains beside the line")]
fn one_constraint_cue_remains_beside_line(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.contains("1. Constraint"),
        "expected \"1. Constraint\" cue in accessible UI, got {text:?}"
    );
}
