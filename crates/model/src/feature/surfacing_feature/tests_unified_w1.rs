// SPDX-License-Identifier: GPL-2.0-only
//! Wave 1 unit tests for universal ID-backed refs, analytic-to-NURBS promotion,
//! `reads()` + parameter expressions, rename resilience, and `CvSculpt`
//! (#4248, #4249, #4251, #4252, #4253, #4261).

use super::{
    ResolvedSurfacingFeature, SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingGeometryRef,
    SurfacingInputRefs, SurfacingOperation, resolve_curve_ref, resolve_surface_ref,
};
use crate::document_sketch::DocumentSketchId;
use crate::feature::{
    FeatureId, FeatureReadKey,
    non_parametric_base::BrepBodyModel,
    part::{PartBlendKind, PartFeatureEvaluator, PartFeatureFailure, unavailable_planar_face},
    sketch_prism::{
        ResolvedSketchPrism, SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection,
    },
    work_geometry::DatumLength,
};
use crate::history::{DocumentEditHistory, DocumentSnapshot, HistoryError};
use crate::identity::RecipeIdAllocator;
use crate::parameter::ParameterCollection;
use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane};
use crate::spatial_sketch::{SpatialSketch, SpatialSketchLine, SpatialSketchPoint};
use crate::surfacing::{
    ContinuityOrder, NurbsCurve3D,
    fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
    symmetry::SurfaceBoundaryEdge,
    trim_extend::{ExtendMode, TrimKeepRegion},
};
use crate::units::UnitsOfMeasure;

pub(super) struct UnifiedW1Backend;

