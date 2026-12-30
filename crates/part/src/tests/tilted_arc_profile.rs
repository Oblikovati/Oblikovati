// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for issue #4212: two-arc, two-line closed profile on a tilted work plane
//! (Cut positive/negative, Join, New Solid) and contextual join-pair refusal diagnostics.
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
    certified_sketch_region_properties, certified_sketch_regions_with_policy,
    retain_certified_profile_prism,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus,
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismRecipe, SketchPrismSelection,
        },
        work_geometry::DatumLength,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
#[allow(unused_imports)]
use crate::tests::harness::{TestSnapshotExt as _, document_snapshot};
use martensite_tkbo::profile_extrusion::{
    DisplayTolerance, ProfileCurve, ProfileCurveId, ProfilePlane, ProfileVertex, ProfileVertexId,
    Resolution, SketchProfile, ToleranceCap,
};

const DOC: &str = "42124212-1111-2222-3333-444444444444";

fn prism_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-6,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn kernel_resolution() -> Resolution {
    Resolution::new(
        1e-6,
        1e-7,
        1e-9,
        DisplayTolerance {
            chordal: 1e-3,
            angular: 0.1,
        },
        ToleranceCap::Refuse(1e-4),
    )
}

fn issue_4212_plane() -> SketchPlane {
    let origin = [
        -5.6918949666668895e-18,
        -0.03947300232920622,
        -0.13205652381991434,
    ];
    let x_axis = [-1.0, -4.129655938309494e-17, 1.2343950435497456e-17];
    let y_axis = [
        -4.310195969135864e-17,
        0.9581132662832115,
        -0.2863895406122855,
    ];
    SketchPlane::new(origin, x_axis, y_axis, Default::default()).unwrap()
}

