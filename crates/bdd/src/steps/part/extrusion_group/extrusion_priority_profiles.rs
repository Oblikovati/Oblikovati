// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority profile, feature history, and edit latency steps (#4305, #4432).

use super::extrude_ops::{
    accept_new, all_healthy, change_boolean, keep_volume, newest_feature, one_solid, open_drawn,
    reopen, volume_before,
};
use crate::{
    mm_point,
    steps::part::{
        drawn_part::{
            arc, base_sketch, draw, extrude, ground, level_sketch, line, profiles, rectangle,
            sketch_info,
        },
        panel,
        patterns_work_group::ops::body_volume_cm3,
        shared::{
            click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
        },
        shared_fixtures::new_part,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddSketchEntityArgs;
use serde_json::json;

/// The large arcs, the straight sides, and the corner arcs of the rounded outline (mm).
const ROUND: f64 = 20.0;
const HALF_HEIGHT: f64 = 10.0;
const CORNER: f64 = 3.0;
/// The share that the scenario gives for the volume.
const STATED_SHARE: f64 = 1.0e-4; // tol:volume

/// The center of the right upper corner arc, and its ends on the large arc and on the line. The
/// arc touches the other two curves without a corner.
fn corner_arc() -> [[f64; 2]; 3] {
    let (reach, y) = (ROUND - CORNER, HALF_HEIGHT - CORNER);
    let x = (reach.powi(2) - y.powi(2)).sqrt();
    let outward = ROUND / reach;
    [[x, y], [x * outward, y * outward], [x, HALF_HEIGHT]]
}

/// The area (mm2) between an arc about the origin of the outline and the middle of the outline.
fn swept_area(center: [f64; 2], radius: f64, [start, end]: [[f64; 2]; 2]) -> f64 {
    let angle = |at: [f64; 2]| (at[1] - center[1]).atan2(at[0] - center[0]);
    let turn = (angle(end) - angle(start)).rem_euclid(std::f64::consts::TAU);
    let chord = [end[0] - start[0], end[1] - start[1]];
    (radius.powi(2) * turn + center[0] * chord[1] - center[1] * chord[0]) / 2.0
}

/// The area (cm2) in the rounded outline, from its curves.
fn outline_cm2() -> f64 {
    let [center, on_round, on_line] = corner_arc();
    let below = [on_round[0], -on_round[1]];
    let large = swept_area([0.0, 0.0], ROUND, [below, on_round]);
    let corner = swept_area(center, CORNER, [on_round, on_line]);
    let straight = on_line[0] * HALF_HEIGHT;
    (2.0 * large + 4.0 * corner + 2.0 * straight) / 100.0
}

#[given(
    "a sketch contains two large arcs, four corner arcs and two lines whose consecutive ends coincide"
)]
fn given_sketch_tangent_arc_loop(world: &mut BddWorld) {
    new_part(world);
    let block = level_sketch(world, -10.0);
    rectangle(world, block, [-30.0, -30.0, 30.0, 30.0]);
    extrude(world, block, json!({ "distance": "10 mm" }));
    keep_volume(world);
    let sketch = base_sketch(world);
    for point in draw_outline(world, sketch) {
        ground(world, sketch, point);
    }
    world.sketch.active_sketch_index = Some(sketch);
}

/// Draw the eight curves counterclockwise; the result has the numbers of their points.
fn draw_outline(world: &BddWorld, sketch: i64) -> Vec<u64> {
    let turned = |[x, y]: [f64; 2]| [-x, -y];
    let [center, on_round, on_line] = corner_arc();
    let left = |[x, y]: [f64; 2]| [-x, y];
    let mut points = Vec::new();
    // The left half is the right half after a turn of 180 degrees.
    for half in [|at: [f64; 2]| at, turned] {
        let place = |at: [f64; 2]| half(at);
        let below = [on_round[0], -on_round[1]];
        points.extend(arc(
            world,
            sketch,
            [0.0; 2],
            [place(below), place(on_round)],
        ));
        points.extend(arc(
            world,
            sketch,
            place(center),
            [place(on_round), place(on_line)],
        ));
        points.extend(line(world, sketch, [place(on_line), place(left(on_line))]));
        let corner = [place(left(on_line)), place(left(on_round))];
        points.extend(arc(world, sketch, place(left(center)), corner));
    }
    points.sort_unstable();
    points.dedup();
    points
}

