// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use crate::identity::SemanticReferenceName;

#[test]
fn split_descendants_use_exact_boundary_history_independent_of_result_order() {
    let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let name = |id, kind| {
        SemanticReferenceName::new(document, id, kind, "fixture", "source", &[1])
            .unwrap()
            .encode()
            .unwrap()
    };
    let shape = martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox::from_sizes(1., 1., 1.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let faces = shapes(&shape, ShapeEnum::Face).unwrap();
    let entries = vec![
        (name(1, 1), faces[0].clone()),
        (name(1, 1), faces[1].clone()),
    ];
    let other_edges = shapes(&faces[1], ShapeEnum::Edge).unwrap();
    let edge = shapes(&faces[0], ShapeEnum::Edge)
        .unwrap()
        .into_iter()
        .find(|edge| !other_edges.iter().any(|other| edge.is_same(other)))
        .unwrap();
    let witness = BlendHistoryRecord {
        name: name(2, 2),
        source: edge,
        generated: Vec::new(),
        modified: Vec::new(),
        deleted: false,
        transient: true,
    };
    let feature = FeatureId(3);
    let witness_history = std::slice::from_ref(&witness);
    let witness_index = HistoryIndex::build(witness_history).unwrap();
    let mut first = SplitTopologyNames::new();
    let bound = split_names(
        entries.clone(),
        &witness_index,
        &[],
        None,
        document,
        feature,
        1,
        &mut first,
    )
    .unwrap();
    let mut reversed = entries;
    reversed.reverse();
    let mut second = SplitTopologyNames::new();
    let rebound = split_names(
        reversed.clone(),
        &witness_index,
        &[],
        None,
        document,
        feature,
        1,
        &mut second,
    )
    .unwrap();
    assert_eq!(first, second);
    assert_eq!(first[&name(1, 1)].len(), 2);
    for (key, face) in bound {
        assert!(
            rebound
                .iter()
                .any(|(other, other_face)| other == &key && other_face.is_same(&face))
        );
        assert_ne!(key, name(1, 1));
    }
    let empty_index = HistoryIndex::build(&[]).unwrap();
    let ambiguous = split_names(
        reversed,
        &empty_index,
        &[],
        None,
        document,
        feature,
        1,
        &mut SplitTopologyNames::new(),
    );
    assert!(ambiguous.is_err());
}
#[test]
fn oversized_split_ancestry_uses_a_stable_distinguishing_witness() {
    let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let name = |id, kind| {
        SemanticReferenceName::new(document, id, kind, "fixture", "source", &[1])
            .unwrap()
            .encode()
            .unwrap()
    };
    let first: BTreeSet<_> = (2..22).map(|id| name(id, 2)).collect();
    let mut second = first.clone();
    second.insert(name(22, 2));
    let parent = name(1, 1);
    let feature = FeatureId(23);
    let keys = encode_split_names(
        &parent,
        &[first.clone(), second.clone()],
        document,
        feature,
        1,
    )
    .unwrap();
    let reversed =
        encode_split_names(&parent, &[second, first.clone()], document, feature, 1).unwrap();
    assert_eq!(keys[0], reversed[1]);
    assert_eq!(keys[1], reversed[0]);
    assert_ne!(keys[0], keys[1]);
    assert!(
        encode_split_names(&parent, &[first.clone(), first], document, feature, 1).is_err()
    );
}
