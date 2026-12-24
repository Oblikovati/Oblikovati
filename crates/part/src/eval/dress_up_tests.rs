// SPDX-License-Identifier: GPL-2.0-only
//! An assembly feature rounds, bevels, or moves a part of a copy, and the part keeps its shape.
use super::{
    EvaluatedPart, dress_up::DressUp, evaluated_tests::face_keys_of_all_bodies, overlap_tests::*,
};
use crate::kernel::{ReferenceShape, body_queries::hex_key};
use std::f64::consts::PI;

fn assert_volume(part: &EvaluatedPart, expected: f64) {
    let bodies = part.assembly_body_summaries().unwrap();
    let actual: f64 = bodies.iter().map(|b| b.properties.geometry.volume).sum();
    assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
}

/// The keys of the entities whose geometry agrees with `wanted`.
fn keys(part: &EvaluatedPart, wanted: impl Fn(&ReferenceShape) -> bool) -> Vec<String> {
    let slots = part.live_body_slots().into_iter();
    let edges = slots.flat_map(|(body, _)| part.subentity_reference_keys(body).unwrap());
    let all = edges.chain(face_keys_of_all_bodies(part));
    let texts = all.map(|key| hex_key(&key));
    let is_wanted = |key: &String| part.reference_shape(key).is_ok_and(|shape| wanted(&shape));
    texts.filter(is_wanted).collect()
}

/// The four edges of the block that go along Z.
fn upright_edges(part: &EvaluatedPart) -> Vec<String> {
    keys(
        part,
        |shape| matches!(shape, ReferenceShape::Line { along, .. } if along[2].abs() > 0.5),
    )
}

fn face_toward(part: &EvaluatedPart, direction: [f64; 3]) -> Vec<String> {
    keys(part, |shape| match shape {
        ReferenceShape::Plane { normal, .. } => {
            (0..3).all(|axis| (normal[axis] - direction[axis]).abs() < 1e-9)
        }
        _ => false,
    })
}

#[test]
fn a_fillet_and_a_chamfer_have_the_exact_volume() {
    let block = block_part();
    let edges = upright_edges(&block);
    assert_eq!(edges.len(), 4);
    let corner = 0.5 * 0.5 * 2.0;
    let round = DressUp::Fillet { radius: 0.5 };
    let rounded = block.dressed(1, &round, &edges).unwrap();
    assert_volume(&rounded.part, 8.0 - 4.0 * corner * (1.0 - PI / 4.0));
    let bevel = DressUp::Chamfer { distance: 0.5 };
    let bevelled = block.dressed(1, &bevel, &edges[..1]).unwrap();
    assert_volume(&bevelled.part, 8.0 - corner / 2.0);
    assert_volume(&block, 8.0);
}

#[test]
fn a_reference_of_another_part_changes_nothing_and_is_not_found() {
    let block = block_part();
    let mut edges = vec!["00ff".to_owned()];
    let round = DressUp::Fillet { radius: 0.5 };
    let same = block.dressed(1, &round, &edges).unwrap();
    assert!(same.found.is_empty());
    assert_volume(&same.part, 8.0);
    edges.extend(upright_edges(&block));
    let rounded = block.dressed(1, &round, &edges).unwrap();
    assert_eq!(rounded.found.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4]);
    let refused = block.dressed(1, &round, &["not a key".to_owned()]);
    assert!(refused.err().unwrap().to_string().contains("edge"));
}

#[test]
fn a_second_feature_uses_what_the_first_one_left() {
    let block = block_part();
    let edges = upright_edges(&block);
    let bevel = DressUp::Chamfer { distance: 0.5 };
    let once = block.dressed(1, &bevel, &edges[..1]).unwrap().part;
    let twice = once.dressed(2, &bevel, &edges[1..2]).unwrap();
    assert_eq!(twice.found.len(), 1);
    assert_volume(&twice.part, 8.0 - 0.5);
    let gone = twice.part.dressed(3, &bevel, &edges[..1]).unwrap();
    assert!(gone.found.is_empty(), "the chamfer removed this edge");
}

