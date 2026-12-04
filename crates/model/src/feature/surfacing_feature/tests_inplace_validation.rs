// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for in-place surfacing body replacement (with Undo restoration) and
//! strict invalid-value rejection (#4250, #4253, #4254, #4258, #4259, #4261).

use super::{
    ResolvedSurfacingFeature, SurfacingCurveKind, SurfacingDeformKind, SurfacingFeatureDefinition,
    SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
};
use crate::feature::{
    FeatureId,
    non_parametric_base::BrepBodyModel,
    part::{PartBlendKind, PartFeatureEvaluator, PartFeatureFailure, unavailable_planar_face},
    sketch_prism::ResolvedSketchPrism,
};
use crate::history::{DocumentEditHistory, DocumentSnapshot};
use crate::identity::RecipeIdAllocator;
use crate::parameter::ParameterCollection;
use crate::sketch::SketchPlane;
use crate::surfacing::{
    ContinuityOrder, NurbsCurve3D,
    align_rebuild::{fair_curve, rebuild_curve},
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    symmetry::SurfaceBoundaryEdge,
    trim_extend::ExtendMode,
};
use crate::units::UnitsOfMeasure;

struct SurfacingTestBackend;

impl PartFeatureEvaluator for SurfacingTestBackend {
    type Body = (FeatureId, BrepBodyModel);
    type Failure = String;

    fn resolve_planar_face(&self, _body: &Self::Body, key: &[u8]) -> Result<SketchPlane, String> {
        Err(unavailable_planar_face(key))
    }

    fn evaluate_blend(
        &mut self,
        kind: PartBlendKind,
        _feature: FeatureId,
        _body: &Self::Body,
        _edges: &[Vec<u8>],
        _distance: f64,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(kind.unsupported())
    }

    fn verify_body_reference(&self, _body: &Self::Body, key: &[u8]) -> Result<(), String> {
        Err(format!("unused test ref {key:?}"))
    }

    fn evaluate_prism(
        &mut self,
        _feature: FeatureId,
        _input: ResolvedSketchPrism,
    ) -> Result<Self::Body, Self::Failure> {
        Err("prism unused".into())
    }

    fn evaluate_surfacing_feature(
        &mut self,
        feature: FeatureId,
        input: ResolvedSurfacingFeature,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        let body = input
            .operation
            .build_body_model()
            .map_err(PartFeatureFailure::Kernel)?;
        Ok((feature, body))
    }
}

fn empty_history() -> DocumentEditHistory {
    let snap = DocumentSnapshot {
        work_geometry: Default::default(),
        sketches: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
        assets: Default::default(),
        model_states: None,
        ipart_factory: None,
        assembly: None,
        drawing: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        sketch_settings: None,
        parameters: ParameterCollection::new(UnitsOfMeasure::default()),
        properties: Default::default(),
    };
    DocumentEditHistory::new(snap, RecipeIdAllocator::default()).unwrap()
}

fn commit_feature(
    history: &mut DocumentEditHistory,
    name: &str,
    def: SurfacingFeatureDefinition,
) -> FeatureId {
    let tok = history.begin(&format!("Create {name}")).unwrap();
    let id = history
        .edit(&tok, |snap, ids| {
            snap.create_surfacing_feature(name, def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    id
}

fn surface_ref(name: &str) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs: Vec::new(),
        body_refs: vec![SurfacingGeometryRef::SurfaceBody {
            feature: name.to_string(),
            face_index: 0,
        }],
        face_refs: Vec::new(),
    }
}

fn base_plane() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap()
}

fn sample_curve() -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [2.0, -1.0, 0.0],
            [3.0, 0.5, 0.0],
            [4.0, 0.0, 0.0],
        ],
        None,
    )
    .unwrap()
}

fn plane_def() -> SurfacingFeatureDefinition {
    SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
        origin: [0.0; 3],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width: 4.0,
        height: 4.0,
        degree: Some(3),
        spans: Some(1),
    })
    .unwrap()
}

