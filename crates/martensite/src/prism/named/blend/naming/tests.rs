// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::identity::SemanticReferenceName;

#[test]
fn ambiguous_direct_history_is_refused() {
    let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let shape = martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox::from_sizes(1., 1., 1.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let face = shapes(&shape, ShapeEnum::Face).unwrap().remove(0);
    let record = |id| BlendHistoryRecord {
        name: SemanticReferenceName::new(document, id, 1, "fixture", "face", &[1])
            .unwrap()
            .encode()
            .unwrap(),
        source: face.clone(),
        generated: Vec::new(),
        modified: Vec::new(),
        deleted: false,
        transient: false,
    };
    let target = record(1);
    let expected = target.name.clone();
    let tool = BlendHistoryRecord {
        transient: true,
        ..record(2)
    };
    assert_eq!(
        direct_name(&[target, tool], &face, 1, document, FeatureId(3)).unwrap(),
        Some(expected),
    );
    assert!(
        direct_name(&[record(1), record(2)], &face, 1, document, FeatureId(3))
            .unwrap_err()
            .contains("unambiguous")
    );
}

#[test]
fn deleted_inputs_accepts_consumed_edge_with_discarded_split_and_rejects_surviving_unnamed_edge() {
    let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let result_shape = martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox::from_sizes(1., 1., 1.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let detached = martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox::from_sizes(2., 2., 2.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let detached_edges = shapes(&detached, ShapeEnum::Edge).unwrap();
    let surviving_edge = shapes(&result_shape, ShapeEnum::Edge).unwrap().remove(0);
    let key = |id| {
        SemanticReferenceName::new(document, id, 2, "fixture", "edge", &[1])
            .unwrap()
            .encode()
            .unwrap()
    };

    let mut history = vec![BlendHistoryRecord {
        name: key(1),
        source: detached_edges[0].clone(),
        generated: Vec::new(),
        modified: vec![detached_edges[1].clone()],
        deleted: false,
        transient: false,
    }];
    let deleted =
        history_index::deleted_inputs_for(&result_shape, &history, &[], &[], &BTreeMap::new())
            .unwrap();
    assert_eq!(deleted, vec![key(1)]);

    history.push(BlendHistoryRecord {
        name: key(2),
        source: surviving_edge,
        generated: Vec::new(),
        modified: Vec::new(),
        deleted: false,
        transient: false,
    });
    let err =
        history_index::deleted_inputs_for(&result_shape, &history, &[], &[], &BTreeMap::new())
            .unwrap_err();
    assert!(
        err.contains("expected a preserved name, a split, or kernel deletion"),
        "unexpected error: {err}"
    );
}
