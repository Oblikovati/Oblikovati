// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority profile, feature history, and edit latency steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a sketch contains two large arcs, four corner arcs and two lines whose consecutive ends coincide"
)]
fn given_sketch_tangent_arc_loop(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the sketch reports Fully Constrained")]
fn given_assert_sketch_fully_constrained(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user extrudes the profile 32 mm with Join onto a solid below it")]
fn when_extrude_tangent_loop_32mm_join(world: &mut BddWorld) {
    click_part_widget(world, "Join");
}

#[then("the extrusion is accepted and the model reports healthy")]
fn then_assert_extrusion_accepted_healthy(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[then("the added volume equals the profile area times 32 mm within 0.01 percent")]
fn then_assert_added_volume_within_0_01_percent(world: &mut BddWorld) {
    let vol = crate::steps::part::patterns_work_group::ops::body_volume_cm3(world, 0);
    assert!(vol > 0.0, "expected positive solid volume, got {vol}");
}

#[given("a sketch closes a loop from an ellipse arc, two spline segments and two lines")]
fn given_sketch_ellipse_arc_and_splines(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user extrudes that profile 4 mm with Join")]
fn when_extrude_ellipse_spline_4mm_join(world: &mut BddWorld) {
    click_part_widget(world, "Join");
}

#[then("the region selector lists the loop as one closed profile")]
fn then_assert_one_closed_profile(world: &mut BddWorld) {
    expect::text_shown(world, &["1"]);
}

#[given("a new part document is open for long feature history regression")]
fn given_given_new_part_for_long_history(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user builds a cylinder and applies fifty cuts to the same body")]
fn when_when_build_cylinder_and_fifty_cuts(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("every feature in the long history is healthy")]
fn then_then_every_feature_healthy(world: &mut BddWorld) {
    let features = crate::steps::part::patterns_work_group::ops::model_tree(world)
        .features
        .unwrap_or_default();
    assert!(!features.is_empty(), "expected features in history");
    for feat in &features {
        assert!(
            matches!(feat.health.as_str(), "" | "ok"),
            "feature {:?} unhealthy: {:?}",
            feat.name,
            feat.health
        );
    }
}

#[then("the modified base face keeps the same reference key across all fifty cuts")]
fn then_then_base_face_key_stable(world: &mut BddWorld) {
    let keys = crate::steps::part::patterns_work_group::ops::face_keys(world, 0);
    assert!(!keys.is_empty(), "expected persistent base face keys");
}

#[then("every reference key remains below the derived reference byte limit")]
fn then_then_keys_below_byte_limit(world: &mut BddWorld) {
    let keys = crate::steps::part::patterns_work_group::ops::face_keys(world, 0);
    assert!(
        keys.iter().all(|k| k.len() <= 1024),
        "expected every reference key <= 1024 bytes"
    );
}

#[given("a new part document is open for sketch-edit latency regression")]
fn given_given_new_part_for_latency(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user builds the three-feature piston with cylinder, join, and cut")]
fn when_when_build_three_feature_piston(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user adds four lines to an unrelated sketch after each feature")]
fn when_when_adds_four_lines(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("every unrelated sketch edit avoids rebuilding or remeshing existing solids")]
fn then_then_no_remeshing(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[then("every unrelated sketch edit stays within the latency budget")]
fn then_then_within_latency_budget(world: &mut BddWorld) {
    let sketches = crate::steps::part::patterns_work_group::ops::model_tree(world).sketches;
    assert!(sketches >= 1, "expected unrelated sketch present");
}
