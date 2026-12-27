// SPDX-License-Identifier: GPL-2.0-only
//! An assembly feature machines a copy, and the part keeps its shape.
use super::overlap_tests::{IDENTITY, block_part, translated};
use super::{EvaluatedPart, evaluated_tests::face_keys_of_all_bodies};

fn volume(part: &EvaluatedPart) -> f64 {
    let bodies = part.assembly_body_summaries().unwrap();
    bodies.iter().map(|b| b.properties.geometry.volume).sum()
}

fn assert_volume(part: &EvaluatedPart, expected: f64) {
    let actual = volume(part);
    assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
}

#[test]
fn each_operation_gives_the_exact_volume_and_keeps_the_part() {
    let block = block_part();
    let corner = translated([1.0, 1.0, 1.0]);
    for (operation, expected) in [("difference", 7.0), ("union", 15.0), ("intersect", 1.0)] {
        let machined = block.machined(1, operation, &block, &corner).unwrap();
        assert_volume(&machined, expected);
    }
    assert_volume(&block, 8.0);
}

#[test]
fn the_faces_that_stay_keep_their_names() {
    let block = block_part();
    let corner = translated([1.0, 1.0, 1.0]);
    let machined = block.machined(1, "difference", &block, &corner).unwrap();
    let (before, after) = (
        face_keys_of_all_bodies(&block),
        face_keys_of_all_bodies(&machined),
    );
    assert_eq!((before.len(), after.len()), (6, 9));
    assert!(before.iter().all(|key| after.contains(key)));
}

#[test]
fn two_features_in_sequence_give_different_names() {
    let block = block_part();
    let (corner, side) = (translated([1.5, 1.5, 1.5]), translated([-1.5, -1.5, -1.5]));
    let once = block.machined(1, "difference", &block, &corner).unwrap();
    let twice = once.machined(2, "difference", &block, &side).unwrap();
    assert_volume(&twice, 8.0 - 2.0 * 0.125);
    let mut keys = face_keys_of_all_bodies(&twice);
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 12);
}

#[test]
fn a_tool_that_is_apart_changes_nothing_but_cannot_be_the_intersection() {
    let block = block_part();
    let far = translated([9.0, 0.0, 0.0]);
    for operation in ["difference", "union"] {
        let same = block.machined(1, operation, &block, &far).unwrap();
        assert_volume(&same, 8.0);
    }
    assert!(block.machined(1, "intersect", &block, &far).is_err());
    let refused = block.machined(1, "weld", &block, &IDENTITY).err().unwrap();
    assert!(refused.to_string().contains("weld"), "{refused}");
}

#[test]
fn a_mirrored_tool_cuts_on_its_mirrored_side() {
    let block = block_part();
    let mut mirrored = translated([1.0, 0.0, 0.0]);
    mirrored[0] = -1.0;
    let cut = block.machined(1, "difference", &block, &mirrored).unwrap();
    assert_volume(&cut, 4.0);
    let overlap = block.solid_overlaps(&IDENTITY, &block, &mirrored).unwrap();
    assert!((overlap[0].centroid[0] - 0.5).abs() < 1e-9, "{overlap:?}");
}

#[test]
fn a_placement_that_changes_the_size_is_refused() {
    let block = block_part();
    let mut doubled = IDENTITY;
    (doubled[0], doubled[5], doubled[10]) = (2.0, 2.0, 2.0);
    let refused = block.machined(1, "difference", &block, &doubled).err();
    let refused = refused.unwrap().to_string();
    assert!(refused.contains("without a scale"), "{refused}");
}
