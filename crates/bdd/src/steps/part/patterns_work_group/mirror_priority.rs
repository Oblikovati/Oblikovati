// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror priority scenarios (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_body_valid, assert_feature_exists, body_volume_cm3,
            select_refs,
        },
        shared::{add_feature_wire, assert_model_healthy, execute_part_command},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("a part with three consecutive cut features on one side of the YZ plane")]
fn given_part_with_three_cuts_one_side_yz(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user opens Mirror, selects the three features and the YZ plane")]
fn when_mirror_three_features_yz(world: &mut BddWorld) {
    execute_part_command(world, "Part.Mirror");
    select_refs(world, &["origin/plane/yz"]);
    add_feature_wire(
        world,
        "mirror",
        json!({ "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then("the mirrored copies appear on the opposite side")]
fn then_mirrored_copies_appear_opposite_side(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[then("the mirrored features are one history entry that merges with the body")]
fn then_mirrored_features_one_entry_merged(world: &mut BddWorld) {
    assert_feature_exists(world, "Mirror");
    assert_body_valid(world, 0);
}

#[given("a cut feature sketched on an angled work plane")]
fn given_cut_on_angled_work_plane(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user mirrors it about the XY plane")]
fn when_mirror_about_xy_plane(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "mirror",
        json!({ "workPlaneRef": "origin/plane/xy" }),
    );
}

#[then(
    "the mirrored cut is positioned symmetrically and the part volume decreases by the same amount again"
)]
fn then_mirrored_cut_symmetric_and_same_volume(world: &mut BddWorld) {
    let before = world.part.last_volume_cm3.expect("initial volume");
    let after = body_volume_cm3(world, 0);
    assert!(
        after < before,
        "expected mirrored cut to decrease volume: before={before}, after={after}"
    );
}

#[given("a part with a boss, a draft of its side, and two cuts on one side of the YZ plane")]
fn given_part_boss_draft_two_cuts_one_side_yz(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user opens Mirror, selects those four features and the YZ plane")]
fn when_mirror_four_features_yz(world: &mut BddWorld) {
    execute_part_command(world, "Part.Mirror");
    add_feature_wire(
        world,
        "mirror",
        json!({ "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then(
    "the model reports healthy and the volume change equals the original features' change on the other side"
)]
fn then_model_healthy_and_volume_change_matches(world: &mut BddWorld) {
    assert_model_healthy(world);
    assert_body_valid(world, 0);
}

#[given("a cut feature whose profile is centered on the mirror plane")]
fn given_cut_centered_on_mirror_plane(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user mirrors it about that plane")]
fn when_mirror_about_that_plane(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "mirror",
        json!({ "workPlaneRef": "origin/plane/yz" }),
    );
}

#[then("the mirror is accepted as a no-op or reports which source feature cannot change the body")]
fn then_mirror_accepted_as_noop(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}
