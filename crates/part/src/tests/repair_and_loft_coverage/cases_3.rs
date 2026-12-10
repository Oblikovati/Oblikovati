// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn sketch_loft_validation_evaluation_placed_section_and_conditioned_takeoff() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000004903".parse().unwrap();
    let s0 = SketchLoftSection {
        sketch: DocumentSketchId(1),
        circle: SketchEntityId(102),
    };
    let s1 = SketchLoftSection {
        sketch: DocumentSketchId(2),
        circle: SketchEntityId(202),
    };
    let cl = SketchLoftCenterLine {
        sketch: DocumentSketchId(3),
        line: SketchEntityId(303),
    };

    assert!(SketchLoftDefinition::new([s0, s0]).is_err());
    assert!(
        SketchLoftDefinition::new([
            SketchLoftSection {
                sketch: DocumentSketchId(0),
                circle: SketchEntityId(2)
            },
            s1
        ])
        .is_err()
    );
    assert!(
        LoftTakeoffCondition::new(-1.0, 1.0).is_err()
            && LoftTakeoffCondition::new(181.0, 1.0).is_err()
    );
    assert!(LoftTakeoffCondition::new(45.0, 0.0).is_err());
    assert!(
        SketchLoftPlacedSection::new(0.0, 1.0).is_err()
            && SketchLoftPlacedSection::new(1.0, 1.0).is_err()
    );
    assert!(SketchLoftPlacedSection::new(0.5, -1.0).is_err());

    let solid_def = SketchLoftDefinition::new([s0, s1]).unwrap();
    assert!(
        solid_def
            .clone()
            .with_placed_section(Some(SketchLoftPlacedSection::new(0.5, 1.2).unwrap()))
            .is_err()
    );
    assert!(
        solid_def
            .clone()
            .with_takeoff(Some(LoftTakeoffCondition::new(60.0, 1.0).unwrap()))
            .is_err()
    );
    assert!(
        solid_def
            .clone()
            .with_center_line(SketchLoftCenterLine {
                sketch: DocumentSketchId(1),
                line: SketchEntityId(3)
            })
            .is_err()
    );

    let guided_def = solid_def
        .clone()
        .with_center_line(cl)
        .unwrap()
        .with_placed_section(Some(SketchLoftPlacedSection::new(0.5, 1.44).unwrap()))
        .unwrap();
    let decoded: SketchLoftRecipe =
        serde_json::from_str(&serde_json::to_string(guided_def.recipe()).unwrap()).unwrap();
    assert_eq!(
        SketchLoftDefinition::from_recipe(decoded).unwrap(),
        guided_def
    );

    let (snap, wp_id) = super::cases_2::build_loft_snapshot();
    let reads = guided_def.reads(&snap).unwrap();
    for sid in [1u64, 2, 3] {
        assert!(reads.keys().contains(&FeatureReadKey::Sketch(sid)));
    }
    assert!(reads.keys().contains(&FeatureReadKey::Feature(wp_id)));

    let mut history = TestHistory::new(snap.clone(), RecipeIdAllocator::default()).unwrap();
    fn add_loft(
        history: &mut TestHistory,
        doc: DocumentGuid,
        name: &str,
        def: SketchLoftDefinition,
    ) -> NamedSolid {
        let tok = history.begin(name).unwrap();
        let id = history
            .edit(&tok, |s, ids| s.create_sketch_loft(name, def, ids))
            .unwrap();
        history.commit(&tok, false).unwrap();
        eval_body(history, doc, id)
    }

    // 1. Solid frustum (r1=2, r2=1, h=3 -> vol = 7*pi), 2. Surface loft, 3. Guided+placed, 4. Conditioned takeoff
    let solid_body = add_loft(&mut history, doc, "LoftSolid", solid_def.clone());
    assert!(!solid_body.is_surface());
    let skey = solid_body.body_reference_key(&history, doc).unwrap();
    let solid_vol = solid_body
        .physical_properties(&history, doc, skey)
        .unwrap()
        .geometry
        .volume;
    assert!((solid_vol - 7.0 * PI).abs() < 1e-2);

    let surf_def = solid_def.clone().with_output(SketchLoftOutput::Surface);
    let surf_body = add_loft(&mut history, doc, "LoftSurf", surf_def.clone());
    let sfaces = surf_body.face_reference_keys(&history, doc).unwrap();
    assert!(surf_body.is_surface() && sfaces.len() == 1);
    let straight_area = surf_body.face_area(&history, doc, &sfaces[0]).unwrap();

    let guided_body = add_loft(&mut history, doc, "LoftGuided", guided_def);
    let gkey = guided_body.body_reference_key(&history, doc).unwrap();
    assert!(
        guided_body
            .physical_properties(&history, doc, gkey)
            .unwrap()
            .geometry
            .volume
            > solid_vol * 1.05
    );

    let cond_def = surf_def
        .with_takeoff(Some(LoftTakeoffCondition::new(35.0, 1.6).unwrap()))
        .unwrap();
    let cond_body = add_loft(&mut history, doc, "LoftTakeoff", cond_def);
    let cfaces = cond_body.face_reference_keys(&history, doc).unwrap();
    assert!(cond_body.is_surface() && cfaces.len() == 1);
    assert!((cond_body.face_area(&history, doc, &cfaces[0]).unwrap() - straight_area).abs() > 0.2);

    // 5. Direct kernel refusals, construction circle refusal, and placed_circle() math
    let mk_c = |sk, center, radius| ResolvedLoftCircle {
        source: SketchLoftSection {
            sketch: DocumentSketchId(sk),
            circle: SketchEntityId(2),
        },
        center,
        normal: [0.0, 0.0, 1.0],
        x_direction: [1.0, 0.0, 0.0],
        radius,
    };
    let no_guide = ResolvedSketchLoft {
        sections: [mk_c(1, [0.0, 0.0, 0.0], 2.0), mk_c(2, [0.0, 0.0, 3.0], 1.0)],
        output: SketchLoftOutput::Solid,
        center_line: None,
        placed: None,
        takeoff: None,
    };
    assert_eq!(
        check_loft_guide_closure(&no_guide).unwrap_err().kind(),
        EvaluationFailureKind::InvalidInput
    );
    let off_axis = ResolvedSketchLoft {
        sections: [mk_c(1, [0.0, 0.0, 0.0], 2.0), mk_c(2, [1.5, 0.0, 3.0], 1.0)],
        output: SketchLoftOutput::Surface,
        center_line: None,
        placed: None,
        takeoff: Some(LoftTakeoffCondition::new(60.0, 1.0).unwrap()),
    };
    assert_eq!(
        build_loft(&off_axis, policy()).err().unwrap().kind(),
        EvaluationFailureKind::Unsupported
    );
    let bad_takeoff = ResolvedSketchLoft {
        takeoff: Some(LoftTakeoffCondition::new(60.0, 1.0).unwrap()),
        ..no_guide
    };
    assert_eq!(
        build_loft(&bad_takeoff, policy()).err().unwrap().kind(),
        EvaluationFailureKind::Unsupported
    );

    let mut bad_snap = snap;
    let mut g1 = bad_snap
        .sketches
        .get(DocumentSketchId(1))
        .unwrap()
        .geometry()
        .clone();
    g1.set_curve_construction(&[SketchEntityId(102)], true)
        .unwrap();
    bad_snap
        .sketches
        .replace_geometry(DocumentSketchId(1), g1)
        .unwrap();
    bad_snap.sketches = bad_snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;
    let datums = bad_snap
        .work_geometry
        .evaluate_work_geometry(&bad_snap.parameters)
        .unwrap();
    assert!(solid_def.resolve(&bad_snap, &datums).is_err());

    let guided_in = ResolvedSketchLoft {
        sections: [mk_c(1, [0.0, 0.0, 0.0], 2.0), mk_c(2, [0.0, 0.0, 4.0], 1.0)],
        output: SketchLoftOutput::Solid,
        center_line: Some(ResolvedLoftCenterLine {
            source: cl,
            endpoints: [[0.0, 0.0, 0.0], [0.0, 0.0, 4.0]],
        }),
        placed: Some(SketchLoftPlacedSection::new(0.5, 4.0).unwrap()),
        takeoff: None,
    };
    let placed = guided_in.placed_circle().unwrap();
    assert!((placed.center[2] - 2.0).abs() < 1e-12 && (placed.radius - 3.0).abs() < 1e-12);
}

