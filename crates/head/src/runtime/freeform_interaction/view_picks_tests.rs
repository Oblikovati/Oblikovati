// SPDX-License-Identifier: GPL-2.0-only
//! Distances of a click from the parts of a cage (#4405).
use super::*;
use oblikovati_api::wire::FreeformCageFace;

const SQUARE: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [2.0, 2.0, 0.0],
    [0.0, 2.0, 0.0],
];

#[test]
fn a_face_is_near_over_all_of_its_area() {
    assert_eq!(polygon_distance([1.5, 1.8, 0.5], &SQUARE), 0.5);
    assert_eq!(polygon_distance([5.0, 1.0, 0.0], &SQUARE), 3.0);
}

#[test]
fn an_edge_and_a_vertex_have_their_own_distance() {
    assert_eq!(polygon_distance([1.0, 3.0, 0.0], &SQUARE[..2]), 3.0);
    assert_eq!(polygon_distance([0.0, 3.0, 4.0], &SQUARE[..1]), 5.0);
    assert_eq!(polygon_distance([0.0; 3], &[]), f64::MAX);
}

#[test]
fn each_kind_has_the_references_that_model_select_takes() {
    let cage = FreeformGetCageResult {
        vertices: Some(SQUARE.to_vec()),
        faces: Some(vec![FreeformCageFace {
            vertices: Some(vec![0, 1, 2, 3]),
        }]),
        ..Default::default()
    };
    let first = |kind| cage_parts(7, kind, &cage)[0].clone();
    assert_eq!(first(SelectorKind::Vertex).0, "freeform/7/vertex/0");
    assert_eq!(first(SelectorKind::Edge).1.len(), 2);
    assert_eq!(first(SelectorKind::Face).0, "freeform/7/face/0");
    assert_eq!(first(SelectorKind::Body).0, "freeform/7");
}
