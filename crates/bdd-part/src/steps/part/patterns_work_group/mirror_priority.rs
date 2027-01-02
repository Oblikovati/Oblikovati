// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror priority scenarios (#4305, #4308).

use crate::{
    steps::part::{
        patterns_work_group::{
            mirror_fixtures::{
                VOLUME_TOL_CM3, plate_with_boss_draft_and_cuts, plate_with_centered_cut,
                plate_with_cut_on_angled_plane, plate_with_three_cuts,
            },
            ops::{
                PlanarFace, assert_body_count, assert_body_valid, body_volume_cm3, face_keys,
                feature_ids, model_tree, planar_faces,
            },
        },
        shared::{add_feature_wire, assert_model_healthy, execute_part_command},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::ModelHealthArgs;
use serde_json::json;

const PLANE_MATCH_TOL: f64 = 1.0e-6; // tol:metric
const AXIS_X: usize = 0;
const AXIS_Z: usize = 2;

#[given("a part with three consecutive cut features on one side of the YZ plane")]
fn given_part_with_three_cuts_one_side_yz(world: &mut BddWorld) {
    plate_with_three_cuts(world);
}

#[when("the user opens Mirror, selects the three features and the YZ plane")]
fn when_mirror_three_features_yz(world: &mut BddWorld) {
    execute_part_command(world, "Pattern.Mirror");
    mirror_sources(world, "origin/plane/yz", 3);
}

#[then("the mirrored copies appear on the opposite side")]
fn then_mirrored_copies_appear_opposite_side(world: &mut BddWorld) {
    assert_mirror_doubled_the_change(world);
    assert_body_symmetric(world, AXIS_X);
}

#[then("the mirrored features are one history entry that merges with the body")]
fn then_mirrored_features_one_entry_merged(world: &mut BddWorld) {
    let mirror = world.part.last_feature_id.expect("Mirror feature");
    let ids = feature_ids(world);
    let sources = &world.part.mirror_sources;
    let last_source = ids.iter().position(|id| Some(id) == sources.last());
    let after = last_source.map(|at| &ids[at + 1..]);
    assert_eq!(
        after,
        Some(&[mirror][..]),
        "history {ids:?}, sources {sources:?}"
    );
    assert_body_count(world, 1);
    assert_body_valid(world, 0);
}

#[given("a cut feature sketched on an angled work plane")]
fn given_cut_on_angled_work_plane(world: &mut BddWorld) {
    plate_with_cut_on_angled_plane(world);
}

#[when("the user mirrors it about the XY plane")]
fn when_mirror_about_xy_plane(world: &mut BddWorld) {
    mirror_sources(world, "origin/plane/xy", 1);
}

#[then(
    "the mirrored cut is positioned symmetrically and the part volume decreases by the same amount again"
)]
fn then_mirrored_cut_symmetric_and_same_volume(world: &mut BddWorld) {
    assert_mirror_doubled_the_change(world);
    assert_body_symmetric(world, AXIS_Z);
}

#[given("a part with a boss, a draft of its side, and two cuts on one side of the YZ plane")]
fn given_part_boss_draft_two_cuts_one_side_yz(world: &mut BddWorld) {
    plate_with_boss_draft_and_cuts(world);
}

#[when("the user opens Mirror, selects those four features and the YZ plane")]
fn when_mirror_four_features_yz(world: &mut BddWorld) {
    execute_part_command(world, "Pattern.Mirror");
    mirror_sources(world, "origin/plane/yz", 4);
}

#[then(
    "the model reports healthy and the volume change equals the original features' change on the other side"
)]
fn then_model_healthy_and_volume_change_matches(world: &mut BddWorld) {
    assert_model_healthy(&world.client().expect("wire client"));
    assert_body_valid(world, 0);
    assert_mirror_doubled_the_change(world);
}

#[given("a cut feature whose profile is centered on the mirror plane")]
fn given_cut_centered_on_mirror_plane(world: &mut BddWorld) {
    plate_with_centered_cut(world);
}

#[when("the user mirrors it about that plane")]
fn when_mirror_about_that_plane(world: &mut BddWorld) {
    mirror_sources(world, "origin/plane/yz", 1);
}

#[then("the mirror is accepted as a no-op or reports which source feature cannot change the body")]
fn then_mirror_accepted_as_noop(world: &mut BddWorld) {
    let reasons = unhealthy_reasons(world);
    if reasons.is_empty() {
        let expected = plate_volume(world) + source_change(world);
        assert_volume(world, expected);
        assert_body_valid(world, 0);
        return;
    }
    let source = source_name(world);
    assert!(
        reasons.iter().any(|reason| reason.contains(&source)),
        "the refusal must name the source feature {source:?}, got {reasons:?}"
    );
}

fn mirror_sources(world: &mut BddWorld, plane: &str, count: usize) {
    let sources = world.part.mirror_sources.clone();
    assert_eq!(sources.len(), count, "source features {sources:?}");
    let args = json!({ "sourceFeatureIds": sources, "workPlaneRef": plane });
    add_feature_wire(world, "mirror", args);
}

fn plate_volume(world: &BddWorld) -> f64 {
    world.part.last_volume_cm3.expect("plate volume")
}

fn source_change(world: &BddWorld) -> f64 {
    let change = world.part.mirror_source_change_cm3;
    change.expect("volume change of the source features")
}

fn assert_mirror_doubled_the_change(world: &BddWorld) {
    let expected = plate_volume(world) + 2.0 * source_change(world);
    assert_volume(world, expected);
}

fn assert_volume(world: &BddWorld, expected: f64) {
    let actual = body_volume_cm3(world, 0);
    assert!(
        (actual - expected).abs() < VOLUME_TOL_CM3,
        "expected a volume of {expected} cm3, got {actual} cm3"
    );
}

/// Each planar face must have its mirror image on the other side of the origin plane of `axis`.
fn assert_body_symmetric(world: &BddWorld, axis: usize) {
    let faces = planar_faces(world, 0);
    let all = face_keys(world, 0).len();
    assert_eq!(faces.len(), all, "expected only planar faces");
    for face in &faces {
        let mut normal = face.normal;
        normal[axis] = -normal[axis];
        let count = |normal| {
            let same = |other: &&PlanarFace| other.matches(normal, face.offset, PLANE_MATCH_TOL);
            faces.iter().filter(same).count()
        };
        let (images, twins) = (count(normal), count(face.normal));
        assert_eq!(
            images, twins,
            "{face:?} has no mirror image about axis {axis}"
        );
    }
}

fn unhealthy_reasons(world: &BddWorld) -> Vec<String> {
    let client = world.client().expect("wire client");
    let health = client.analysis().model_health(&ModelHealthArgs::default());
    let unhealthy = health.expect("analysis.modelHealth").unhealthy;
    let entries = unhealthy.unwrap_or_default().into_iter();
    entries.map(|entry| entry.reason).collect()
}

fn source_name(world: &BddWorld) -> String {
    let source = world.part.mirror_sources[0];
    let tree = model_tree(world).features.unwrap_or_default();
    let feature = tree.into_iter().find(|feature| feature.id as i64 == source);
    feature
        .map(|feature| feature.name)
        .unwrap_or_else(|| panic!("no feature {source}"))
}
