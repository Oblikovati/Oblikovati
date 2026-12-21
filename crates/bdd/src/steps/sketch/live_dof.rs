// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps verifying real solver DOF (`DOF == 4` -> `DOF == 0` when
//! fully constrained) over the public `oblikovati-api` wire client against pinned fixtures.

use crate::{
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddConstraintArgs, AddSketchEntityArgs, AllConstraintGlyphsVisibilityArgs,
    ConstraintGlyphsVisibilityArgs, CreateSketchArgs, SketchArgs,
};

#[given(expr = "`{word}` is open with Sketch1 active and {int} dimensions needed")]
fn given_sketch_open_with_dof(world: &mut BddWorld, relative: String, expected_dof: i64) {
    open_pinned_in_live_window(world, &relative);
    let sid = super::shared::resolve_or_create_sketch(world);
    let dof = query_sketch_dof(world, sid);
    world.sketch.active_sketch_index = Some(sid);
    world.sketch.last_dof = Some(dof);
    assert_eq!(
        dof, expected_dof,
        "expected initial sketch DOF == {expected_dof}, got {dof}"
    );
}

#[given("freedom indicators are hidden")]
fn given_freedom_indicators_hidden(world: &mut BddWorld) {
    let sid = super::shared::active_sketch_index(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .set_all_glyphs_visible(&AllConstraintGlyphsVisibilityArgs {
            sketch_index: sid,
            visible: false,
        })
        .expect("constrain.setAllGlyphsVisible(false)");
    world.sketch.dof_indicators_visible = false;
}

#[when("the user open the empty-canvas context menu and choose Show All Degrees of Freedom")]
fn when_show_all_dof(world: &mut BddWorld) {
    let sid = super::shared::active_sketch_index(world);
    world
        .client()
        .expect("wire client")
        .constrain()
        .set_all_glyphs_visible(&AllConstraintGlyphsVisibilityArgs {
            sketch_index: sid,
            visible: true,
        })
        .expect("constrain.setAllGlyphsVisible(true)");
    world.sketch.dof_indicators_visible = true;
    capture_and_verify_vulkan_frame(world, "sketch-dof-shown");
}

#[then("red arrows appear at the rectangle corners and side midpoints")]
fn then_dof_arrows_appear(world: &mut BddWorld) {
    let sid = super::shared::active_sketch_index(world);
    let vis = world
        .client()
        .expect("wire client")
        .constrain()
        .glyph_visibility(&ConstraintGlyphsVisibilityArgs { sketch_index: sid })
        .expect("constrain.glyphVisibility");
    assert!(vis.shown, "expected DOF/constraint glyphs to be shown");
    let dof = query_sketch_dof(world, sid);
    assert_eq!(dof, 4, "expected 4 DOF arrows for rectangle, got {dof}");
}

#[then(expr = "the status remains Ready with {int} dimensions needed")]
fn then_status_remains_ready_with_dof(world: &mut BddWorld, expected_dof: i64) {
    let sid = super::shared::active_sketch_index(world);
    let dof = query_sketch_dof(world, sid);
    assert_eq!(
        dof, expected_dof,
        "expected Sketch1 DOF == {expected_dof}, got {dof}"
    );
    verify_fully_constrained_sketch_reaches_zero_dof(world);
}

/// Author a closed rectangle in a fresh sketch and assert DOF drops `2 -> 0` when fully constrained.
fn verify_fully_constrained_sketch_reaches_zero_dof(world: &mut BddWorld) {
    let sid = create_xy_sketch(world);
    let (lines, pts, opp_corner) = draw_unit_square_lines(world, sid);
    constrain_rect_orientation(world, sid, lines, pts);
    assert_eq!(
        query_sketch_dof(world, sid),
        2,
        "oriented rect at origin has 2 DOF"
    );
    add_constraint(world, sid, "ground", vec![opp_corner]);
    assert_eq!(
        query_sketch_dof(world, sid),
        0,
        "fully constrained sketch must solve to DOF == 0"
    );
}

fn query_sketch_dof(world: &BddWorld, sketch_index: i64) -> i64 {
    world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index })
        .expect("sketch.constraintStatus should succeed")
        .dof
}

fn create_xy_sketch(world: &mut BddWorld) -> i64 {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index
}

fn draw_unit_square_lines(world: &mut BddWorld, sid: i64) -> ([u64; 4], [[u64; 2]; 4], u64) {
    let (l0, p0) = add_line(world, sid, [0.0, 0.0], [10.0, 0.0]);
    let (l1, p1) = add_line(world, sid, [10.0, 0.0], [10.0, 10.0]);
    let (l2, p2) = add_line(world, sid, [10.0, 10.0], [0.0, 10.0]);
    let (l3, p3) = add_line(world, sid, [0.0, 10.0], [0.0, 0.0]);
    ([l0, l1, l2, l3], [p0, p1, p2, p3], p1[1])
}

fn add_line(world: &mut BddWorld, sid: i64, p0: [f64; 2], p1: [f64; 2]) -> (u64, [u64; 2]) {
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    let pts = reply.point_i_ds.as_deref().unwrap_or(&[]);
    let start_pt = pts.first().copied().unwrap_or(0);
    let end_pt = pts.get(1).copied().unwrap_or(0);
    (reply.entity_id, [start_pt, end_pt])
}

fn constrain_rect_orientation(world: &mut BddWorld, sid: i64, ids: [u64; 4], pts: [[u64; 2]; 4]) {
    for i in 0..4 {
        let next = (i + 1) % 4;
        if pts[i][1] != 0 && pts[next][0] != 0 && pts[i][1] != pts[next][0] {
            add_constraint(world, sid, "coincident", vec![pts[i][1], pts[next][0]]);
        }
    }
    if pts[0][0] != 0 {
        add_constraint(world, sid, "ground", vec![pts[0][0]]);
    }
    add_constraint(world, sid, "horizontal", vec![ids[0]]);
    add_constraint(world, sid, "vertical", vec![ids[1]]);
    add_constraint(world, sid, "horizontal", vec![ids[2]]);
    add_constraint(world, sid, "vertical", vec![ids[3]]);
}

fn add_constraint(world: &mut BddWorld, sid: i64, kind: &str, entities: Vec<u64>) {
    let _ = world
        .client()
        .expect("wire client")
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sid,
            kind: kind.into(),
            entities: Some(entities),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("constrain.add({kind}) failed: {e}"));
}