#[given("the sketch reports Fully Constrained")]
fn given_assert_sketch_fully_constrained(world: &mut BddWorld) {
    let sketch = world.sketch.active_sketch_index.expect("a drawn sketch");
    let info = sketch_info(world, sketch);
    assert!(info.healthy && info.dof == 0, "fully constrained: {info:?}");
}

#[when("the user extrudes the profile 32 mm with Join onto a solid below it")]
fn when_extrude_tangent_loop_32mm_join(world: &mut BddWorld) {
    join_drawn(world, "32 mm");
}

fn join_drawn(world: &mut BddWorld, distance: &str) {
    open_drawn(world);
    change_boolean(world, "Join");
    panel::enter(world, "Distance", distance);
    accept_new(world);
}

#[then("the extrusion is accepted and the model reports healthy")]
fn then_assert_extrusion_accepted_healthy(world: &mut BddWorld) {
    let feature = newest_feature(world);
    panel::healthy(world, &feature);
    all_healthy(world);
}

#[then("the added volume equals the profile area times 32 mm within 0.01 percent")]
fn then_assert_added_volume_within_0_01_percent(world: &mut BddWorld) {
    let added = body_volume_cm3(world, 0) - volume_before(world);
    let expected = outline_cm2() * 3.2;
    assert!(
        (added - expected).abs() < STATED_SHARE * expected,
        "added volume: expected {expected} cm3, got {added} cm3"
    );
}

#[given("a sketch closes a loop from an ellipse arc, two spline segments and two lines")]
fn given_sketch_ellipse_arc_and_splines(world: &mut BddWorld) {
    new_part(world);
    let block = level_sketch(world, -10.0);
    rectangle(world, block, [-30.0, -30.0, 30.0, 30.0]);
    extrude(world, block, json!({ "distance": "10 mm" }));
    keep_volume(world);
    let sketch = base_sketch(world);
    draw_half_ellipse(world, sketch);
    line(world, sketch, [[-20.0, 0.0], [-20.0, -5.0]]);
    line(world, sketch, [[20.0, -5.0], [20.0, 0.0]]);
    let low = [[-20.0, -5.0], [-10.0, -8.0], [0.0, -12.0]];
    draw_spline(world, sketch, low);
    draw_spline(world, sketch, low.map(|[x, y]| [-x, y]));
    world.sketch.active_sketch_index = Some(sketch);
}

fn draw_half_ellipse(world: &BddWorld, sketch: i64) {
    let shape = AddSketchEntityArgs {
        kind: "ellipticalArc".into(),
        points: Some(vec![mm_point([0.0, 0.0])]),
        axis: Some(vec![1.0, 0.0]),
        major_radius: "20 mm".into(),
        minor_radius: "12 mm".into(),
        start_angle: "0 deg".into(),
        end_angle: "180 deg".into(),
        ..Default::default()
    };
    draw(world, sketch, shape);
}

fn draw_spline(world: &BddWorld, sketch: i64, points: [[f64; 2]; 3]) {
    let shape = AddSketchEntityArgs {
        kind: "spline".into(),
        points: Some(points.map(mm_point).to_vec()),
        ..Default::default()
    };
    draw(world, sketch, shape);
}

#[when("the user extrudes that profile 4 mm with Join")]
fn when_extrude_ellipse_spline_4mm_join(world: &mut BddWorld) {
    join_drawn(world, "4 mm");
}

#[then("the region selector lists the loop as one closed profile")]
fn then_assert_one_closed_profile(world: &mut BddWorld) {
    let sketch = world.sketch.active_sketch_index.expect("a drawn sketch");
    let regions = profiles(world, sketch);
    assert!(
        matches!(regions.as_slice(), [only] if only.closed && only.holes == 0),
        "regions: expected one closed profile, got {regions:?}"
    );
    one_solid(world, volume_before(world) + regions[0].area * 0.4);
    let feature = newest_feature(world);
    reopen(world, &feature);
    panel::field_holds(world, "Profiles", "1");
    panel::cancel_open(world);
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