#[test]
fn a_moved_face_takes_the_faces_next_to_it_along() {
    let block = block_part();
    let top = face_toward(&block, [0.0, 0.0, 1.0]);
    for (move_z, expected) in [(1.0, 12.0), (-0.5, 6.0)] {
        // The part of the vector along the face has no effect on a flat face.
        let translation = [0.3, 0.0, move_z];
        let moved = block.dressed(1, &DressUp::MoveFaces { translation }, &top);
        let moved = moved.unwrap().part;
        assert_volume(&moved, expected);
        let (before, after) = (
            face_keys_of_all_bodies(&block),
            face_keys_of_all_bodies(&moved),
        );
        assert_eq!(before, after, "each face keeps its name");
        assert_eq!(upright_edges(&moved).len(), 4);
    }
}

#[test]
fn a_moved_face_next_to_a_slope_grows_with_it() {
    let block = block_part();
    let bevel = DressUp::Chamfer { distance: 0.5 };
    let bevelled = block
        .dressed(1, &bevel, &upright_edges(&block))
        .unwrap()
        .part;
    let right = face_toward(&bevelled, [1.0, 0.0, 0.0]);
    let translation = [0.25, 0.0, 0.0];
    let moved = bevelled.dressed(2, &DressUp::MoveFaces { translation }, &right);
    // The two slopes go on at 45 degrees: the face is 1 cm wide before and 0.5 cm after.
    let strip = 0.25 * (1.0 + 0.5) / 2.0 * 2.0;
    assert_volume(&moved.unwrap().part, 7.0 + strip);
}

#[test]
fn a_move_that_removes_a_face_or_moves_a_curved_one_is_refused() {
    let block = block_part();
    let top = face_toward(&block, [0.0, 0.0, 1.0]);
    let translation = [0.0, 0.0, -2.5];
    let refused = block.dressed(1, &DressUp::MoveFaces { translation }, &top);
    let refused = refused.err().unwrap().to_string();
    assert!(refused.contains("move of faces"), "{refused}");
    let round = DressUp::Fillet { radius: 0.5 };
    let rounded = block
        .dressed(1, &round, &upright_edges(&block))
        .unwrap()
        .part;
    let curved = keys(&rounded, |s| matches!(s, ReferenceShape::Cylinder { .. }));
    let refused = rounded.dressed(2, &DressUp::MoveFaces { translation }, &curved[..1]);
    let refused = refused.err().unwrap().to_string();
    assert!(refused.contains("curved face"), "{refused}");
}

#[test]
fn a_face_cannot_move_past_a_face_that_does_not_touch_it() {
    let block = block_part();
    // The tool leaves a floor of 1 cm under a notch in the corner.
    let notch = translated([0.5, 0.5, 1.0]);
    let narrow = block.machined(1, "difference", &block, &notch).unwrap();
    let bottom = face_toward(&narrow, [0.0, 0.0, -1.0]);
    let up = |z| DressUp::MoveFaces {
        translation: [0.0, 0.0, z],
    };
    assert_eq!(bottom.len(), 1);
    assert!(narrow.dressed(2, &up(0.5), &bottom).is_ok());
    let refused = narrow.dressed(2, &up(1.5), &bottom);
    let refused = refused.err().expect("a refusal").to_string();
    assert!(refused.contains("move of faces"), "{refused}");
}

#[test]
fn a_face_of_a_mirrored_tool_moves_to_its_own_outside() {
    let block = block_part();
    let mut mirrored = translated([1.0, 0.0, 1.0]);
    mirrored[0] = -1.0;
    let step = block.machined(1, "difference", &block, &mirrored).unwrap();
    assert_volume(&step, 6.0);
    let floors = face_toward(&step, [0.0, 0.0, 1.0]);
    let is_floor = |key: &&String| match step.reference_shape(key).unwrap() {
        ReferenceShape::Plane { at, .. } => at[2] < 1.5,
        _ => false,
    };
    let floor: Vec<String> = floors.iter().filter(is_floor).cloned().collect();
    let translation = [0.0, 0.0, 0.5];
    let raised = step.dressed(2, &DressUp::MoveFaces { translation }, &floor);
    assert_volume(&raised.unwrap().part, 7.0);
}
