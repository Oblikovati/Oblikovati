// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model steps for extended circular and rectangular pattern scenarios (#4405).

use crate::{
    mm_point,
    steps::part::{
        patterns_work_group::{
            ops::{
                assert_body_count, assert_body_count_at_least, assert_body_valid, body_volume_cm3,
            },
            work_plane_2::circle_sketch,
        },
        shared::{add_feature_wire, assert_model_healthy},
        shared_fixtures::new_part,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

pub(in crate::steps::part) fn create_sketch(world: &BddWorld, plane: &str) -> i64 {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index
}

pub(in crate::steps::part) fn add_rect(
    world: &BddWorld,
    sid: i64,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
) {
    let client = world.client().expect("wire client");
    for (p0, p1) in [
        ([x0, y0], [x1, y0]),
        ([x1, y0], [x1, y1]),
        ([x1, y1], [x0, y1]),
        ([x0, y1], [x0, y0]),
    ] {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![mm_point(p0), mm_point(p1)]),
                ..Default::default()
            })
            .expect("sketch.add_entity(line)");
    }
}

pub(super) fn add_circle(world: &BddWorld, sid: i64, center: [f64; 2], radius_mm: f64) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![mm_point(center)]),
            radius: format!("{radius_mm} mm"),
            ..Default::default()
        })
        .expect("sketch.add_entity(circle)");
}

pub(super) fn record_single_source(world: &mut BddWorld, id: i64) {
    let base = world.part.last_volume_cm3.expect("base volume");
    world.part.mirror_sources = vec![id];
    world.part.mirror_source_change_cm3 = Some(body_volume_cm3(world, 0) - base);
}

#[given("a disc with one swept boss off its axis")]
fn given_disc_with_swept_boss(world: &mut BddWorld) {
    new_part(world);
    let disc = circle_sketch(world, "origin/plane/xy", "25 mm");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": disc, "distance": "10 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    let prof = create_sketch(world, "xy");
    add_circle(world, prof, [15.0, 0.0], 3.0);
    let path = create_sketch(world, "xz");
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: path,
            kind: "line".into(),
            points: Some(vec![mm_point([15.0, 10.0]), mm_point([15.0, 22.0])]),
            ..Default::default()
        })
        .expect("sketch.add_entity(line)");
    let id = add_feature_wire(
        world,
        "sweep",
        json!({ "sketchIndex": prof, "pathSketchIndex": path, "operation": "join" }),
    );
    record_single_source(world, id);
}

#[when("the user patterns the sweep 4 times around the disc axis")]
fn when_pattern_sweep_4_times(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        oblikovati_api::wire::featureargs::KIND_PATTERN_CIRCULAR,
        json!({
            "sourceFeatures": src,
            "axisPoint": [0.0, 0.0, 0.0],
            "axisDir": [0.0, 0.0, 1.0],
            "count": 4,
            "angle": "360 deg",
        }),
    );
}

#[then("4 identical bosses are evenly spaced")]
fn then_4_identical_bosses_evenly_spaced(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    let base = world.part.last_volume_cm3.expect("base volume");
    let delta = world.part.mirror_source_change_cm3.expect("boss delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 4.0 * delta)).abs() < 0.05,
        "expected 4 bosses volume, got {actual}"
    );
}

#[given("a flange with one revolved-cut hole off its axis")]
fn given_flange_with_revolved_cut(world: &mut BddWorld) {
    new_part(world);
    let disc = circle_sketch(world, "origin/plane/xy", "30 mm");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": disc, "distance": "10 mm" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    let prof = create_sketch(world, "xz");
    add_rect(world, prof, 18.0, 0.0, 22.0, 10.0);
    let axis_id = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: prof,
            kind: "line".into(),
            points: Some(vec![mm_point([0.0, 0.0]), mm_point([0.0, 10.0])]),
            construction: true,
            ..Default::default()
        })
        .expect("sketch.add_entity(axis)")
        .entity_id;
    let id = add_feature_wire(
        world,
        "revolve",
        json!({
            "sketchIndex": prof,
            "axisRef": format!("entity/{axis_id}"),
            "angle": "20 deg",
            "operation": "cut",
        }),
    );
    record_single_source(world, id);
}

