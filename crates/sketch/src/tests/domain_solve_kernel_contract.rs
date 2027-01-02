// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for the real production Sketch2D solver, ParameterSheet linkage,
//! Sketch3D (SpatialSketch), SketchPlane, SketchSettingsService, real `.opd` `model.planarSketches`
//! SketchCodec round-trip, and Martensite Shared Kernel geometry.

use crate::kernel::PlanarSplineDefinition;
use crate::settings::SketchSettingsService;
use crate::tests::legacy::document_sketch::DocumentSketchId;
use crate::tests::legacy::sketch::{
    DistanceMeasure, LineRelation, PlanarConstraint, SketchConstraintId, SketchEntityId,
    SketchFrameAlignment, SketchFrameAxis, SketchSpline2D, SketchSplineKind,
};
use crate::tests::legacy::slices::{SketchConstraintRecipe, SketchEvalContext};
use crate::tests::legacy::spatial_sketch::{SpatialSketchLine, SpatialSketchPoint};
use crate::{
    DocumentSketches, Sketch2D, Sketch3D, SketchCodec, SketchConstraintKind, SketchConstraintSlice,
    SketchKernelService, SketchPlane, SketchPlaneOptions,
};
use oblikovati_api::wire::InferenceOptionsView;
use oblikovati_command_core::FeatureSlice;
use oblikovati_foundation::{Dimension, FeatureId, Quantity, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use oblikovati_storage::RawDocumentPackage;
use std::f64::consts::FRAC_PI_2;

fn add_line(sketch: &mut Sketch2D, p0: u64, a: [f64; 2], p1: u64, b: [f64; 2], lid: u64) {
    sketch.add_point(SketchEntityId(p0), a).unwrap();
    sketch.add_point(SketchEntityId(p1), b).unwrap();
    sketch
        .add_line(
            SketchEntityId(lid),
            [SketchEntityId(p0), SketchEntityId(p1)],
        )
        .unwrap();
}

#[test]
fn real_sketch2d_solves_constraints_with_parameter_sheet_driving_dimensions() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet
        .insert_auto_model(100, "25 mm")
        .expect("add width parameter");
    let expected = sheet.get(100).unwrap().current_value().unwrap().value;

    let mut sketch = Sketch2D::default();
    add_line(&mut sketch, 1, [0.0, 0.0], 2, [4.0, 2.0], 10);
    add_line(&mut sketch, 3, [0.0, 5.0], 4, [3.0, 8.0], 11);

    sketch
        .add_constraint(
            SketchConstraintId(50),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0.0, 0.0],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(51),
            PlanarConstraint::LineHorizontal {
                line: SketchEntityId(10),
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(52),
            PlanarConstraint::Distance {
                points: [SketchEntityId(1), SketchEntityId(2)],
                measure: DistanceMeasure::Aligned,
                parameter: 100,
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(53),
            PlanarConstraint::Lines {
                lines: [SketchEntityId(10), SketchEntityId(11)],
                relation: LineRelation::Parallel,
            },
        )
        .unwrap();

    let outcome = sketch
        .solve(&sheet, SolveOptions::default(), &|| false)
        .expect("real solver runs");
    assert_eq!(outcome.numerical().termination, SolveTermination::Converged);
    let solved = outcome.into_candidate();
    let p1_pos = solved.point(SketchEntityId(2)).unwrap().position;
    assert!((p1_pos[0] - expected).abs() < 1e-5);
    assert!(p1_pos[1].abs() < 1e-5);
}

#[test]
fn all_13_constraint_slices_apply_real_planar_constraints() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet.insert_auto_model(200, "15 mm").unwrap();
    let fid = FeatureId::new(7).unwrap();

    let cases: Vec<(SketchConstraintKind, Sketch2D, SketchConstraintRecipe)> =
        SketchConstraintKind::ALL
            .iter()
            .map(|&kind| {
                let mut sk = Sketch2D::default();
                add_line(&mut sk, 1, [0.0, 0.0], 2, [10.0, 0.0], 10);
                add_line(&mut sk, 3, [0.0, 5.0], 4, [10.0, 6.0], 11);
                add_line(&mut sk, 5, [5.0, -2.0], 6, [5.0, 8.0], 12);
                sk.add_point(SketchEntityId(20), [0.0, 0.0]).unwrap();
                sk.add_circle(SketchEntityId(21), SketchEntityId(20), 4.0)
                    .unwrap();
                sk.add_point(SketchEntityId(22), [0.5, 0.5]).unwrap();
                sk.add_circle(SketchEntityId(23), SketchEntityId(22), 6.0)
                    .unwrap();
                sk.add_point(SketchEntityId(30), [10.0, 0.0]).unwrap();
                sk.add_point(SketchEntityId(31), [15.0, 2.0]).unwrap();
                sk.add_point(SketchEntityId(32), [20.0, 0.0]).unwrap();
                sk.add_spline(
                    SketchSpline2D::new(
                        SketchEntityId(33),
                        vec![SketchEntityId(2), SketchEntityId(31), SketchEntityId(32)],
                        false,
                        SketchSplineKind::Control,
                    )
                    .unwrap(),
                )
                .unwrap();

                let recipe = match kind {
                    SketchConstraintKind::Coincident => SketchConstraintRecipe {
                        kind,
                        first_id: 2,
                        second_id: 30,
                        third_id: None,
                        fix_position: None,
                        parameter_id: None,
                    },
                    SketchConstraintKind::Collinear
                    | SketchConstraintKind::Parallel
                    | SketchConstraintKind::Perpendicular
                    | SketchConstraintKind::Equal => SketchConstraintRecipe {
                        kind,
                        first_id: 10,
                        second_id: 11,
                        third_id: None,
                        fix_position: None,
                        parameter_id: None,
                    },
                    SketchConstraintKind::Concentric => SketchConstraintRecipe {
                        kind,
                        first_id: 21,
                        second_id: 23,
                        third_id: None,
                        fix_position: None,
                        parameter_id: None,
                    },
                    SketchConstraintKind::Fix => SketchConstraintRecipe {
                        kind,
                        first_id: 1,
                        second_id: 1,
                        third_id: None,
                        fix_position: Some([0.0, 0.0]),
                        parameter_id: None,
                    },
                    SketchConstraintKind::Horizontal | SketchConstraintKind::Vertical => {
                        SketchConstraintRecipe {
                            kind,
                            first_id: 10,
                            second_id: 10,
                            third_id: None,
                            fix_position: None,
                            parameter_id: None,
                        }
                    }
                    SketchConstraintKind::Tangent => SketchConstraintRecipe {
                        kind,
                        first_id: 10,
                        second_id: 21,
                        third_id: None,
                        fix_position: None,
                        parameter_id: None,
                    },
                    SketchConstraintKind::Symmetric => SketchConstraintRecipe {
                        kind,
                        first_id: 1,
                        second_id: 2,
                        third_id: Some(12),
                        fix_position: None,
                        parameter_id: None,
                    },
                    SketchConstraintKind::Smooth => SketchConstraintRecipe {
                        kind,
                        first_id: 10,
                        second_id: 33,
                        third_id: Some(2),
                        fix_position: None,
                        parameter_id: None,
                    },
                    SketchConstraintKind::GeneralDimension => SketchConstraintRecipe {
                        kind,
                        first_id: 1,
                        second_id: 2,
                        third_id: None,
                        fix_position: None,
                        parameter_id: Some(200),
                    },
                };
                (kind, sk, recipe)
            })
            .collect();

    for (kind, mut sk, recipe) in cases {
        let slice = SketchConstraintSlice::new(kind);
        let mut ctx = SketchEvalContext {
            sketch: &mut sk,
            parameters: &sheet,
            ids: &mut Default::default(),
            inference: None,
            fillet_anchor: None,
        };
        let out = slice
            .evaluate(fid, &recipe, &mut ctx)
            .into_option()
            .unwrap()
            .unwrap_or_else(|e| panic!("constraint {kind:?} failed: {e}"));
        assert_eq!(out.created_constraint_ids.len(), 1);
        assert_eq!(sk.constraints().len(), 1);
    }
}

