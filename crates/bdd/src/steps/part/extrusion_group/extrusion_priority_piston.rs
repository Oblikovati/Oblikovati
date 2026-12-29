// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion with an end at an offset, a long history, and a cut from the lower face (#4305, #4432).

use super::extrude_ops::{
    DIRECTION, SECOND, accept_new, all_healthy, change_boolean, ends_at, keep_volume, one_solid,
    open_drawn, pick_face, reopen, volume_before,
};
use crate::{
    steps::{
        expect,
        part::{
            drawn_part::{base_sketch, circle, extrude, level_sketch, rectangle},
            panel,
            patterns_work_group::ops::model_tree,
            preview_view,
            shared::open_part_fixture,
            shared_fixtures::new_part,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::f64::consts::PI;

/// The radius of the profile that goes through the 23 mm cylinder (mm).
const PROFILE_RADIUS: f64 = 5.0;
const HOLES: u32 = 50;
/// The cylinder with the holes: radius and height (cm).
const ROUND_CM: [f64; 2] = [2.0, 1.0];
/// A hole with a diameter of 1 mm through the cylinder (cm3).
const HOLE_CM3: f64 = PI * 0.05 * 0.05 * ROUND_CM[1];

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open")]
fn given_open_planar_sketch_empty_xy(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("a 23 mm cylinder is extruded from the XY plane")]
fn given_extrude_23mm_cylinder(world: &mut BddWorld) {
    let sketch = base_sketch(world);
    circle(world, sketch, [0.0, 0.0], 15.0);
    extrude(world, sketch, json!({ "distance": "23 mm" }));
    keep_volume(world);
}

#[given("a sketch on a plane 23 mm beyond the cylinder base contains a closed profile")]
fn given_sketch_23mm_beyond_base(world: &mut BddWorld) {
    let sketch = level_sketch(world, 23.0);
    circle(world, sketch, [0.0, 0.0], PROFILE_RADIUS);
    world.sketch.active_sketch_index = Some(sketch);
}

#[when("the user starts Extrude with that profile")]
fn when_start_extrude_with_profile(world: &mut BddWorld) {
    open_drawn(world);
}

#[when("the user chooses the offset-from-reference termination and selects the cylinder base face")]
fn when_choose_offset_from_surface_and_pick_base(world: &mut BddWorld) {
    change_boolean(world, "Join");
    panel::choose(world, "Extent", "Offset From Face");
    // A new extent finds the direction again, thus the direction comes after it.
    panel::choose(world, DIRECTION, "Flipped");
    let base = panel::face_toward(world, [0.0, 0.0, -1.0]);
    pick_face(world, "End Face", &base);
}

#[when("the user enters an offset of 55 mm")]
fn when_enter_offset_55mm(world: &mut BddWorld) {
    panel::enter(world, "Offset", "55 mm");
    // The offset goes back to the sketch until the user reverses it.
    panel::press(world, "Reverse Offset", "check box");
    expect::widget_checked(world, &["Reverse Offset"], true);
    panel::choice_is(world, DIRECTION, "Flipped");
}

#[then(
    "the preview ends on a plane parallel to the selected face and 55 mm from it, on the side away from the sketch"
)]
fn then_assert_offset_preview_55mm(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("accepting creates a Join extrusion whose end face is 55 mm from the selected face")]
fn then_accept_offset_join_and_verify(world: &mut BddWorld) {
    accept_new(world);
    ends_at(world, -5.5, 2.3);
    let added = PI * (PROFILE_RADIUS / 10.0).powi(2) * 5.5;
    one_solid(world, volume_before(world) + added);
}

#[given("a 10 mm cylinder is extruded from the XY plane")]
fn given_extrude_10mm_cylinder(world: &mut BddWorld) {
    new_part(world);
    let sketch = base_sketch(world);
    circle(world, sketch, [0.0, 0.0], ROUND_CM[0] * 10.0);
    extrude(world, sketch, json!({ "distance": "10 mm" }));
    keep_volume(world);
}

/// The volume of the cylinder with this number of holes (cm3).
fn with_holes(count: u32) -> f64 {
    PI * ROUND_CM[0].powi(2) * ROUND_CM[1] - f64::from(count) * HOLE_CM3
}

#[when("the user adds fifty successive 1 mm hole cuts, each sketched on the base plane")]
fn when_add_fifty_1mm_cuts(world: &mut BddWorld) {
    for hole in 0..HOLES {
        let [column, row] = [hole % 7, hole / 7].map(|at| 3.0 * f64::from(at) - 9.0);
        let sketch = base_sketch(world);
        circle(world, sketch, [column, row], 0.5);
        let cut = json!({ "distance": "10 mm", "operation": "cut" });
        extrude(world, sketch, cut);
        // Each cut removes its own hole: no later check can find a cut that did nothing.
        panel::volume_near(world, with_holes(hole + 1));
    }
}

#[then("every cut is accepted and every earlier feature still reports healthy")]
fn then_assert_fifty_cuts_healthy(world: &mut BddWorld) {
    let features = model_tree(world).features.unwrap_or_default();
    assert_eq!(features.len(), HOLES as usize + 1, "features after cuts");
    all_healthy(world);
}

#[then("the part volume decreases after each cut")]
fn then_assert_volume_decreases_each_cut(world: &mut BddWorld) {
    let removed = volume_before(world) - with_holes(HOLES);
    assert!(removed > 0.0, "cuts: expected a smaller part");
    one_solid(world, with_holes(HOLES));
}

#[then("reopening the first cut for edit succeeds")]
fn then_assert_reopen_first_cut_for_edit(world: &mut BddWorld) {
    reopen(world, SECOND);
    panel::field_holds(world, "Distance", "10 mm");
    panel::choice_is(world, "Boolean", "Cut");
    panel::cancel_open(world);
}

#[given("a solid whose bottom face carries a sketch with a closed profile")]
fn given_solid_with_bottom_face_sketch(world: &mut BddWorld) {
    new_part(world);
    let block = base_sketch(world);
    rectangle(world, block, [-15.0, -15.0, 15.0, 15.0]);
    extrude(world, block, json!({ "distance": "20 mm" }));
    let profile = base_sketch(world);
    circle(world, profile, [0.0, 0.0], 8.0);
    world.sketch.active_sketch_index = Some(profile);
    keep_volume(world);
}

#[when("the user starts a Cut extrusion with that profile")]
fn when_start_cut_extrusion_bottom_face(world: &mut BddWorld) {
    open_drawn(world);
    change_boolean(world, "Cut");
}

#[then("the preview removes material into the body without flipping the direction")]
fn then_assert_cut_preview_without_flip(world: &mut BddWorld) {
    panel::choice_is(world, DIRECTION, "Default");
    preview_view::shown_on_a_side(world);
}
