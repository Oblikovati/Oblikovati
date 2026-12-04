// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Wave 1 surfacing remediation: CAR-01 (mirror surfacing), CAR-02 (chained trims
//! and in-place `bodyRefs` accumulation), and CAR-04 (plane trim keepInside/keepOutside).

use super::{
    ResolvedSurfacingFeature, SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingGeometryRef,
    SurfacingInputRefs, SurfacingOperation, resolve_surface_body_ref, resolve_surface_ref,
};
use crate::feature::{
    FeatureId,
    mirror::{
        MirrorDefinition, MirrorRecipe, ResolvedMirrorFeature, ResolvedMirrorFeatureKind,
    },
    non_parametric_base::BrepBodyModel,
    part::{PartBlendKind, PartFeatureEvaluator, PartFeatureFailure, unavailable_planar_face},
    sketch_prism::ResolvedSketchPrism,
};
use crate::history::{DocumentEditHistory, DocumentSnapshot};
use crate::identity::RecipeIdAllocator;
use crate::parameter::ParameterCollection;
use crate::sketch::SketchPlane;
use crate::surfacing::{
    NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    symmetry::{SymmetryPlane, mirror_brep_body_across_plane},
    trim_extend::TrimKeepRegion,
};
use crate::units::UnitsOfMeasure;

struct CarW1Backend;

impl PartFeatureEvaluator for CarW1Backend {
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