#[test]
fn part_replay_checkpoints_incremental_tail_rebind_cancel_and_mapping() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000004904".parse().unwrap();
    let mut snap = empty_snapshot();
    snap.parameters
        .insert_expression(1, "depth2", oblikovati_api::types::USER_PARAM, "2 cm")
        .unwrap();
    let (sk1, sel1) = rect_sketch_at(0, [0.0, 0.0], [4.0, 3.0]);
    let (sk2, sel2) = rect_sketch_at(200, [6.0, 0.0], [2.0, 2.0]);
    snap.sketches
        .add(DocumentSketchId(1), "S1", SketchPlane::xy(), sk1)
        .unwrap();
    snap.sketches
        .add(DocumentSketchId(2), "S2", SketchPlane::xy(), sk2)
        .unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;

    let mut history = TestHistory::new(snap, RecipeIdAllocator::default()).unwrap();
    let tok = history.begin("Two Prisms").unwrap();
    let f1 = history
        .create_sketch_prism(
            &tok,
            "Extrude1",
            prism_def(1, sel1, DatumLength::Constant(2.0)),
        )
        .unwrap();
    let f2 = history
        .create_sketch_prism(
            &tok,
            "Extrude2",
            prism_def(2, sel2, DatumLength::Parameter(1)),
        )
        .unwrap();
    history.commit(&tok, false).unwrap();

    let scope = history.evaluation_scope();
    let mut kernel = PartKernelEvaluator::with_policy(&scope, doc, policy());
    let checkpoints = history
        .snapshot()
        .evaluate_part_with_checkpoints(&mut kernel)
        .unwrap();
    assert!(!checkpoints.is_empty() && checkpoints.len() == 3);
    assert!(checkpoints.result().body(f1).is_some() && checkpoints.result().body(f2).is_some());

    // Cancellation & unchanged-candidate refusals
    let mut ck = PartKernelEvaluator::with_policy(&scope, doc, policy());
    assert!(matches!(
        history
            .snapshot()
            .evaluate_part_with_checkpoints_cancellable(&mut ck, || true),
        Err(PartFeatureProgramError::Cancelled { .. })
    ));
    assert!(
        checkpoints
            .replay_candidate_tail(history.snapshot(), &mut kernel)
            .is_err()
    );
    assert!(
        checkpoints
            .replay_candidate_tail_rebound(history.snapshot(), &mut kernel, |b| b
                .capture_current(&scope, doc))
            .is_err()
    );

    // Edit parameter 1 -> tail replay & rebound replay update only f2 (2*2*5 = 20 cm^3)
    let mut edited = history.snapshot().clone();
    edited.parameters.set_expression(1, "5 cm").unwrap();
    let mut tk = PartKernelEvaluator::with_policy(&scope, doc, policy());
    let borrowed = checkpoints.replay_candidate_tail(&edited, &mut tk).unwrap();
    assert!(borrowed.body_count() == 2 && borrowed.has_body(f1) && borrowed.has_body(f2));
    let k2 = borrowed
        .body(f2)
        .unwrap()
        .body_reference_key(&scope, doc)
        .unwrap();
    assert!(
        (borrowed
            .body(f2)
            .unwrap()
            .physical_properties(&scope, doc, k2)
            .unwrap()
            .geometry
            .volume
            - 20.0)
            .abs()
            < 1e-4
    );

    let mut rk = PartKernelEvaluator::with_policy(&scope, doc, policy());
    let rebound = checkpoints
        .replay_candidate_tail_rebound(&edited, &mut rk, |b| b.capture_current(&scope, doc))
        .unwrap();
    assert!(rebound.body(f2).is_some());

    let mut carry_rebinds = 0usize;
    let mut ik = PartKernelEvaluator::with_policy(&scope, doc, policy());
    let carried = checkpoints
        .replay_incremental_rebound(
            history.snapshot(),
            &mut ik,
            None,
            || false,
            |b| {
                carry_rebinds += 1;
                b.capture_current(&scope, doc)
            },
        )
        .unwrap();
    assert_eq!((carried.evaluated_features, carry_rebinds), (0, 2));

    let mut tail_rebinds = 0usize;
    let mut ik2 = PartKernelEvaluator::with_policy(&scope, doc, policy());
    let tail_inc = checkpoints
        .replay_incremental_rebound(
            &edited,
            &mut ik2,
            None,
            || false,
            |b| {
                tail_rebinds += 1;
                b.capture_current(&scope, doc)
            },
        )
        .unwrap();
    assert_eq!((tail_inc.evaluated_features, tail_rebinds), (1, 1));
    let mut rck = PartKernelEvaluator::with_policy(&scope, doc, policy());
    let (recomputed, solved_sketches) = edited
        .recompute_part_with_checkpoints_cancellable(&mut rck, Default::default(), || false)
        .unwrap();
    assert_eq!(
        (recomputed.len(), solved_sketches.sketch_ids().len()),
        (3, 2)
    );

    // try_map_bodies, try_map_owned_bodies, and with_appended_state
    let mapped = checkpoints
        .try_map_bodies(|fid, b| Ok::<_, String>((fid, b.is_surface())))
        .unwrap();
    assert_eq!(mapped.result().body(f1), Some(&(f1, false)));
    assert!(
        checkpoints
            .try_map_bodies(|_, _| Err::<(), _>("err"))
            .is_err()
    );
    let owned = mapped
        .try_map_owned_bodies(|fid, (_, s)| Ok::<_, String>((fid.0, !s)))
        .unwrap();
    assert_eq!(owned.result().body(f2), Some(&(f2.0, true)));
    assert!(checkpoints.with_appended_state(rebound).is_none());

    let (sk3, sel3) = rect_sketch_at(400, [12.0, 0.0], [1.0, 1.0]);
    let tok = history.begin("Extrude3").unwrap();
    history
        .edit(&tok, |s, ids| {
            s.sketches
                .add(DocumentSketchId(3), "S3", SketchPlane::xy(), sk3)
                .unwrap();
            s.sketches = s
                .solve_document_sketches(Default::default(), || false)
                .candidate;
            s.create_sketch_prism(
                "Extrude3",
                prism_def(3, sel3, DatumLength::Constant(1.0)),
                ids,
            )
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let scope3 = history.evaluation_scope();
    let mut k3 = PartKernelEvaluator::with_policy(&scope3, doc, policy());
    let eval3 = history.snapshot().evaluate_part_features(&mut k3).unwrap();
    assert_eq!(
        checkpoints
            .with_appended_state(eval3)
            .expect("append")
            .len(),
        4
    );
}
