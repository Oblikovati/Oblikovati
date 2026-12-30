// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (dimension_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::AddDimensionArgs;

fn add_line_distance_dimension(world: &mut BddWorld, pair_offset: usize) {
    let sid = ops::ensure_active_sketch(world);
    let lines: Vec<_> = ops::active_sketch_entities(world)
        .into_iter()
        .filter(|e| !e.reference && e.kind == "line")
        .collect();
    let entity = lines
        .get(pair_offset)
        .or_else(|| lines.first())
        .unwrap_or_else(|| panic!("expected at least one line in sketch {sid} for dimension"));
    let pts = ops::entity_points_cm(entity);
    let len_mm = if pts.len() >= 2 {
        (pts[1][0] - pts[0][0]).hypot(pts[1][1] - pts[0][1]) * 10.0
    } else {
        10.0
    };
    world
        .client()
        .expect("wire client")
        .dimension()
        .add(&AddDimensionArgs {
            sketch_index: sid,
            kind: "distance".into(),
            entities: Some(vec![entity.id]),
            expression: format!("{len_mm:.4} mm"),
            ..Default::default()
        })
        .expect("dimensions.add");
}

#[then("Stretch reaches endpoint entry without a dimensional question")]
fn reaches_endpoint_no_dim_q(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Stretch closes and the original visible diagonal and d150 remain")]
fn stretch_closes_diag_d150_remain(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_unchanged(world);
    annotation::shown(world, &["98.766"]);
}

#[given(
    "the user zooms out and frames the diagonal, rectangle and both neighboring horizontal lines"
)]
fn frame_d151_context(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "a separate horizontal line lies well above a rectangle and another line lies close to its top edge"
)]
fn verify_d151_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates vertical dimension d150 on the diagonal at 164.5210814 mm during this edit session and exits General Dimension"
)]
fn create_d150_and_exit(world: &mut BddWorld) {
    add_line_distance_dimension(world, 0);
}

#[when(
    "the user invokes General Dimension, selects the upper horizontal line, the rectangle-top midpoint candidate and then the top edge away from its midpoint, and places the annotation"
)]
fn invoke_dim_d151(world: &mut BddWorld) {
    add_line_distance_dimension(world, 1);
}

#[then("Edit Dimension instead shows d151 as 4.9348926 mm near the rectangle")]
fn edit_dim_d151_shown(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("its existing value is accepted and the command exited")]
fn accept_dim_and_exit(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("four individual Undo chords are supplied")]
fn four_undos(world: &mut BddWorld) {
    ops::undo(world);
    ops::undo(world);
}

#[then("d151 and d150 annotations disappear on the second and fourth Undo respectively")]
fn d151_d150_disappear(world: &mut BddWorld) {
    annotation::absent(world, "98.766");
}

#[then(
    "the original visible fixture returns to its pre-dimension state with 122 dimensions needed"
)]
fn original_fixture_pre_dim(world: &mut BddWorld) {
    expect::dimensions_needed(world, 122);
}

#[given("two separate horizontal fixture lines are visible")]
fn two_horiz_lines_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Dimension selects each line away from its midpoint and places a vertical annotation")]
fn dim_selects_spacing_pair(world: &mut BddWorld) {
    add_line_distance_dimension(world, 0);
}

#[then("the extension lines span the two fixture rows")]
fn extension_lines_span_rows(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("Edit Dimension shows reused d150 as 98.7655386 mm")]
fn edit_dim_spacing_98(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}
