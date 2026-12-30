// SPDX-License-Identifier: GPL-2.0-only
//! Regression test for three-extrude chain-link body mirror split-lineage retention (#4352).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    document_snapshot,
    oblikovati_martensite::{
        CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
        certified_sketch_regions_with_policy,
    },
    oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{
            FeatureEvaluationStatus,
            mirror::{
                MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorRecipe,
                MirrorSolidOperation,
            },
            sketch_prism::{
                SketchDirectedCurve, SketchPrismDefinition, SketchPrismOutput, SketchPrismRecipe,
                SketchPrismSelection,
            },
            work_geometry::DatumLength,
        },
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::{DocumentGuid, RecipeIdAllocator},
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    },
};

const DOC: &str = "11111111-2222-3333-4444-555555555555";

fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn eval_doc(
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> crate::tests::harness::oblikovati_model::feature::part::PartFeatureEvaluation<
    crate::tests::harness::oblikovati_martensite::NamedSolid,
    crate::tests::harness::oblikovati_martensite::EvaluationFailure,
> {
    let mut backend =
        CertifiedNamedSolidEvaluator::with_optional_policy(history, doc, Some(resolution()));
    backend
        .evaluate_private_candidate(history.snapshot())
        .unwrap()
}

fn discover_selections(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
) -> Vec<SketchPrismSelection> {
    let regions = certified_sketch_regions_with_policy(snapshot, sketch, resolution()).unwrap();
    regions
        .into_iter()
        .map(|region| SketchPrismSelection {
            outer: region
                .outer
                .into_iter()
                .map(|c| SketchDirectedCurve {
                    curve: c.curve,
                    reversed: c.reversed,
                })
                .collect(),
            holes: region
                .holes
                .into_iter()
                .map(|hole| {
                    hole.into_iter()
                        .map(|c| SketchDirectedCurve {
                            curve: c.curve,
                            reversed: c.reversed,
                        })
                        .collect()
                })
                .collect(),
        })
        .collect()
}

fn build_stadium_plate_sketch() -> Sketch2D {
    let mut s = Sketch2D::default();
    let cx = 0.47;
    let r_out = 0.41;
    let r_hole = 0.16;
    let p_c_neg = SketchEntityId(1);
    let p_c_pos = SketchEntityId(2);
    let p_tl = SketchEntityId(3);
    let p_tr = SketchEntityId(4);
    let p_br = SketchEntityId(5);
    let p_bl = SketchEntityId(6);
    s.add_point(p_c_neg, [-cx, 0.0]).unwrap();
    s.add_point(p_c_pos, [cx, 0.0]).unwrap();
    s.add_point(p_tl, [-cx, r_out]).unwrap();
    s.add_point(p_tr, [cx, r_out]).unwrap();
    s.add_point(p_br, [cx, -r_out]).unwrap();
    s.add_point(p_bl, [-cx, -r_out]).unwrap();
    s.add_line(SketchEntityId(10), [p_tl, p_tr]).unwrap();
    s.add_arc(SketchEntityId(11), p_c_pos, [p_br, p_tr], true)
        .unwrap();
    s.add_line(SketchEntityId(12), [p_br, p_bl]).unwrap();
    s.add_arc(SketchEntityId(13), p_c_neg, [p_tl, p_bl], true)
        .unwrap();
    s.add_circle(SketchEntityId(14), p_c_neg, r_hole).unwrap();
    s.add_circle(SketchEntityId(15), p_c_pos, r_hole).unwrap();
    s
}

fn build_two_annuli_sketch(r_outer: f64, r_inner: f64, id_base: u64) -> Sketch2D {
    let mut s = Sketch2D::default();
    let c_neg = SketchEntityId(id_base + 1);
    let c_pos = SketchEntityId(id_base + 2);
    s.add_point(c_neg, [-0.47, 0.0]).unwrap();
    s.add_point(c_pos, [0.47, 0.0]).unwrap();
    s.add_circle(SketchEntityId(id_base + 10), c_neg, r_outer)
        .unwrap();
    s.add_circle(SketchEntityId(id_base + 11), c_neg, r_inner)
        .unwrap();
    s.add_circle(SketchEntityId(id_base + 12), c_pos, r_outer)
        .unwrap();
    s.add_circle(SketchEntityId(id_base + 13), c_pos, r_inner)
        .unwrap();
    s
}

fn commit_extrude(
    history: &mut DocumentEditHistory,
    name: &str,
    sketch: DocumentSketchId,
    mut selections: Vec<SketchPrismSelection>,
    depth: f64,
    join_target: Option<Vec<u8>>,
) {
    let primary = selections.remove(0);
    let additional_outputs: Vec<_> = selections
        .into_iter()
        .enumerate()
        .map(|(idx, selection)| SketchPrismOutput {
            slot: (idx + 1) as u32,
            selection,
        })
        .collect();
    let version = if join_target.is_some() || !additional_outputs.is_empty() {
        6
    } else {
        1
    };
    let prism = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version,
        sketch,
        selection: primary,
        additional_outputs,
        displacement: [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(depth),
        ],
        taper: None,
        second_taper: None,
        reversed_normal: false,
        centered_normal: false,
        flip_side_to_cut: false,
        surface: false,
        thin_feature: None,
        second_depth: None,
        extent: None,
        cut_target: None,
        join_target,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap();
    let tok = history.begin(name).unwrap();
    history
        .edit(&tok, |snap, ids| {
            snap.create_sketch_prism(name, prism.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
}

#[test]
fn chain_link_three_extrude_body_mirror_retains_prior_splits_and_doubles_volume() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    let p1 = SketchPlane::new(
        [0.0, 0.095, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        Default::default(),
    )
    .unwrap();
    let p2 = SketchPlane::new(
        [0.0, 0.215, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        Default::default(),
    )
    .unwrap();
    let p3 = SketchPlane::new(
        [0.0, 0.765, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        Default::default(),
    )
    .unwrap();
    snapshot
        .sketches
        .add(
            DocumentSketchId(1),
            "Plate",
            p1,
            build_stadium_plate_sketch(),
        )
        .unwrap();
    snapshot
        .sketches
        .add(
            DocumentSketchId(2),
            "Bushes",
            p2,
            build_two_annuli_sketch(0.2425, 0.16, 100),
        )
        .unwrap();
    snapshot
        .sketches
        .add(
            DocumentSketchId(3),
            "Rings",
            p3,
            build_two_annuli_sketch(0.325, 0.2425, 200),
        )
        .unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;

    let plate_sel: Vec<_> = discover_selections(&snapshot, DocumentSketchId(1))
        .into_iter()
        .filter(|s| s.holes.len() == 2)
        .collect();
    assert_eq!(plate_sel.len(), 1, "expected stadium plate with 2 holes");
    let sel2: Vec<_> = discover_selections(&snapshot, DocumentSketchId(2))
        .into_iter()
        .filter(|s| s.holes.len() == 1)
        .collect();
    assert_eq!(sel2.len(), 2, "expected 2 annular bushes");
    let sel3: Vec<_> = discover_selections(&snapshot, DocumentSketchId(3))
        .into_iter()
        .filter(|s| s.holes.len() == 1)
        .collect();
    assert_eq!(sel3.len(), 2, "expected 2 annular rings");

    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(500), &[1]).unwrap(),
    )
    .unwrap();

    commit_extrude(
        &mut history,
        "Extrude1",
        DocumentSketchId(1),
        plate_sel,
        0.12,
        None,
    );
    let body_key = eval_doc(&history, doc)
        .ordered_bodies()
        .next()
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    commit_extrude(
        &mut history,
        "Extrude2",
        DocumentSketchId(2),
        sel2,
        0.58,
        Some(body_key.clone()),
    );
    commit_extrude(
        &mut history,
        "Extrude3",
        DocumentSketchId(3),
        sel3,
        0.52,
        Some(body_key.clone()),
    );

    let before_mirror = eval_doc(&history, doc);
    assert!(
        before_mirror
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "before mirror health: {:?}",
        before_mirror.health()
    );
    let pre_body = before_mirror.ordered_bodies().next().unwrap();
    let pre_vol = pre_body.volume(&history, doc).unwrap();
    assert!(
        (pre_vol - 0.41055).abs() < 1e-4,
        "expected pre-mirror volume ~0.41055 cm^3, saw {pre_vol:.6}"
    );
    let pre_faces = pre_body.face_reference_keys(&history, doc).unwrap();
    let pre_splits = pre_body.split_topology_keys().unwrap().clone();
    assert!(
        !pre_splits.is_empty(),
        "expected prior split keys from Extrude3 joining onto Extrude2 (#4352)"
    );

    let mirror_def = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: Vec::new(),
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        mode: MirrorMode::Solid,
        target_body: Some(body_key),
        additional_target_bodies: Vec::new(),
        remove_original: false,
        solid_operation: MirrorSolidOperation::Join,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
        plane_ref: None,
    })
    .unwrap();
    let tok = history.begin("Mirror1").unwrap();
    history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features("Mirror1", mirror_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let after_mirror = eval_doc(&history, doc);
    assert!(
        after_mirror
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "after mirror health: {:?}",
        after_mirror.health()
    );
    let post_body = after_mirror.ordered_bodies().next().unwrap();
    let post_vol = post_body.volume(&history, doc).unwrap();
    assert!(
        (post_vol - 2.0 * pre_vol).abs() < 1e-4,
        "expected post-mirror volume ~0.82110 cm^3, saw {post_vol:.6}"
    );
    let post_faces = post_body.face_reference_keys(&history, doc).unwrap();
    assert_eq!(
        post_faces.len(),
        2 * pre_faces.len(),
        "disjoint mirror join should preserve original faces and add reflected faces"
    );
    let pre_set: std::collections::BTreeSet<&[u8]> = pre_faces.iter().map(Vec::as_slice).collect();
    for orig in &pre_faces {
        assert!(
            post_faces.contains(orig),
            "expected pre-mirror face key to remain live after disjoint mirror join"
        );
    }
    for reflected in post_faces
        .iter()
        .filter(|k| !pre_set.contains(k.as_slice()))
    {
        let derived = crate::identity::DerivedReferenceName::decode(reflected)
            .expect("reflected mirror face must be provenance-derived, not enumerated");
        assert!(
            derived
                .parents()
                .iter()
                .any(|p| pre_set.contains(p.as_slice())),
            "reflected mirror face must reference its source face key"
        );
    }
    assert_eq!(
        post_body.split_topology_keys(),
        Some(&pre_splits),
        "expected prior split keys to be retained verbatim after mirror join"
    );
}