#[test]
fn martensite_kernel_measures_curves_picks_regions_splines_and_projections() {
    let mut sketch = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let p2 = SketchEntityId(3);
    let p3 = SketchEntityId(4);
    sketch.add_point(p0, [0.0, 0.0]).unwrap();
    sketch.add_point(p1, [10.0, 0.0]).unwrap();
    sketch.add_point(p2, [10.0, 4.0]).unwrap();
    sketch.add_point(p3, [0.0, 4.0]).unwrap();
    let e0 = SketchEntityId(10);
    sketch.add_line(e0, [p0, p1]).unwrap();
    sketch.add_line(SketchEntityId(11), [p1, p2]).unwrap();
    sketch.add_line(SketchEntityId(12), [p2, p3]).unwrap();
    sketch.add_line(SketchEntityId(13), [p3, p0]).unwrap();

    let curve = SketchKernelService::measure_curve(&sketch, e0).expect("measure curve");
    assert!((curve.length - 10.0).abs() < 1e-6);

    let hit = SketchKernelService::pick_entity(&sketch, e0, [5.0, 0.2]).expect("hit test");
    assert_eq!(hit.entity, e0);
    assert!((hit.distance - 0.2).abs() < 1e-6);

    let picked = SketchKernelService::pick_profile_at(&sketch, [5.0, 2.0], 0.1)
        .expect("pick profile")
        .expect("rectangle region");
    assert!((picked.measure.area - 40.0).abs() < 1e-4);
    assert!((picked.measure.perimeter - 28.0).abs() < 1e-4);

    let ray = SketchKernelService::project_ray_to_plane(
        SketchPlane::xy(),
        [3.0, 4.0, 15.0],
        [0.0, 0.0, -1.0],
        SketchKernelService::MIN_PROJECTION_COSINE,
    )
    .expect("ray projection")
    .expect("hit plane");
    assert!((ray[0] - 3.0).abs() < 1e-9 && (ray[1] - 4.0).abs() < 1e-9);

    let spline = PlanarSplineDefinition {
        poles: vec![[0.0, 0.0], [5.0, 0.0], [10.0, 0.0]],
        weights: None,
        knots: vec![0.0, 1.0],
        multiplicities: vec![3, 3],
        degree: 2,
        periodic: false,
    };
    let sample = SketchKernelService::evaluate_planar_spline(&spline, 0.5, 2.0).expect("spline");
    assert!((sample.position[0] - 5.0).abs() < 1e-6);
    assert!((sample.position[1] - 2.0).abs() < 1e-6);
}

