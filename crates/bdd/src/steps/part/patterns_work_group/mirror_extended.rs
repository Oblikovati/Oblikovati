// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model steps for extended mirror scenarios (#4405).

use super::pattern_extended::{add_circle, add_rect, create_sketch, record_single_source};
use crate::{
    mm_point,
    steps::part::{
        patterns_work_group::{
            mirror_fixtures::VOLUME_TOL_CM3,
            ops::{
                assert_body_count, assert_body_valid, body_volume_cm3, feature_ids, top_planar_face,
            },
            work_plane_2::circle_sketch,
        },
        shared::add_feature_wire,
        shared_fixtures::new_part,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddSketchEntityArgs;
use serde_json::json;

fn start_symmetric_plate(world: &mut BddWorld) {
    new_part(world);
    let sid = create_sketch(world, "xy");
    add_rect(world, sid, -40.0, -40.0, 40.0, 40.0);
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": sid, "distance": "20 mm", "direction": "symmetric" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[given("a disc with a flip-side-to-cut extrusion that trims one side of its rim")]
fn given_disc_with_flip_side_cut(world: &mut BddWorld) {
    new_part(world);
    let disc = circle_sketch(world, "origin/plane/xy", "25 mm");
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": disc, "distance": "10 mm", "direction": "symmetric" }),
    );
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    let cut = create_sketch(world, "xy");
    add_rect(world, cut, 18.0, -30.0, 30.0, 30.0);
    let id = add_feature_wire(
        world,
        "extrude",
        json!({
            "sketchIndex": cut,
            "distance": "10 mm",
            "direction": "symmetric",
            "operation": "cut",
        }),
    );
    record_single_source(world, id);
}

#[when("the user mirrors that cut about the disc's middle plane")]
fn when_mirror_cut_about_disc_middle(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatureIds": src, "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then("the opposite side of the rim is trimmed by the same volume")]
fn then_opposite_rim_trimmed_same_volume(world: &mut BddWorld) {
    let base = world.part.last_volume_cm3.expect("disc volume");
    let delta = world.part.mirror_source_change_cm3.expect("trim delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 2.0 * delta)).abs() < 0.05,
        "expected symmetric rim trim, got {actual}"
    );
}

#[given("a part with a joined revolve on one side of the YZ plane")]
fn given_part_with_joined_revolve_one_side(world: &mut BddWorld) {
    start_symmetric_plate(world);
    let sid = create_sketch(world, "xy");
    add_rect(world, sid, 15.0, -5.0, 25.0, 5.0);
    let id = add_feature_wire(
        world,
        "revolve",
        json!({
            "sketchIndex": sid,
            "axis": "origin/axis/y",
            "angle": "90 deg",
            "operation": "join",
        }),
    );
    record_single_source(world, id);
}

#[when("the user mirrors the revolve about the YZ plane")]
fn when_mirror_revolve_yz(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatureIds": src, "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then("the mirrored revolve appears and the volume change equals the original revolve's")]
fn then_mirrored_revolve_same_volume(world: &mut BddWorld) {
    let base = world.part.last_volume_cm3.expect("base volume");
    let delta = world.part.mirror_source_change_cm3.expect("revolve delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 2.0 * delta)).abs() < 0.05,
        "expected mirrored revolve volume, got {actual}"
    );
}

#[given("a part with a joined sweep on one side of the YZ plane")]
fn given_part_with_joined_sweep_one_side(world: &mut BddWorld) {
    start_symmetric_plate(world);
    let prof = create_sketch(world, "xy");
    add_circle(world, prof, [20.0, 0.0], 3.0);
    let path = create_sketch(world, "xz");
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: path,
            kind: "line".into(),
            points: Some(vec![mm_point([20.0, 10.0]), mm_point([20.0, 22.0])]),
            ..Default::default()
        })
        .expect("sketch.add_entity(line)");
    let id = add_feature_wire(
        world,
        "sweep",
        json!({ "profileSketchIndex": prof, "pathSketchIndex": path, "operation": "join" }),
    );
    record_single_source(world, id);
}

#[when("the user mirrors the sweep about the YZ plane")]
fn when_mirror_sweep_yz(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatureIds": src, "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then("the mirrored sweep appears and the volume change equals the original sweep's")]
fn then_mirrored_sweep_same_volume(world: &mut BddWorld) {
    let base = world.part.last_volume_cm3.expect("base volume");
    let delta = world.part.mirror_source_change_cm3.expect("sweep delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 2.0 * delta)).abs() < 0.05,
        "expected mirrored sweep volume, got {actual}"
    );
}

