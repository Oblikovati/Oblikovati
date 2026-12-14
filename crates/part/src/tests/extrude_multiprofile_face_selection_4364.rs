// SPDX-License-Identifier: GPL-2.0-only
//! Regression test for #4364: multi-profile overlapping-rectangle extrude face identity & resolution.
use crate::{
    document::PartDocument,
    eval::{PartEvaluationService, default_part_policy},
    feature::{
        FeatureEvaluationStatus,
        part::PartFeatureDefinition,
        sketch_prism::{PrismBoolean, SketchPrismDefinition, SketchPrismOutput},
        work_geometry::DatumLength,
    },
    identity::ReferenceEnvelope,
    kernel::{NamedSolid, PrismSurfaceKind},
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use std::collections::BTreeSet;

fn add_rectangle(sk: &mut Sketch2D, base: u64, min: [f64; 2], max: [f64; 2]) {
    let p0 = SketchEntityId(base + 1);
    let p1 = SketchEntityId(base + 2);
    let p2 = SketchEntityId(base + 3);
    let p3 = SketchEntityId(base + 4);
    sk.add_point(p0, [min[0], min[1]]).unwrap();
    sk.add_point(p1, [max[0], min[1]]).unwrap();
    sk.add_point(p2, [max[0], max[1]]).unwrap();
    sk.add_point(p3, [min[0], max[1]]).unwrap();
    sk.add_line(SketchEntityId(base + 5), [p0, p1]).unwrap();
    sk.add_line(SketchEntityId(base + 6), [p1, p2]).unwrap();
    sk.add_line(SketchEntityId(base + 7), [p2, p3]).unwrap();
    sk.add_line(SketchEntityId(base + 8), [p3, p0]).unwrap();
}

#[test]
fn overlapping_rectangles_3_profile_extrude_every_face_resolves_uniquely_4364() {
    let mut doc = PartDocument::new(DocumentId::new(4364).unwrap(), "FaceSelection4364");
    let mut eval = PartEvaluationService::new();
    let mut sk = Sketch2D::default();
    // Two overlapping rectangles forming 3 adjacent closed regions:
    // lower-left L (12 cm^2), overlap [2,4]x[2,4] (4 cm^2), upper-right L (12 cm^2).
    add_rectangle(&mut sk, 100, [0.0, 0.0], [4.0, 4.0]);
    add_rectangle(&mut sk, 200, [2.0, 2.0], [6.0, 6.0]);
    let sketch_id = doc.add_sketch("Sketch1", SketchPlane::xy(), sk).unwrap();
    let profiles = doc
        .discover_sketch_profiles(sketch_id, default_part_policy())
        .unwrap();
    assert_eq!(
        profiles.len(),
        3,
        "two overlapping rectangles must yield 3 adjacent closed profiles"
    );

    let additional: Vec<SketchPrismOutput> = profiles[1..]
        .iter()
        .enumerate()
        .map(|(idx, profile)| SketchPrismOutput {
            slot: (idx + 1) as u32,
            selection: profile.selection(),
        })
        .collect();
    let def = SketchPrismDefinition::new(
        sketch_id,
        profiles[0].selection(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap()
    .with_additional_outputs(additional)
    .unwrap();
    let extrude_id = doc
        .append_feature(
            "Extrusion1",
            PartFeatureDefinition::SketchPrism(Box::new(def)),
        )
        .unwrap();

    let evaluated = eval.evaluate(&mut doc).unwrap();
    let evaluation = evaluated.evaluation();
    let history = evaluated.scope();
    let guid = evaluated.document_guid();
    assert!(
        evaluation
            .health()
            .iter()
            .all(|record| record.status == FeatureEvaluationStatus::Healthy),
        "expected healthy evaluation, got {:?}",
        evaluation.health()
    );
    let bodies: Vec<&NamedSolid> = evaluation.ordered_bodies().collect();
    assert_eq!(
        bodies.len(),
        1,
        "expected 1 merged solid body from 3 touching profiles"
    );

    let mut all_body_keys = BTreeSet::new();
    let mut all_face_keys = BTreeSet::new();
    let mut total_volume = 0.0_f64;

    for (body_idx, body) in bodies.iter().enumerate() {
        let body_key = body
            .body_reference_key(history, guid)
            .expect("body reference key")
            .to_vec();
        assert!(
            all_body_keys.insert(body_key.clone()),
            "duplicate body reference key on body {body_idx}"
        );
        let props = evaluation
            .inspect_body_reference(extrude_id, &body_key, |resolved| {
                resolved.physical_properties(history, guid, &body_key)
            })
            .expect("body key must round-trip via inspect_body_reference");
        total_volume += props.geometry.volume;

        let face_keys = body
            .face_reference_keys(history, guid)
            .expect("face reference keys");
        assert!(
            face_keys.len() >= 6,
            "body {body_idx}: expected at least 6 faces, got {}",
            face_keys.len()
        );
        for face_key in face_keys {
            if ReferenceEnvelope::decode(&face_key).unwrap().kind != 1 {
                continue;
            }
            assert!(
                all_face_keys.insert(face_key.clone()),
                "duplicate face reference key across bodies on body {body_idx}"
            );
            let topo = evaluation
                .inspect_body_reference(extrude_id, &face_key, |resolved| {
                    resolved.face_topology(history, guid, &face_key)
                })
                .expect("face topology must resolve cleanly via inspect_body_reference");
            assert_eq!(topo.surface, PrismSurfaceKind::Plane);
            let center = evaluation
                .inspect_body_reference(extrude_id, &face_key, |resolved| {
                    resolved.face_bounds_center(history, guid, &face_key)
                })
                .expect("face bounds center must resolve cleanly via inspect_body_reference");
            assert!(center.iter().all(|v| v.is_finite()));
            let area = evaluation
                .inspect_body_reference(extrude_id, &face_key, |resolved| {
                    resolved.face_area(history, guid, &face_key)
                })
                .expect("face area must resolve cleanly via inspect_body_reference");
            assert!(area > 0.0 && area.is_finite());
        }
    }

    // Union of [0,4]^2 and [2,6]^2 has area 16 + 16 - 4 = 28 cm^2; depth = 1 cm => volume 28 cm^3.
    assert!(
        (total_volume - 28.0).abs() < 1.0e-5,
        "total volume {total_volume}: expected 28.0 cm^3"
    );
}

fn add_disjoint_two_lump_body(doc: &mut PartDocument) {
    let mut sk = Sketch2D::default();
    add_rectangle(&mut sk, 300, [0.0, 0.0], [2.0, 2.0]);
    add_rectangle(&mut sk, 400, [5.0, 0.0], [7.0, 2.0]);
    let sketch_id = doc
        .add_sketch("DisjointLumps", SketchPlane::xy(), sk)
        .unwrap();
    let profiles = doc
        .discover_sketch_profiles(sketch_id, default_part_policy())
        .unwrap();
    assert_eq!(profiles.len(), 2);
    let extra = vec![SketchPrismOutput {
        slot: 1,
        selection: profiles[1].selection(),
    }];
    let depth = [0.0, 0.0, 2.0].map(DatumLength::Constant);
    let def = SketchPrismDefinition::new(sketch_id, profiles[0].selection(), depth)
        .unwrap()
        .with_additional_outputs(extra)
        .unwrap();
    doc.append_feature(
        "TwoLumps",
        PartFeatureDefinition::SketchPrism(Box::new(def)),
    )
    .unwrap();
}

fn add_auto_join_boss(doc: &mut PartDocument, min: [f64; 2], max: [f64; 2]) {
    let mut join_sk = Sketch2D::default();
    add_rectangle(&mut join_sk, 500, min, max);
    let join_id = doc
        .add_sketch("JoinBoss", SketchPlane::xy(), join_sk)
        .unwrap();
    let join_sel = doc
        .discover_sketch_profiles(join_id, default_part_policy())
        .unwrap()[0]
        .selection();
    let depth = [0.0, 0.0, 2.0].map(DatumLength::Constant);
    let join_def = SketchPrismDefinition::new(join_id, join_sel, depth)
        .unwrap()
        .with_auto_boolean(PrismBoolean::Join)
        .unwrap();
    doc.append_feature(
        "AutoJoinLump",
        PartFeatureDefinition::SketchPrism(Box::new(join_def)),
    )
    .unwrap();
}

#[test]
fn auto_scoped_join_merges_into_multi_lump_solid_body() {
    let mut doc = PartDocument::new(DocumentId::new(4365).unwrap(), "MultiLumpAutoJoin");
    let mut eval = PartEvaluationService::new();
    add_disjoint_two_lump_body(&mut doc);
    add_auto_join_boss(&mut doc, [1.0, 0.0], [3.0, 2.0]);
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let evaluation = evaluated.evaluation();
    let all_healthy = evaluation
        .health()
        .iter()
        .all(|r| r.status == FeatureEvaluationStatus::Healthy);
    assert!(all_healthy, "health={:?}", evaluation.health());
    let bodies: Vec<&NamedSolid> = evaluation.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1);
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let key = bodies[0].body_reference_key(scope, guid).unwrap().to_vec();
    let vol = bodies[0]
        .physical_properties(scope, guid, &key)
        .unwrap()
        .geometry
        .volume;
    assert!((vol - 20.0).abs() < 1.0e-3, "volume={vol}, expected 20.0");
}