fn issue_4212_sketch() -> Sketch2D {
    let cm = |p: [f64; 2]| [p[0] / 10.0, p[1] / 10.0];
    let mut sketch = Sketch2D::default();
    let p_a1_c = SketchEntityId(1);
    let p_a1_s = SketchEntityId(2);
    let p_a1_e = SketchEntityId(3);
    sketch.add_point(p_a1_c, cm([18.5, -12.5])).unwrap();
    sketch.add_point(p_a1_s, cm([2.75, -22.205024])).unwrap();
    sketch.add_point(p_a1_e, cm([18.5, 6.0])).unwrap();
    sketch
        .add_arc(SketchEntityId(10), p_a1_c, [p_a1_s, p_a1_e], true)
        .unwrap();

    let p_a2_c = SketchEntityId(4);
    let p_a2_s = SketchEntityId(5);
    let p_a2_e = SketchEntityId(6);
    sketch.add_point(p_a2_c, cm([-18.5, -12.5])).unwrap();
    sketch.add_point(p_a2_s, cm([-2.75, -22.205024])).unwrap();
    sketch.add_point(p_a2_e, cm([-18.5, 6.0])).unwrap();
    sketch
        .add_arc(SketchEntityId(11), p_a2_c, [p_a2_s, p_a2_e], false)
        .unwrap();

    let p_l1_s = SketchEntityId(7);
    let p_l1_e = SketchEntityId(8);
    sketch.add_point(p_l1_s, cm([-2.75, -22.205024])).unwrap();
    sketch.add_point(p_l1_e, cm([2.75, -22.205024])).unwrap();
    sketch
        .add_line(SketchEntityId(12), [p_l1_s, p_l1_e])
        .unwrap();

    let p_l2_s = SketchEntityId(9);
    let p_l2_e = SketchEntityId(14);
    sketch.add_point(p_l2_s, cm([-18.5, 6.0])).unwrap();
    sketch.add_point(p_l2_e, cm([18.5, 6.0])).unwrap();
    sketch
        .add_line(SketchEntityId(13), [p_l2_s, p_l2_e])
        .unwrap();

    for (cid, pair) in [
        (20, [p_a1_s, p_l1_e]),
        (21, [p_a1_e, p_l2_e]),
        (22, [p_a2_s, p_l1_s]),
        (23, [p_a2_e, p_l2_s]),
    ] {
        sketch.add_coincident_points(cid, pair[0], pair[1]).unwrap();
    }
    sketch
}

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn build_part_with_cylinder(
    cylinder_radius_cm: f64,
    cylinder_height_cm: f64,
    cylinder_z_offset_cm: f64,
) -> (
    DocumentEditHistory,
    DocumentSketchId,
    SketchPrismSelection,
    f64,
    Vec<u8>,
) {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut cyl_sketch = Sketch2D::default();
    cyl_sketch
        .add_point(SketchEntityId(101), [0.0, 0.0])
        .unwrap();
    cyl_sketch
        .add_circle(SketchEntityId(102), SketchEntityId(101), cylinder_radius_cm)
        .unwrap();
    let cyl_plane = SketchPlane::new(
        [0.0, 0.0, cylinder_z_offset_cm],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", cyl_plane, cyl_sketch)
        .unwrap();
    snapshot
        .sketches
        .add(
            DocumentSketchId(2),
            "Sketch2",
            issue_4212_plane(),
            issue_4212_sketch(),
        )
        .unwrap();
    solve(&mut snapshot);

    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(50), &[1, 2]).unwrap(),
    )
    .unwrap();

    let cyl_selection = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(102),
            reversed: false,
        }],
        holes: vec![],
    };
    let cyl_def = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch: DocumentSketchId(1),
        selection: cyl_selection,
        additional_outputs: Vec::new(),
        displacement: [0.0, 0.0, cylinder_height_cm].map(DatumLength::Constant),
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
        join_target: None,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap();
    let tok = history.begin("Extrude1").unwrap();
    history
        .edit(&tok, |s, ids| {
            s.create_sketch_prism("Extrude1", cyl_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let boundaries = certified_sketch_regions_with_policy(
        history.snapshot(),
        DocumentSketchId(2),
        prism_policy(),
    )
    .unwrap();
    assert_eq!(boundaries.len(), 1, "expected 1 closed profile");
    let measures =
        certified_sketch_region_properties(history.snapshot(), DocumentSketchId(2), prism_policy())
            .unwrap();
    let area = measures[0].area;
    assert!(
        (area - 23.15).abs() < 0.05,
        "unexpected profile area outside 23.15 +/- 0.05"
    );

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(prism_policy()));
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let body_key = eval
        .ordered_bodies()
        .next()
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    (
        history,
        DocumentSketchId(2),
        boundaries[0].selection(),
        area,
        body_key,
    )
}

fn eval_total_volume_and_bodies(history: &DocumentEditHistory) -> (f64, usize) {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(history, doc, Some(prism_policy()));
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    for entry in eval.health() {
        assert_eq!(
            entry.status,
            FeatureEvaluationStatus::Healthy,
            "feature {:?} failed: {:?}",
            entry.feature,
            entry.status
        );
    }
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    let volume: f64 = bodies
        .iter()
        .map(|body| body.volume(history, doc).unwrap())
        .sum();
    (volume, bodies.len())
}

enum ExtrudeOp {
    Cut(Vec<u8>),
    Join(Vec<u8>),
    NewSolid,
}

fn add_extrude(
    history: &mut DocumentEditHistory,
    name: &str,
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    depth_cm: f64,
    reversed_normal: bool,
    op: ExtrudeOp,
) {
    let (cut_target, join_target) = match op {
        ExtrudeOp::Cut(key) => (Some(key), None),
        ExtrudeOp::Join(key) => (None, Some(key)),
        ExtrudeOp::NewSolid => (None, None),
    };
    let def = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch,
        selection,
        additional_outputs: Vec::new(),
        displacement: [0.0, 0.0, depth_cm].map(DatumLength::Constant),
        taper: None,
        second_taper: None,
        reversed_normal,
        centered_normal: false,
        flip_side_to_cut: false,
        surface: false,
        thin_feature: None,
        second_depth: None,
        extent: None,
        cut_target,
        join_target,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap();
    let tok = history.begin(name).unwrap();
    history
        .edit(&tok, |s, ids| s.create_sketch_prism(name, def.clone(), ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
}

#[test]
fn issue_4212_cut_positive_and_negative_on_cylinder_succeeds_with_exact_volume() {
    // Cylinder large enough (50 mm radius, 100 mm tall centered on Z) that the 18.8 mm
    // tilted cut is 100% interior in both directions, verifying exact volume within 0.01%.
    for (label, reversed) in [("positive", false), ("negative", true)] {
        let (mut history, sketch_id, selection, profile_area, body_key) =
            build_part_with_cylinder(5.0, 10.0, -5.0);
        let (base_volume, base_bodies) = eval_total_volume_and_bodies(&history);
        assert_eq!(base_bodies, 1);

        let expected_removed = profile_area * 1.88;
        add_extrude(
            &mut history,
            "Cut1",
            sketch_id,
            selection,
            1.88,
            reversed,
            ExtrudeOp::Cut(body_key),
        );
        let (cut_volume, body_count) = eval_total_volume_and_bodies(&history);
        assert_eq!(body_count, 1, "{label} cut should leave 1 body");
        let actual_removed = base_volume - cut_volume;
        let rel_error = ((actual_removed - expected_removed) / expected_removed).abs();
        assert!(
            rel_error < 1e-4,
            "{label} cut volume reduction outside 1e-4 relative tolerance"
        );
    }
}

#[test]
fn issue_4212_exact_repro_cylinder_accepts_cut_join_and_new_solid() {
    // Cut in both directions on the exact 43.1 mm x 55 mm cylinder from #4212.
    for (label, reversed) in [("positive", false), ("negative", true)] {
        let (mut history, sketch_id, selection, _, body_key) =
            build_part_with_cylinder(4.31, 5.5, 0.0);
        let (base_volume, _) = eval_total_volume_and_bodies(&history);
        add_extrude(
            &mut history,
            "Cut1",
            sketch_id,
            selection,
            1.88,
            reversed,
            ExtrudeOp::Cut(body_key),
        );
        let (cut_volume, bodies) = eval_total_volume_and_bodies(&history);
        assert_eq!(bodies, 1, "{label} cut should keep 1 body");
        assert!(
            cut_volume < base_volume,
            "{label} cut should reduce volume ({cut_volume} < {base_volume})"
        );
    }

    // Join on the exact cylinder.
    {
        let (mut history, sketch_id, selection, _, body_key) =
            build_part_with_cylinder(4.31, 5.5, 0.0);
        let (base_volume, _) = eval_total_volume_and_bodies(&history);
        add_extrude(
            &mut history,
            "Join1",
            sketch_id,
            selection,
            1.88,
            false,
            ExtrudeOp::Join(body_key),
        );
        let (join_volume, bodies) = eval_total_volume_and_bodies(&history);
        assert_eq!(bodies, 1, "join should keep 1 merged body");
        assert!(join_volume >= base_volume);
    }

    // New Solid on the exact cylinder.
    {
        let (mut history, sketch_id, selection, profile_area, _) =
            build_part_with_cylinder(4.31, 5.5, 0.0);
        let (base_volume, _) = eval_total_volume_and_bodies(&history);
        add_extrude(
            &mut history,
            "Solid1",
            sketch_id,
            selection,
            1.88,
            false,
            ExtrudeOp::NewSolid,
        );
        let (total_volume, bodies) = eval_total_volume_and_bodies(&history);
        assert_eq!(bodies, 2, "new solid should produce 2 bodies");
        let added = total_volume - base_volume;
        let expected = profile_area * 1.88;
        assert!(
            ((added - expected) / expected).abs() < 1e-4,
            "new solid volume outside 1e-4 relative tolerance"
        );
    }
}

#[test]
fn unavailable_join_gap_names_both_sketch_curves_and_position() {
    // Open loop with a 0.2 cm gap between curve 10 and curve 11 near (1.0, 0.0).
    let vertices = vec![
        ProfileVertex {
            id: ProfileVertexId(1),
            point: [0.0, 0.0],
        },
        ProfileVertex {
            id: ProfileVertexId(2),
            point: [1.0, 0.0],
        },
        ProfileVertex {
            id: ProfileVertexId(3),
            point: [1.2, 0.0],
        },
        ProfileVertex {
            id: ProfileVertexId(4),
            point: [0.0, 1.0],
        },
    ];
    let curves = vec![
        ProfileCurve::Line {
            id: ProfileCurveId(10),
            start: ProfileVertexId(1),
            end: ProfileVertexId(2),
        },
        ProfileCurve::Line {
            id: ProfileCurveId(11),
            start: ProfileVertexId(3),
            end: ProfileVertexId(4),
        },
        ProfileCurve::Line {
            id: ProfileCurveId(12),
            start: ProfileVertexId(4),
            end: ProfileVertexId(1),
        },
    ];
    let profile = SketchProfile {
        plane: ProfilePlane::world_xy(),
        vertices,
        curves,
    };
    let selection = SketchPrismSelection {
        outer: vec![
            SketchDirectedCurve {
                curve: SketchEntityId(10),
                reversed: false,
            },
            SketchDirectedCurve {
                curve: SketchEntityId(11),
                reversed: false,
            },
            SketchDirectedCurve {
                curve: SketchEntityId(12),
                reversed: false,
            },
        ],
        holes: vec![],
    };
    let err =
        retain_certified_profile_prism(&profile, &selection, [0.0, 0.0, 1.0], kernel_resolution())
            .err()
            .expect("gapped profile must be refused");
    let text = err.to_string();
    assert!(
        text.contains("SketchEntityId(10)") && text.contains("SketchEntityId(11)"),
        "expected both sketch entity IDs in error: {text}"
    );
    assert!(
        text.contains("1.000000, 0.000000") || text.contains("1.200000, 0.000000"),
        "expected gap position in error: {text}"
    );
}
