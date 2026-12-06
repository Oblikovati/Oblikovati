// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for Sketch2D solving, ParameterSheet linkage, Sketch3D, SketchPlane,
//! SketchSettingsService, SketchCodec `.opd` round-trip, and Martensite Shared Kernel geometry.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::InferenceOptionsView;
use oblikovati_command_core::FeatureSlice;
use oblikovati_foundation::{Dimension, FeatureId, Quantity, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{
    DocumentSketches, PlanarSplineDefinition, Sketch2D, Sketch3D, SketchCodec, SketchConstraint,
    SketchConstraintKind, SketchConstraintRecipe, SketchConstraintSlice, SketchEvalContext,
    SketchFrameAlignment, SketchFrameAxis, SketchId, SketchKernelService, SketchPlane,
    SketchPlaneOptions, SketchSettingsService,
};
use oblikovati_storage::RawDocumentPackage;
use std::f64::consts::FRAC_PI_2;

#[test]
fn sketch2d_solves_constraints_with_parameter_sheet_driving_dimensions() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet
        .insert_auto_model(100, "25 mm")
        .expect("add width parameter");
    let mut sketch = Sketch2D::new(SketchId(1), "Plate", SketchPlane::xy());
    let p0 = sketch.add_point([0.0, 0.0], false).unwrap();
    let p1 = sketch.add_point([4.0, 2.0], false).unwrap();
    let l0 = sketch.add_line(p0, p1, false).unwrap();
    let p2 = sketch.add_point([0.0, 5.0], false).unwrap();
    let p3 = sketch.add_point([3.0, 8.0], false).unwrap();
    let l1 = sketch.add_line(p2, p3, false).unwrap();
    sketch.add_constraint(SketchConstraint::Fix {
        id: 50,
        point: p0,
        position: [0.0, 0.0],
    });
    sketch.add_constraint(SketchConstraint::Horizontal {
        id: 51,
        first_point: p0,
        second_point: p1,
    });
    sketch.add_constraint(SketchConstraint::DistanceDimension {
        id: 52,
        first_point: p0,
        second_point: p1,
        value: 10.0,
        parameter_id: Some(100),
        driven: false,
    });
    sketch.add_constraint(SketchConstraint::Parallel {
        id: 53,
        first_line: l0,
        second_line: l1,
    });
    let report = sketch.solve(Some(&sheet)).expect("solve converges");
    assert!(report.converged);
    let solved = sketch.point_position(p1).unwrap();
    let expected = sheet.get(100).unwrap().current_value().unwrap().value;
    assert!((solved[0] - expected).abs() < 1e-6);
    assert!(solved[1].abs() < 1e-6);

    let fid = FeatureId::new(7).unwrap();
    for &kind in SketchConstraintKind::ALL {
        let slice = SketchConstraintSlice::new(kind);
        let recipe = SketchConstraintRecipe {
            kind,
            first_id: if matches!(
                kind,
                SketchConstraintKind::Parallel
                    | SketchConstraintKind::Perpendicular
                    | SketchConstraintKind::Collinear
            ) {
                l0
            } else {
                p0
            },
            second_id: if matches!(
                kind,
                SketchConstraintKind::Parallel
                    | SketchConstraintKind::Perpendicular
                    | SketchConstraintKind::Collinear
            ) {
                l1
            } else {
                p1
            },
            fix_position: Some([0.0, 0.0]),
            value: expected,
            parameter_id: None,
            driven: kind == SketchConstraintKind::GeneralDimension,
        };
        let mut ctx = SketchEvalContext {
            sketch: &mut sketch,
            parameters: Some(&sheet),
        };
        let out = slice
            .evaluate(fid, &recipe, &mut ctx)
            .into_option()
            .unwrap()
            .expect("constraint eval");
        assert_eq!(out.created_constraint_ids.len(), 1);
    }
}

#[test]
fn martensite_kernel_builds_curves_picks_profiles_splines_and_projections() {
    let mut sketch = Sketch2D::new(SketchId(2), "Profile", SketchPlane::xy());
    let rect = sketch
        .add_rectangle([0.0, 0.0], [10.0, 4.0], false)
        .unwrap();
    let center = sketch.add_point([20.0, 0.0], false).unwrap();
    let circle = sketch.add_circle(center, 2.0, false).unwrap();

    let curves = SketchKernelService::build_curves(&sketch).expect("curves");
    assert_eq!(curves.len(), 5);
    assert!((curves[0].length - 10.0).abs() < 1e-6);

    let hit = SketchKernelService::hit_test_pick(&sketch, [5.0, 0.2], 1.0)
        .expect("hit test")
        .expect("found bottom edge");
    assert_eq!(hit.entity_id, rect[0]);
    assert!((hit.distance - 0.2).abs() < 1e-6);

    let sep = SketchKernelService::curve_separation(&sketch, rect[1], circle).expect("separation");
    assert!((sep - 8.0).abs() < 1e-5);

    let profiles = SketchKernelService::extract_profiles(&sketch).expect("profiles");
    assert_eq!(profiles.len(), 2);
    let picked = SketchKernelService::pick_profile_at(&sketch, [5.0, 2.0])
        .expect("pick profile")
        .expect("rectangle region");
    assert!((picked.area - 40.0).abs() < 1e-4);
    assert!((picked.perimeter - 28.0).abs() < 1e-4);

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
fn plane_sketch3d_settings_and_opd_codec_roundtrip() {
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

    let mut s3d = Sketch3D::new(SketchId(9), "Path3D");
    s3d.add_point([0.0, 0.0, 0.0]).unwrap();
    s3d.add_line([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]).unwrap();
    s3d.add_spline(vec![[0.0, 0.0, 0.0], [0.0, 0.0, 5.0]], false)
        .unwrap();
    assert_eq!(s3d.entity_count(), 3);
    assert!((s3d.total_curve_length() - 10.0).abs() < 1e-9);

    let mut docs = DocumentSketches::default();
    let s2_id = docs.create_2d("Base", xy).unwrap();
    let s3_id = docs.create_3d("Guide").unwrap();
    docs.get_2d_mut(s2_id)
        .unwrap()
        .add_point([1.0, 2.0], false)
        .unwrap();
    docs.get_3d_mut(s3_id)
        .unwrap()
        .add_line([0.0, 0.0, 0.0], [0.0, 0.0, 2.0])
        .unwrap();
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
    docs.set_settings(Some(updated.clone()));

    let pkg = RawDocumentPackage::empty_container();
    let saved = SketchCodec::with_sketches(&pkg, &docs).expect("encode sketches");
    let restored = SketchCodec::restore_sketches(&saved).expect("restore sketches");
    assert_eq!(restored.sketches_2d().len(), 1);
    assert_eq!(restored.sketches_3d().len(), 1);
    assert_eq!(restored.explicit_settings(), Some(&updated));
    assert_eq!(Quantity::new(1.0, Dimension::Length).value, 1.0);
}
