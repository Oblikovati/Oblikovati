// SPDX-License-Identifier: GPL-2.0-only
//! A new name of a feature must give the result of a full evaluation, and must not compute the
//! bodies that do not read the name (#4405).
use super::{
    Fixture, fixture,
    topology_name_tests::{mesh_part, name_lines, sheet},
};
use crate::{
    PartDocument, PartEvaluationService,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
};
use serde_json::json;

/// The names and the places of all entities, and the text of each defect.
fn state(doc: &PartDocument, part: &EvaluatedPart) -> Vec<String> {
    let features = doc.features().features().iter();
    let defects = features.map(|it| part.feature_defect_text(it.id()));
    name_lines(part).into_iter().chain(defects).collect()
}

fn full(doc: &PartDocument) -> Vec<String> {
    let mut doc = doc.clone();
    let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    state(&doc, &part)
}

/// Give `id` a new name, go back, and do it again. Gives the number of computed features.
fn renamed(doc: &PartDocument, id: FeatureId) -> usize {
    let (mut before, mut after) = (doc.clone(), doc.clone());
    after.rename_feature(id, "Another name").unwrap();
    let mut again = after.clone();
    let mut eval = PartEvaluationService::new();
    eval.evaluate(&mut before).unwrap();
    let mut computed = 0;
    for doc in [&mut after, &mut before, &mut again] {
        let part = eval.evaluate(doc).unwrap();
        assert_eq!(state(doc, &part), full(doc), "feature {id:?}");
        computed = part.stats().evaluated_features;
    }
    computed
}

/// The number of computed features for a new name of each feature.
fn each_renamed(part: &Fixture) -> Vec<usize> {
    let features = part.doc.features().features().iter();
    features.map(|it| renamed(&part.doc, it.id())).collect()
}

fn line_and_wall() -> Fixture {
    let mut part = fixture();
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [6, 0, 0]] });
    part.add("keypointCurve", line);
    let edge = part.edge([3.0, 0.0, 0.0]);
    let up = json!({ "edgeRefs": [edge], "direction": [0, 0, 1], "distance": "20 mm" });
    part.add("ruledSurface", up);
    part
}

#[test]
fn a_new_name_of_a_mesh_does_not_compute_it_again() {
    let mut part = mesh_part(&sheet(4, 0.0, |_, _| false));
    part.add_box();
    assert_eq!(each_renamed(&part), [0, 0]);
}

#[test]
fn a_feature_that_reads_the_renamed_feature_is_computed_again() {
    assert_eq!(each_renamed(&line_and_wall()), [1, 0]);
}

/// A surface with a source that it knows only by the name.
fn reader_of(name: &str) -> PartFeatureDefinition {
    let refs = SurfacingInputRefs {
        body_refs: vec![SurfacingGeometryRef::surface_body(name, 0)],
        ..Default::default()
    };
    let base = SurfacingOperation::Skin {
        sections: [0.0, 1.0].map(section).to_vec(),
        options: None,
    };
    let definition = SurfacingFeatureDefinition::new_with_refs(base, refs).unwrap();
    PartFeatureDefinition::Surfacing(Box::new(definition))
}

fn section(y: f64) -> crate::surfacing::NurbsCurve3D {
    crate::surfacing::NurbsCurve3D::line([0.0, y, 0.0], [1.0, y, 0.0])
}

/// A reference without an identity loses its feature with the old name, and can find another one.
#[test]
fn a_reference_by_name_gives_the_result_of_a_full_evaluation() {
    for name in ["Another name", "Sheet"] {
        let mut part = line_and_wall();
        let wall = part.doc.features().features()[1].id();
        part.doc.rename_feature(wall, "Sheet").unwrap();
        part.doc.append_feature("Reader", reader_of(name)).unwrap();
        assert_eq!(renamed(&part.doc, wall), 1, "{name}");
    }
}
