// SPDX-License-Identifier: GPL-2.0-only
//! Coincident at the place where a control-vertex spline returns to its start (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        pick::{self, Target},
        shared::{active_sketch_index, open_ribbon_tool},
        shared_asserts::{distance, entity_points_cm},
    },
    common, spline_draw,
};
use crate::{
    steps::{expect, sketch::assertions},
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The number of constraints before the command, for the check after it.
const CONSTRAINTS: &str = "constraints_before_join";
/// Two ends nearer than this, in centimeters, are at the same place of the screen.
const SAME_PLACE_CM: f64 = 1.0e-3;

/// The place where one spline of the sketch has both its ends.
fn join_cm(world: &BddWorld) -> [f64; 2] {
    let splines = spline_draw::splines(world);
    let ends = splines.iter().filter_map(|spline| {
        let points = entity_points_cm(spline);
        Some([*points.first()?, *points.last()?])
    });
    let ends: Vec<_> = ends.collect();
    let joined = ends.iter().find(|[a, b]| distance(*a, *b) < SAME_PLACE_CM);
    joined.unwrap_or_else(|| panic!("splines: expected two ends at one place, got {ends:?}"))[0]
}

fn constraint_count(world: &BddWorld) -> usize {
    assertions::sketch_constraints(world, active_sketch_index(world)).len()
}

#[given("the user zooms to show the return-to-start profile and its apparent join")]
fn zoom_ambiguous_join(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    pick::pixel_at(world, join_cm(world));
    annotation::note_shape(world);
    let count = constraint_count(world).to_string();
    world.sketch.kv.insert(CONSTRAINTS.into(), count);
}

#[given("the user starts Coincident and selects the apparent join as the first element")]
fn start_coincident_select_join(world: &mut BddWorld) {
    open_ribbon_tool(world, "Constrain", "Coincident");
    let join = join_cm(world);
    pick::click(world, Target::At(join));
}

#[given("Coincident requests a second curve or point")]
fn coincident_requests_second(world: &mut BddWorld) {
    expect::status(world, &["Select the next entity"]);
}

#[when("the user expand the recorded chooser")]
fn expand_ambiguous_chooser(world: &mut BddWorld) {
    pick::chooser_open(world);
}

#[then("it lists one Point Sketch1 and three Curve Sketch1 candidates")]
fn ambiguous_chooser_lists_candidates(world: &mut BddWorld) {
    let found = ["Point", "Curve"].map(|kind| pick::candidate_count(world, kind));
    assert_eq!(found, [1, 3], "points and curves in the list");
}

#[when("the user press the three recorded Escape keys without choosing a second endpoint")]
fn press_three_escapes(world: &mut BddWorld) {
    for _ in 0..3 {
        common::tap_key_step(world, "Escape");
    }
}

#[then("Ready returns with no new constraint or visible shape change")]
fn ready_no_new_constraint(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let before = world.sketch.kv.get(CONSTRAINTS).cloned();
    assert_eq!(Some(constraint_count(world).to_string()), before);
    annotation::shape_unmoved(world);
}