#[when("the user patterns the cut 6 times around the flange axis")]
fn when_pattern_cut_6_times(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        oblikovati_api::wire::featureargs::KIND_PATTERN_CIRCULAR,
        json!({
            "sourceFeatures": src,
            "axisPoint": [0.0, 0.0, 0.0],
            "axisDir": [0.0, 0.0, 1.0],
            "count": 6,
            "angle": "360 deg",
        }),
    );
}

#[then("6 identical holes are evenly spaced")]
fn then_6_identical_holes_evenly_spaced(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    let base = world.part.last_volume_cm3.expect("base volume");
    let delta = world.part.mirror_source_change_cm3.expect("cut delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 6.0 * delta)).abs() < 0.05,
        "expected 6 holes volume, got {actual}"
    );
}

#[given("a part made of one seventh of a rotor as a solid body")]
fn given_one_seventh_rotor(world: &mut BddWorld) {
    new_part(world);
    let sid = create_sketch(world, "xz");
    add_rect(world, sid, 5.0, 0.0, 20.0, 10.0);
    let axis_id = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![mm_point([0.0, 0.0]), mm_point([0.0, 10.0])]),
            construction: true,
            ..Default::default()
        })
        .expect("sketch.add_entity(axis)")
        .entity_id;
    let angle = format!("{} deg", 360.0 / 7.0);
    let id = add_feature_wire(
        world,
        "revolve",
        json!({ "sketchIndex": sid, "axisRef": format!("entity/{axis_id}"), "angle": angle }),
    );
    world.part.mirror_sources = vec![id];
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user patterns the body 7 times around the rotor axis")]
fn when_pattern_rotor_7_times(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        oblikovati_api::wire::featureargs::KIND_PATTERN_CIRCULAR,
        json!({
            "sourceFeatures": src,
            "axisPoint": [0.0, 0.0, 0.0],
            "axisDir": [0.0, 0.0, 1.0],
            "count": 7,
            "angle": "360 deg",
        }),
    );
}

#[then("the full rotor is one solid with 7 times the sector volume")]
fn then_full_rotor_7x_volume(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
    let sector = world.part.last_volume_cm3.expect("sector volume");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - 7.0 * sector).abs() < 0.05,
        "expected 7x sector volume, got {actual}"
    );
}

#[given("a part with a joined boss that does not touch the body at its patterned positions")]
fn given_part_with_joined_boss_disjoint_pattern(world: &mut BddWorld) {
    new_part(world);
    let base = create_sketch(world, "xy");
    add_rect(world, base, -10.0, -10.0, 10.0, 10.0);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": base, "distance": "10 mm" }),
    );
    let boss = create_sketch(world, "xy");
    add_rect(world, boss, 5.0, -3.0, 15.0, 3.0);
    let id = add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": boss, "distance": "10 mm", "operation": "join" }),
    );
    world.part.mirror_sources = vec![id];
}

#[when("the user patterns the boss")]
fn when_pattern_boss(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        oblikovati_api::wire::featureargs::KIND_PATTERN_RECTANGULAR,
        json!({
            "sourceFeatures": src,
            "countX": 3,
            "countY": 1,
            "stepX": [2.5, 0.0, 0.0],
            "stepY": [0.0, 1.0, 0.0],
        }),
    );
}

#[then("the pattern succeeds and the part holds several solid bodies")]
fn then_pattern_holds_several_bodies(world: &mut BddWorld) {
    assert_body_count_at_least(world, 2);
    assert_body_valid(world, 0);
    assert_model_healthy(&world.client().expect("wire client"));
}