    fn evaluate_mirror_feature(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: ResolvedMirrorFeature<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        match input.target {
            ResolvedMirrorFeatureKind::Surfacing { .. } => {
                let sym = SymmetryPlane::new(input.plane.origin, input.plane.normal)
                    .map_err(PartFeatureFailure::Kernel)?;
                let mirrored = mirror_brep_body_across_plane(&body.1, &sym)
                    .map_err(PartFeatureFailure::Kernel)?;
                Ok((feature, mirrored))
            }
            other => Err(PartFeatureFailure::Unsupported(format!(
                "unexpected mirror target {other:?}"
            ))),
        }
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

fn commit_surfacing(
    history: &mut DocumentEditHistory,
    name: &str,
    def: SurfacingFeatureDefinition,
) -> FeatureId {
    let tok = history.begin(&format!("Create {name}")).unwrap();
    let id = history
        .edit(&tok, |snap, ids| snap.create_surfacing_feature(name, def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    id
}

fn body_ref(name: &str) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs: Vec::new(),
        body_refs: vec![SurfacingGeometryRef::SurfaceBody {
            feature: name.to_string(),
            face_index: 0,
        }],
        face_refs: Vec::new(),
    }
}

fn skinned_surface_op() -> SurfacingOperation {
    let c0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let c1 = NurbsCurve3D::from_cvs(
        2,
        vec![[0.0, 5.0, 0.0], [5.0, 5.0, 1.5], [10.0, 5.0, 0.0]],
        None,
    )
    .unwrap();
    let c2 = NurbsCurve3D::line([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]);
    SurfacingOperation::Skin {
        sections: vec![c0, c1, c2],
        options: None,
    }
}

fn outer_loop_3d_bounds(body: &BrepBodyModel) -> ([f64; 3], [f64; 3]) {
    let face = &body.faces[0];
    let bs = face.surface.bspline.as_ref().expect("bspline");
    let patch = NurbsSurfacePatch::from_bspline_surface_model(bs).expect("patch");
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for u in &face.loops[0].uses {
        let p0 = &u.pcurve.as_ref().expect("pcurve").poles[0];
        let pt = patch.eval(p0.x, p0.y);
        for k in 0..3 {
            min[k] = min[k].min(pt[k]);
            max[k] = max[k].max(pt[k]);
        }
    }
    (min, max)
}

#[test]
fn car01_mirror_surfacing_feature_preserves_original_and_mirrors_geometry() {
    let mut history = empty_history();
    let skin_id = commit_surfacing(
        &mut history,
        "Skin1",
        SurfacingFeatureDefinition::new(skinned_surface_op()).unwrap(),
    );
    let (base_patch, _) = resolve_surface_body_ref(
        history.snapshot(),
        &SurfacingGeometryRef::SurfaceBody {
            feature: "Skin1".into(),
            face_index: 0,
        },
    )
    .unwrap();
    let trim_id = commit_surfacing(
        &mut history,
        "Trim1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: base_patch,
                base_body: None,
                tool: SurfaceTrimTool::Plane {
                    origin: [6.0, 0.0, 0.0],
                    normal: [1.0, 0.0, 0.0],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            body_ref("Skin1"),
        )
        .unwrap(),
    );

    // Mirror across YZ plane (x = 0, normal = [1, 0, 0])
    let mirror_def =
        MirrorDefinition::new(MirrorRecipe::v1_features(vec![trim_id], [0.0; 3], [1.0, 0.0, 0.0]))
            .unwrap();
    let tok = history.begin("Mirror Trim1").unwrap();
    let mirror_id = history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features("Mirror1", mirror_def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut backend = CarW1Backend;
    let eval = history.snapshot().evaluate_part_features(&mut backend).unwrap();
    assert_eq!(
        eval.ordered_bodies().count(),
        2,
        "mirroring a surfacing feature must preserve original and add mirrored body"
    );
    let orig = eval.body(trim_id).expect("original trimmed body");
    let mirrored = eval.body(mirror_id).expect("mirrored surface body");
    assert_eq!(orig.0, trim_id);
    assert_eq!(mirrored.0, mirror_id);

    let (orig_min, orig_max) = outer_loop_3d_bounds(&orig.1);
    let (mir_min, mir_max) = outer_loop_3d_bounds(&mirrored.1);
    assert!(orig_min[0] >= -1e-4 && orig_max[0] <= 6.0 + 1e-4);
    assert!(
        mir_min[0] >= -6.0 - 1e-4 && mir_max[0] <= 1e-4,
        "mirrored body X bounds should be [-6, 0], got [{}, {}]",
        mir_min[0],
        mir_max[0]
    );
    let _ = skin_id;
}

#[test]
fn car02_chained_plane_and_hole_trims_accumulate_via_body_refs() {
    let mut history = empty_history();
    commit_surfacing(
        &mut history,
        "Skin1",
        SurfacingFeatureDefinition::new(skinned_surface_op()).unwrap(),
    );
    let skin_patch = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::SurfaceBody {
            feature: "Skin1".into(),
            face_index: 0,
        },
    )
    .unwrap();

    // Trim 1: keep x <= 6.0
    commit_surfacing(
        &mut history,
        "Trim1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: skin_patch,
                base_body: None,
                tool: SurfaceTrimTool::Plane {
                    origin: [6.0, 0.0, 0.0],
                    normal: [1.0, 0.0, 0.0],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            body_ref("Skin1"),
        )
        .unwrap(),
    );

    // Trim 2: reference Trim1 via bodyRefs and keep y <= 5.0
    let (trim1_patch, trim1_body) = resolve_surface_body_ref(
        history.snapshot(),
        &SurfacingGeometryRef::SurfaceBody {
            feature: "Trim1".into(),
            face_index: 0,
        },
    )
    .unwrap();
    assert!(trim1_body.is_some(), "Trim1 must expose its trimmed BrepBodyModel");
    let trim2_id = commit_surfacing(
        &mut history,
        "Trim2",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: trim1_patch,
                base_body: trim1_body.map(Box::new),
                tool: SurfaceTrimTool::Plane {
                    origin: [0.0, 5.0, 0.0],
                    normal: [0.0, 1.0, 0.0],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            body_ref("Trim1"),
        )
        .unwrap(),
    );

    // Also verify resolving the original feature name ("Skin1") follows the in-place chain to Trim2!
    let (_, latest_body) = resolve_surface_body_ref(
        history.snapshot(),
        &SurfacingGeometryRef::SurfaceBody {
            feature: "Skin1".into(),
            face_index: 0,
        },
    )
    .unwrap();
    let latest_body = latest_body.expect("latest body via Skin1 ref must be trimmed");
    let (min_b, max_b) = outer_loop_3d_bounds(&latest_body);
    assert!(
        min_b[0] >= -1e-3 && max_b[0] <= 6.0 + 1e-2,
        "first cut x <= 6 must remain present, got x in [{}, {}]",
        min_b[0],
        max_b[0]
    );
    assert!(
        min_b[1] >= -1e-3 && max_b[1] <= 5.0 + 1e-2,
        "second cut y <= 5 must be applied, got y in [{}, {}]",
        min_b[1],
        max_b[1]
    );

    // Trim 3: punch a UV hole strictly inside the remaining [0, 0.6] x [0, 0.5] domain
    let (trim2_patch, trim2_body) = resolve_surface_body_ref(
        history.snapshot(),
        &SurfacingGeometryRef::SurfaceBody {
            feature: "Trim2".into(),
            face_index: 0,
        },
    )
    .unwrap();
    let trim3_id = commit_surfacing(
        &mut history,
        "Trim3",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: trim2_patch,
                base_body: trim2_body.map(Box::new),
                tool: SurfaceTrimTool::UvLoop {
                    uv_loop: vec![[0.1, 0.1], [0.4, 0.1], [0.4, 0.35], [0.1, 0.35]],
                },
                keep: TrimKeepRegion::KeepOutside,
            },
            body_ref("Trim2"),
        )
        .unwrap(),
    );