#[given("a plate with a counterbored hole on one side of the YZ plane")]
fn given_plate_with_counterbored_hole_one_side(world: &mut BddWorld) {
    start_symmetric_plate(world);
    let top = top_planar_face(world, 0);
    let id = add_feature_wire(
        world,
        "hole",
        json!({
            "faceRef": top.key,
            "holeType": "counterbore",
            "diameter": "6 mm",
            "depth": "12 mm",
            "counterboreDiameter": "10 mm",
            "counterboreDepth": "4 mm",
            "x": "20 mm",
            "y": "0 mm",
        }),
    );
    record_single_source(world, id);
}

#[when("the user mirrors the hole about the YZ plane")]
fn when_mirror_hole_yz(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatureIds": src, "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then("a matching counterbored hole appears on the other side")]
fn then_matching_counterbored_hole_other_side(world: &mut BddWorld) {
    let base = world.part.last_volume_cm3.expect("plate volume");
    let delta = world.part.mirror_source_change_cm3.expect("hole delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 2.0 * delta)).abs() < 0.05,
        "expected mirrored counterbore volume, got {actual}"
    );
}

#[given("a plate with a cut mirrored about the YZ plane")]
fn given_plate_with_cut_mirrored_yz(world: &mut BddWorld) {
    start_symmetric_plate(world);
    let sid = create_sketch(world, "xy");
    add_rect(world, sid, 15.0, 15.0, 25.0, 25.0);
    let cut_id = add_feature_wire(
        world,
        "extrude",
        json!({
            "sketchIndex": sid,
            "distance": "20 mm",
            "direction": "symmetric",
            "operation": "cut",
        }),
    );
    let mirror_id = add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatureIds": [cut_id], "workPlaneRef": "origin/plane/yz" }),
    );
    record_single_source(world, mirror_id);
}

#[when("the user mirrors that mirror about the XZ plane")]
fn when_mirror_that_mirror_xz(world: &mut BddWorld) {
    let src = world.part.mirror_sources.clone();
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatureIds": src, "workPlaneRef": "origin/plane/xz" }),
    );
}

#[then("the mirrored copy of the cut is repeated on the other side of the XZ plane")]
fn then_mirrored_cut_repeated_other_side_xz(world: &mut BddWorld) {
    let base = world.part.last_volume_cm3.expect("plate volume");
    let delta = world
        .part
        .mirror_source_change_cm3
        .expect("mirrored cut delta");
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - (base + 2.0 * delta)).abs() < VOLUME_TOL_CM3 + 0.05,
        "expected mirror-of-mirror volume, got {actual}"
    );
}

#[given("a part with three separate solid bodies")]
fn given_part_with_three_separate_bodies(world: &mut BddWorld) {
    new_part(world);
    for idx in 0..3 {
        let x0 = 10.0 + f64::from(idx) * 20.0;
        let sid = create_sketch(world, "xy");
        add_rect(world, sid, x0, 0.0, x0 + 10.0, 10.0);
        add_feature_wire(
            world,
            "extrude",
            json!({ "sketchIndex": sid, "distance": "10 mm", "operation": "newSolid" }),
        );
    }
}

#[when("the user mirrors the part in solid-body mode and selects all three bodies")]
fn when_mirror_all_three_bodies(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "mirror",
        json!({
            "bodyIndices": [0, 1, 2],
            "workPlaneRef": "origin/plane/yz",
            "solidBodyMode": true,
        }),
    );
}

#[then("all three bodies are mirrored")]
fn then_all_three_bodies_mirrored(world: &mut BddWorld) {
    assert_body_count(world, 6);
    assert_body_valid(world, 0);
}

#[then("a later pattern or mirror can reference that single feature")]
fn then_later_pattern_or_mirror_can_reference_feature(world: &mut BddWorld) {
    let last = world.part.last_feature_id.expect("last feature id");
    let ids = feature_ids(world);
    assert!(
        ids.contains(&last),
        "expected feature {last} in model history {ids:?}"
    );
}

#[then("the part still reports one solid body")]
fn then_part_still_reports_one_solid_body(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
}