#[test]
fn plane_sketch3d_settings_and_real_opd_planar_sketches_roundtrip() {
    let xy = SketchPlane::xy();
    let xz = SketchPlane::xz();
    let yz = SketchPlane::yz();
    assert!(xy.same_recipe(SketchPlane::xy()));
    assert!(!xy.same_recipe(xz));
    assert!(yz.flipped_normal().unwrap().normal()[0] < 0.0);
    let angled = xy
        .at_angle_about_axis([0.0; 3], [1.0, 0.0, 0.0], FRAC_PI_2)
        .unwrap();
    let model_pt = angled.to_model([2.0, 3.0]).unwrap();
    let back = angled.to_sketch(model_pt).unwrap();
    assert!((back[0] - 2.0).abs() < 1e-9 && (back[1] - 3.0).abs() < 1e-9);
    let reframed = xy
        .with_frame_edit(
            Some([1.0, 2.0, 0.0]),
            Some(SketchFrameAlignment {
                direction: [0.0, 1.0, 0.0],
                axis: SketchFrameAxis::X,
                reverse: false,
            }),
        )
        .unwrap();
    assert_eq!(reframed.recipe().origin, [1.0, 2.0, 0.0]);
    assert!(
        SketchPlane::through_points(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            SketchPlaneOptions::default()
        )
        .is_ok()
    );
    assert!(
        SketchPlane::through_line_and_point(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            SketchPlaneOptions::default()
        )
        .is_ok()
    );
    assert!(
        SketchPlane::from_axis_directions(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            SketchPlaneOptions::default()
        )
        .is_ok()
    );

    // Real 3D SpatialSketch + real DocumentSketches + real `.opd` schema-3 `model.planarSketches`.
    let p0 = SketchEntityId(10);
    let p1 = SketchEntityId(11);
    let s3d = Sketch3D::new(
        DocumentSketchId(2),
        Some("Path3D".into()),
        vec![
            SpatialSketchPoint {
                id: p0,
                position: [0.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: p1,
                position: [3.0, 4.0, 0.0],
            },
        ],
        vec![SpatialSketchLine {
            id: SketchEntityId(12),
            endpoints: [p0, p1],
            construction: false,
        }],
    )
    .unwrap();
    assert_eq!(s3d.lines().len(), 1);

    let mut docs = DocumentSketches::default();
    let mut g2d = Sketch2D::default();
    g2d.add_point(SketchEntityId(1), [1.0, 2.0]).unwrap();
    docs.add(DocumentSketchId(1), "Base", xy, g2d).unwrap();

    let base_settings = SketchSettingsService::default_settings();
    let updated = SketchSettingsService::with_inference_options(
        &base_settings,
        &InferenceOptionsView {
            infer_enabled: false,
            constrain_enabled: true,
            priority: "parallelPerpendicular".into(),
        },
    )
    .unwrap();
    assert_eq!(
        SketchSettingsService::inference_options_view(&updated).priority,
        "parallelPerpendicular"
    );
    assert!(
        SketchSettingsService::with_inference_options(
            &base_settings,
            &InferenceOptionsView {
                infer_enabled: true,
                constrain_enabled: true,
                priority: "invalid".into(),
            }
        )
        .is_err()
    );

    let pkg = RawDocumentPackage::empty_container();
    let saved = SketchCodec::with_sketches(&pkg, &docs, 1, 1).expect("encode planarSketches");
    let saved = SketchCodec::with_sketch_settings(&saved, Some(&updated)).expect("encode settings");
    // Must use real `model.planarSketches` and NEVER invent `"oblikovatiSketches"`.
    assert!(saved.root().get("oblikovatiSketches").is_none());
    assert!(
        saved
            .root()
            .get("model")
            .and_then(|m| m.get("planarSketches"))
            .is_some()
    );
    let restored = SketchCodec::restore_sketches(&saved).expect("restore planarSketches");
    assert_eq!(restored.sketches.sketches().len(), 1);
    assert_eq!(
        SketchCodec::restore_sketch_settings(&saved).unwrap(),
        Some(updated)
    );
    assert_eq!(Quantity::new(1.0, Dimension::Length).value, 1.0);
}