fn assert_in_place_and_undo(
    initial_name: &str,
    initial_def: SurfacingFeatureDefinition,
    edit_name: &str,
    edit_def: SurfacingFeatureDefinition,
) {
    let mut history = empty_history();
    let mut backend = SurfacingTestBackend;

    let f1 = commit_feature(&mut history, initial_name, initial_def);
    let eval1 = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert_eq!(history.snapshot().work_geometry.features().len(), 1);
    assert_eq!(eval1.ordered_bodies().count(), 1);
    let body_before = eval1.body(f1).unwrap().1.clone();

    let f2 = commit_feature(&mut history, edit_name, edit_def);
    let eval2 = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert_eq!(
        history.snapshot().work_geometry.features().len(),
        2,
        "{edit_name}: feature history must increment from 1 to 2"
    );
    assert_eq!(
        eval2.ordered_bodies().count(),
        1,
        "{edit_name}: in-place edit must keep body count at 1"
    );
    assert!(
        eval2.body(f1).is_none(),
        "{edit_name}: original body slot must be replaced"
    );
    assert_eq!(
        eval2.body_from_source(f1).unwrap().0,
        f2,
        "{edit_name}: lineage from original producer must resolve to edited feature"
    );

    // Undo must cleanly restore the original unedited body.
    let _ = history.undo().unwrap();
    let eval_undo = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert_eq!(history.snapshot().work_geometry.features().len(), 1);
    assert_eq!(eval_undo.ordered_bodies().count(), 1);
    assert_eq!(eval_undo.body(f1).unwrap().1, body_before);
}

#[test]
fn in_place_reverse_curve_replaces_curve_body_and_undo_restores() {
    let curve = sample_curve();
    let create = SurfacingFeatureDefinition::new(SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve: curve.clone(),
    })
    .unwrap();
    let reversed = crate::surfacing::curve_tools::reverse_curve(&curve);
    let edit = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::ReverseCurve,
            curve: reversed,
        },
        surface_ref("CvCurve1"),
    )
    .unwrap();
    assert_in_place_and_undo("CvCurve1", create, "ReverseCurve1", edit);
}

#[test]
fn in_place_bend_rebuild_and_extend_replace_surface_body_and_undo_restores() {
    let bend = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::DeformSurface {
            kind: SurfacingDeformKind::Bend,
            base_surface: base_plane(),
            magnitude: 25.0,
            axis: 0,
            range_min: 0.0,
            range_max: 1.0,
            lattice_counts: None,
        },
        surface_ref("SurfacePrimitive1"),
    )
    .unwrap();
    assert_in_place_and_undo("SurfacePrimitive1", plane_def(), "BendDeform1", bend);

    let rebuild = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::RebuildSurface {
            base_surface: base_plane(),
            u_degree: 3,
            v_degree: 3,
            u_spans: 4,
            v_spans: 4,
            non_rational: false,
            max_deviation: None,
        },
        surface_ref("SurfacePrimitive1"),
    )
    .unwrap();
    assert_in_place_and_undo("SurfacePrimitive1", plane_def(), "RebuildSurface1", rebuild);

    let extend = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::ExtendSurface {
            base_surface: base_plane(),
            edge: SurfaceBoundaryEdge::UMax,
            distance: Some(2.0),
            percent: None,
            mode: ExtendMode::Linear,
            merge: false,
        },
        surface_ref("SurfacePrimitive1"),
    )
    .unwrap();
    assert_in_place_and_undo("SurfacePrimitive1", plane_def(), "ExtendSurface1", extend);
}

#[test]
fn creation_operations_still_add_new_body_and_align_replaces_slave_only() {
    let mut history = empty_history();
    let mut backend = SurfacingTestBackend;

    let f1 = commit_feature(&mut history, "MasterPlane", plane_def());
    let f2 = commit_feature(&mut history, "SlavePlane", plane_def());
    let eval_two = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert_eq!(eval_two.ordered_bodies().count(), 2);

    let align_refs = SurfacingInputRefs {
        sketch_curve_refs: Vec::new(),
        body_refs: vec![
            SurfacingGeometryRef::SurfaceBody {
                feature: "MasterPlane".into(),
                face_index: 0,
            },
            SurfacingGeometryRef::SurfaceBody {
                feature: "SlavePlane".into(),
                face_index: 0,
            },
        ],
        face_refs: Vec::new(),
    };
    let align_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::AlignSurface {
            master_surface: primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0)
                .unwrap(),
            master_edge: SurfaceBoundaryEdge::UMax,
            slave_surface: primitive_plane(
                [4.2, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                4.0,
                4.0,
            )
            .unwrap(),
            slave_edge: SurfaceBoundaryEdge::UMin,
            continuity: ContinuityOrder::G0Position,
            gap: Some(0.2),
            options: None,
        },
        align_refs,
    )
    .unwrap();
    let f3 = commit_feature(&mut history, "AlignSurface1", align_def);
    let eval_aligned = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert_eq!(history.snapshot().work_geometry.features().len(), 3);
    assert_eq!(
        eval_aligned.ordered_bodies().count(),
        2,
        "AlignSurface must replace slave body in place while keeping master body"
    );
    assert!(eval_aligned.body(f1).is_some(), "master body must stay intact");
    assert!(eval_aligned.body(f2).is_none(), "slave body must be replaced");
    assert_eq!(eval_aligned.body_from_source(f2).unwrap().0, f3);
}