    let mut backend = CarW1Backend;
    let eval = history.snapshot().evaluate_part_features(&mut backend).unwrap();
    assert_eq!(eval.ordered_bodies().count(), 1);
    let final_body = &eval.body(trim3_id).expect("Trim3 live body").1;
    assert_eq!(
        final_body.faces[0].loops.len(),
        2,
        "Trim3 must preserve the clipped outer boundary AND add the inner hole loop"
    );
    let (fmin, fmax) = outer_loop_3d_bounds(final_body);
    assert!(fmax[0] <= 6.0 + 1e-2 && fmax[1] <= 5.0 + 1e-2);
    let _ = (trim2_id, fmin);
}

#[test]
fn car02_chained_trim_without_inline_base_body_resolves_during_replay() {
    let mut history = empty_history();
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap();
    commit_surfacing(
        &mut history,
        "Plane1",
        SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
            origin: [0.0; 3],
            u_axis: [1.0, 0.0, 0.0],
            v_axis: [0.0, 1.0, 0.0],
            width: 10.0,
            height: 10.0,
            degree: None,
            spans: None,
        })
        .unwrap(),
    );
    commit_surfacing(
        &mut history,
        "Trim1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: plane.clone(),
                base_body: None,
                tool: SurfaceTrimTool::Plane {
                    origin: [5.0, 0.0, 0.0],
                    normal: [1.0, 0.0, 0.0],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            body_ref("Plane1"),
        )
        .unwrap(),
    );
    // Construct Trim2 with base_body: None, relying on PartFeatureEvaluation replay resolution
    let trim2_id = commit_surfacing(
        &mut history,
        "Trim2",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::TrimSurface {
                base_surface: plane,
                base_body: None,
                tool: SurfaceTrimTool::Plane {
                    origin: [0.0, 4.0, 0.0],
                    normal: [0.0, 1.0, 0.0],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            body_ref("Trim1"),
        )
        .unwrap(),
    );

    let mut backend = CarW1Backend;
    let eval = history.snapshot().evaluate_part_features(&mut backend).unwrap();
    let (_, body) = eval.body(trim2_id).expect("Trim2 body");
    let (min_b, max_b) = outer_loop_3d_bounds(body);
    assert!((max_b[0] - 5.0).abs() < 1e-2, "expected x_max ~ 5, got {}", max_b[0]);
    assert!((max_b[1] - 4.0).abs() < 1e-2, "expected y_max ~ 4, got {}", max_b[1]);
    assert!(min_b[0].abs() < 1e-2 && min_b[1].abs() < 1e-2);
}
