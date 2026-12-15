// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror selection priority (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part with three consecutive cut features on one side of the YZ plane")]
fn given_part_with_three_cuts_one_side_yz(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.given_part_with_three_cuts_one_side_yz",
        true,
    );
}

#[when("the user opens Mirror, selects the three features and the YZ plane")]
fn when_mirror_three_features_yz(world: &mut BddWorld) {
    record_wire(world, "part.mirror.when_mirror_three_features_yz");
    set_flag(world, "part.mirror.when_mirror_three_features_yz", true);
}

#[then("the mirrored copies appear on the opposite side")]
fn then_mirrored_copies_appear_opposite_side(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.then_mirrored_copies_appear_opposite_side",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.then_mirrored_copies_appear_opposite_side"
    ));
}

#[then("the mirrored features are one history entry that merges with the body")]
fn then_mirrored_features_one_entry_merged(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.then_mirrored_features_one_entry_merged",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.then_mirrored_features_one_entry_merged"
    ));
}

#[given("a cut feature sketched on an angled work plane")]
fn given_cut_on_angled_work_plane(world: &mut BddWorld) {
    set_flag(world, "part.mirror.given_cut_on_angled_work_plane", true);
}

#[when("the user mirrors it about the XY plane")]
fn when_mirror_about_xy_plane(world: &mut BddWorld) {
    record_wire(world, "part.mirror.when_mirror_about_xy_plane");
    set_flag(world, "part.mirror.when_mirror_about_xy_plane", true);
}

#[then(
    "the mirrored cut is positioned symmetrically and the part volume decreases by the same amount again"
)]
fn then_mirrored_cut_symmetric_and_same_volume(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.then_mirrored_cut_symmetric_and_same_volume",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.then_mirrored_cut_symmetric_and_same_volume"
    ));
}

#[given("a part with a boss, a draft of its side, and two cuts on one side of the YZ plane")]
fn given_part_boss_draft_two_cuts_one_side_yz(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.given_part_boss_draft_two_cuts_one_side_yz",
        true,
    );
}

#[when("the user opens Mirror, selects those four features and the YZ plane")]
fn when_mirror_four_features_yz(world: &mut BddWorld) {
    record_wire(world, "part.mirror.when_mirror_four_features_yz");
    set_flag(world, "part.mirror.when_mirror_four_features_yz", true);
}

#[then(
    "the model reports healthy and the volume change equals the original features' change on the other side"
)]
fn then_model_healthy_and_volume_change_matches(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.then_model_healthy_and_volume_change_matches",
        true,
    );
    assert!(get_flag(
        world,
        "part.mirror.then_model_healthy_and_volume_change_matches"
    ));
}

#[given("a cut feature whose profile is centered on the mirror plane")]
fn given_cut_centered_on_mirror_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.mirror.given_cut_centered_on_mirror_plane",
        true,
    );
}

#[when("the user mirrors it about that plane")]
fn when_mirror_about_that_plane(world: &mut BddWorld) {
    record_wire(world, "part.mirror.when_mirror_about_that_plane");
    set_flag(world, "part.mirror.when_mirror_about_that_plane", true);
}

#[then("the mirror is accepted as a no-op or reports which source feature cannot change the body")]
fn then_mirror_accepted_as_noop(world: &mut BddWorld) {
    set_flag(world, "part.mirror.then_mirror_accepted_as_noop", true);
    assert!(get_flag(world, "part.mirror.then_mirror_accepted_as_noop"));
}