#[test]
fn strict_validation_rejects_invalid_rebuild_fair_align_and_extend_values() {
    let patch = base_plane();
    let curve = sample_curve();

    // RebuildSurface / RebuildCurve: spans must be 1..=64 (reject 0 and 200).
    let err_200 = SurfacingFeatureDefinition::new(SurfacingOperation::RebuildSurface {
        base_surface: patch.clone(),
        u_degree: 3,
        v_degree: 3,
        u_spans: 200,
        v_spans: 2,
        non_rational: false,
        max_deviation: None,
    })
    .expect_err("200 spans must be rejected");
    assert!(err_200.contains("span count"), "unexpected err: {err_200}");

    assert!(
        SurfacingFeatureDefinition::new(SurfacingOperation::RebuildSurface {
            base_surface: patch.clone(),
            u_degree: 3,
            v_degree: 3,
            u_spans: 0,
            v_spans: 2,
            non_rational: false,
            max_deviation: None,
        })
        .is_err()
    );
    assert!(rebuild_curve(&curve, 3, 200).is_err());
    assert!(rebuild_curve(&curve, 3, 0).is_err());

    // FairSurface / FairCurve: iterations 1..=100, smoothing_factor in (0.0, 1.0].
    for (smoothing, iters, label) in [
        (0.5, 0, "iterations=0"),
        (0.5, 101, "iterations=101"),
        (0.0, 5, "smoothing=0.0"),
        (1.5, 5, "smoothing=1.5"),
        (f64::NAN, 5, "smoothing=NaN"),
    ] {
        let res = SurfacingFeatureDefinition::new(SurfacingOperation::FairSurface {
            base_surface: patch.clone(),
            smoothing_factor: smoothing,
            iterations: iters,
            lock_boundary: true,
            smooth_u: true,
            smooth_v: true,
            edge_influence: 1.0,
        });
        assert!(res.is_err(), "FairSurface must reject {label}");
        assert!(
            fair_curve(&curve, smoothing, iters).is_err(),
            "fair_curve must reject {label}"
        );
    }

    // AlignSurface: gap must be finite and in [0.0, 100.0].
    for (bad_gap, label) in [
        (-1.0, "negative gap"),
        (1e6, "huge gap 1e6"),
        (f64::NAN, "NaN gap"),
        (f64::INFINITY, "Inf gap"),
    ] {
        let res = SurfacingFeatureDefinition::new(SurfacingOperation::AlignSurface {
            master_surface: patch.clone(),
            master_edge: SurfaceBoundaryEdge::UMax,
            slave_surface: patch.clone(),
            slave_edge: SurfaceBoundaryEdge::UMin,
            continuity: ContinuityOrder::G0Position,
            gap: Some(bad_gap),
            options: None,
        });
        assert!(res.is_err(), "AlignSurface must reject {label}");
    }

    // ExtendSurface: distance must be finite, > 0, and <= 10_000.0.
    for (bad_dist, label) in [
        (0.0, "zero distance"),
        (-2.0, "negative distance"),
        (1e6, "absurd distance 1e6"),
        (f64::NAN, "NaN distance"),
    ] {
        let res = SurfacingFeatureDefinition::new(SurfacingOperation::ExtendSurface {
            base_surface: patch.clone(),
            edge: SurfaceBoundaryEdge::UMax,
            distance: Some(bad_dist),
            percent: None,
            mode: ExtendMode::Linear,
            merge: false,
        });
        assert!(res.is_err(), "ExtendSurface must reject {label}");
    }
}