impl PartFeatureEvaluator for UnifiedW1Backend {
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
        feature: FeatureId,
        _input: ResolvedSketchPrism,
    ) -> Result<Self::Body, Self::Failure> {
        Ok((feature, BrepBodyModel::default()))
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

pub(super) fn empty_history() -> DocumentEditHistory {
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

fn make_fillet_spec(
    surface_a: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    surface_b: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    radius: f64,
) -> SurfaceFilletSpec {
    let mut spec = SurfaceFilletSpec {
        surface_a,
        surface_b,
        mode: SurfaceFilletMode::Circular,
        radius,
        radius_law: None,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        trim_type: FilletTrimType::None,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 9,
    };
    spec.resolve_normal_orientation(None, None).unwrap();
    spec
}

pub(super) fn add_line_sketch(
    history: &mut DocumentEditHistory,
    name: &str,
    plane: SketchPlane,
    p0: [f64; 2],
    p1: [f64; 2],
) -> (DocumentSketchId, SketchEntityId) {
    let tok = history.begin(&format!("Add {name}")).unwrap();
    let res = history
        .edit(&tok, |snap, ids| {
            let sid = ids.allocate_sketch()?;
            let a = ids.allocate_sketch_entity()?;
            let b = ids.allocate_sketch_entity()?;
            let l = ids.allocate_sketch_entity()?;
            let mut geom = Sketch2D::default();
            geom.add_point(a, p0).unwrap();
            geom.add_point(b, p1).unwrap();
            geom.add_line(l, [a, b]).unwrap();
            snap.sketches.add(sid, name, plane, geom).unwrap();
            Ok::<_, HistoryError>((sid, l))
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    res
}

pub(super) fn commit_surfacing(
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

#[test]
fn w1_analytic_extrude_face_and_skin_nurbs_interoperate_and_spatial_sketch_resolves() {
    let mut history = empty_history();
    let (sk_id, line_id) = add_line_sketch(
        &mut history,
        "ExtrudeSk",
        SketchPlane::xy(),
        [0.0, 0.0],
        [10.0, 0.0],
    );
    let prism_def = SketchPrismDefinition::new(
        sk_id,
        SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: line_id,
                reversed: false,
            }],
            holes: Vec::new(),
        },
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(6.0),
        ],
    )
    .unwrap();
    let tok = history.begin("Add Extrude1").unwrap();
    let extrude_id = history
        .edit(&tok, |snap, ids| {
            snap.create_sketch_prism("Extrude1", prism_def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    commit_surfacing(
        &mut history,
        "Skin1",
        SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
            sections: vec![
                NurbsCurve3D::line([0.0, 0.0, 6.0], [10.0, 0.0, 6.0]),
                NurbsCurve3D::line([0.0, 8.0, 6.0], [10.0, 8.0, 6.0]),
            ],
            options: None,
        })
        .unwrap(),
    );

    let extrude_patch = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("Extrude1", 0),
    )
    .expect("Extrude1 face[0] must promote to NURBS");
    let skin_patch = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("Skin1", 0),
    )
    .unwrap();
    let p_mid = extrude_patch.eval(0.5, 0.5);
    assert!((p_mid[0] - 5.0).abs() < 1e-6 && (p_mid[2] - 3.0).abs() < 1e-6);

    let fspec = make_fillet_spec(extrude_patch.clone(), skin_patch.clone(), 1.0);
    let fillet_id = commit_surfacing(
        &mut history,
        "Fillet1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::SurfaceFillet {
                spec: Box::new(fspec),
            },
            SurfacingInputRefs {
                body_refs: vec![
                    SurfacingGeometryRef::surface_body("Extrude1", 0),
                    SurfacingGeometryRef::surface_body("Skin1", 0),
                ],
                ..Default::default()
            },
        )
        .unwrap(),
    );
    assert!(
        history
            .snapshot()
            .work_geometry
            .get(fillet_id)
            .unwrap()
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(extrude_id))
    );

    assert!(
        SurfacingFeatureDefinition::new(SurfacingOperation::AlignSurface {
            master_surface: extrude_patch.clone(),
            master_edge: SurfaceBoundaryEdge::VMax,
            slave_surface: skin_patch,
            slave_edge: SurfaceBoundaryEdge::VMin,
            continuity: ContinuityOrder::G1Tangent,
            gap: None,
            options: None,
        })
        .is_ok()
    );
    assert!(
        SurfacingFeatureDefinition::new(SurfacingOperation::ExtendSurface {
            base_surface: extrude_patch.clone(),
            edge: SurfaceBoundaryEdge::UMax,
            distance: Some(2.0),
            percent: None,
            mode: ExtendMode::Linear,
            merge: false,
        })
        .is_ok()
    );
    assert!(
        SurfacingFeatureDefinition::new(SurfacingOperation::TrimSurface {
            base_surface: extrude_patch,
            base_body: None,
            tool: SurfaceTrimTool::Plane {
                origin: [5.0, 0.0, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            keep: TrimKeepRegion::KeepInside,
        })
        .is_ok()
    );

    let tok = history.begin("Add 3D Sketch").unwrap();
    history
        .edit(&tok, |snap, ids| {
            let sid = ids.allocate_sketch()?;
            let p0 = ids.allocate_sketch_entity()?;
            let p1 = ids.allocate_sketch_entity()?;
            let l0 = ids.allocate_sketch_entity()?;
            let sp = SpatialSketch::new(
                sid,
                Some("3D Rail".into()),
                vec![
                    SpatialSketchPoint {
                        id: p0,
                        position: [0.0, 0.0, 1.0],
                    },
                    SpatialSketchPoint {
                        id: p1,
                        position: [5.0, 2.0, 4.0],
                    },
                ],
                vec![SpatialSketchLine {
                    id: l0,
                    endpoints: [p0, p1],
                    construction: false,
                }],
            )
            .unwrap();
            snap.sketches.add_spatial(sp).unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let curve_3d = resolve_curve_ref(
        history.snapshot(),
        &SurfacingGeometryRef::sketch_curve("3D Rail", Some(0)),
    )
    .expect("3D SpatialSketch curve must resolve");
    assert_eq!(curve_3d.eval(0.0), [0.0, 0.0, 1.0]);
    assert_eq!(curve_3d.eval(1.0), [5.0, 2.0, 4.0]);
}

#[test]
fn w1_rename_sketch_and_skin_preserves_downstream_trim_and_fillet_recompute() {
    let mut history = empty_history();
    let (sk1_id, _) = add_line_sketch(
        &mut history,
        "Sketch1",
        SketchPlane::xy(),
        [0.0, 0.0],
        [10.0, 0.0],
    );
    add_line_sketch(
        &mut history,
        "Sketch2",
        SketchPlane::xy(),
        [0.0, 6.0],
        [10.0, 6.0],
    );

    let c0 = resolve_curve_ref(
        history.snapshot(),
        &SurfacingGeometryRef::sketch_curve("Sketch1", Some(0)),
    )
    .unwrap();
    let c1 = resolve_curve_ref(
        history.snapshot(),
        &SurfacingGeometryRef::sketch_curve("Sketch2", Some(0)),
    )
    .unwrap();
    let skin_id = commit_surfacing(
        &mut history,
        "Skin1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::Skin {
                sections: vec![c0, c1],
                options: None,
            },
            SurfacingInputRefs {
                sketch_curve_refs: vec![
                    SurfacingGeometryRef::sketch_curve("Sketch1", Some(0)),
                    SurfacingGeometryRef::sketch_curve("Sketch2", Some(0)),
                ],
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let wall_id = commit_surfacing(
        &mut history,
        "Wall1",
        SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
            sections: vec![
                NurbsCurve3D::line([0.0, 6.0, 0.0], [10.0, 6.0, 0.0]),
                NurbsCurve3D::line([0.0, 6.0, 5.0], [10.0, 6.0, 5.0]),
            ],
            options: None,
        })
        .unwrap(),
    );
    let skin_p = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("Skin1", 0),
    )
    .unwrap();
    let wall_p = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("Wall1", 0),
    )
    .unwrap();
    let trim_id = commit_surfacing(
        &mut history,
        "Trim1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: skin_p.clone(),
                base_body: None,
                tool: SurfaceTrimTool::Plane {
                    origin: [7.0, 0.0, 0.0],
                    normal: [1.0, 0.0, 0.0],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            SurfacingInputRefs {
                body_refs: vec![SurfacingGeometryRef::surface_body("Skin1", 0)],
                ..Default::default()
            },
        )
        .unwrap(),
    );
    let fspec = make_fillet_spec(skin_p, wall_p, 0.75);
    let fillet_id = commit_surfacing(
        &mut history,
        "Fillet1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::SurfaceFillet {
                spec: Box::new(fspec),
            },
            SurfacingInputRefs {
                body_refs: vec![
                    SurfacingGeometryRef::surface_body("Skin1", 0),
                    SurfacingGeometryRef::surface_body("Wall1", 0),
                ],
                ..Default::default()
            },
        )
        .unwrap(),
    );

    let tok = history.begin("Rename Sketch1 and Skin1").unwrap();
    history
        .edit(&tok, |snap, _| {
            snap.sketches.rename(sk1_id, "NoseProfile").unwrap();
            snap.work_geometry.rename(skin_id, "HoodOuter").unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut backend = UnifiedW1Backend;
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert!(eval.body(trim_id).is_some(), "Trim1 must survive renames");
    assert!(
        eval.body(fillet_id).is_some(),
        "Fillet1 must survive renames"
    );
    assert!(
        eval.body(skin_id).is_none(),
        "Trim1 supersedes HoodOuter in-place"
    );
    assert!(eval.body(wall_id).is_some());
}
