// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for `features.edit` preservation of `SquareBoundaryOptions` and multi-edge
//! `boundaryPatch` `Square` crown editing (#4251).

use super::edits::{
    boundary_patch_edit, boundary_patch_scalars, fill_edit, rebuild_surfacing_with_mesh_options,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, MeshFeatureOptions, SquareBoundaryConstraint, SquareBoundaryOptions,
            SurfacingEvalOptions, SurfacingFeatureDefinition, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D, keypoint_circle, primary_surfaces::primitive_plane,
        symmetry::SurfaceBoundaryEdge,
    },
};
use oblikovati_api::wire::{EditFeatureArgs, ScalarEdit};
use oblikovati_foundation::DocumentId;

fn empty_doc(name: &str) -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(1).expect("doc id"), name),
        PartEvaluationService::new(),
    )
}

fn scalar_edit_args(raw: &str) -> EditFeatureArgs {
    EditFeatureArgs {
        id: 1,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: raw.into(),
        }]),
        ..EditFeatureArgs::default()
    }
}

fn constrained_boundary_options() -> SquareBoundaryOptions {
    let left = primitive_plane([-6.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0)
        .expect("left wing");
    let rail = NurbsCurve3D::from_cvs(
        3,
        vec![
            [3.0, 0.0, 0.0],
            [3.0, 2.0, 1.5],
            [3.0, 4.0, 1.5],
            [3.0, 6.0, 0.0],
        ],
        None,
    )
    .expect("guide rail");
    SquareBoundaryOptions {
        constraints: vec![SquareBoundaryConstraint {
            slave_edge: SurfaceBoundaryEdge::UMin,
            master_surface: left,
            master_edge: SurfaceBoundaryEdge::UMax,
            continuity: ContinuityOrder::G1Tangent,
            tangent_scale: 1.0,
            param_range: None,
            master_ref: None,
        }],
        guide_rails: vec![rail],
        guide_rail_refs: Vec::new(),
    }
}

fn constrained_square_def(crown: f64) -> (PartFeatureDefinition, SquareBoundaryOptions) {
    let opts = constrained_boundary_options();
    let op = SurfacingOperation::Square {
        c0: NurbsCurve3D::line([0.0, 0.0, 0.0], [6.0, 0.0, 0.0]),
        c1: NurbsCurve3D::line([0.0, 6.0, 0.0], [6.0, 6.0, 0.0]),
        d0: NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 6.0, 0.0]),
        d1: NurbsCurve3D::line([6.0, 0.0, 0.0], [6.0, 6.0, 0.0]),
        crown,
        boundary_continuity: Some(ContinuityOrder::G1Tangent),
    };
    let eval_opts = SurfacingEvalOptions {
        mesh_options: None,
        boundary_options: Some(opts.clone()),
    };
    let def = SurfacingFeatureDefinition::new_with_eval_options(
        op,
        SurfacingInputRefs::default(),
        eval_opts,
    )
    .expect("valid constrained square feature");
    (PartFeatureDefinition::Surfacing(Box::new(def)), opts)
}

fn assert_square_crown_and_boundary(
    def: &PartFeatureDefinition,
    expected_crown: f64,
    expected_opts: &SquareBoundaryOptions,
) {
    let PartFeatureDefinition::Surfacing(s) = def else {
        panic!("expected Surfacing definition");
    };
    let SurfacingOperation::Square { crown, .. } = s.operation() else {
        panic!("expected Square operation");
    };
    assert!(
        (*crown - expected_crown).abs() < 1e-12,
        "crown={crown}, expected {expected_crown}"
    );
    assert_eq!(s.boundary_options(), Some(expected_opts));
}

#[test]
fn fill_edit_updates_crown_and_preserves_boundary_options() {
    let (current, opts) = constrained_square_def(0.25);
    let (mut doc, mut eval) = empty_doc("fill-edit");
    let updated =
        fill_edit(&mut doc, &mut eval, &current, &scalar_edit_args("1.25")).expect("fill edit");
    assert_square_crown_and_boundary(&updated, 1.25, &opts);
}

#[test]
fn boundary_patch_square_scalars_and_edit_preserve_boundary_options() {
    let (current, opts) = constrained_square_def(0.75);
    let (mut doc, mut eval) = empty_doc("bp-square");
    let scalars = boundary_patch_scalars(&current, doc.parameters());
    assert_eq!(scalars.len(), 1);
    assert_eq!(
        (scalars[0].label.as_str(), scalars[0].unit.as_str()),
        ("Crown", "cm")
    );
    assert!((scalars[0].value - 0.75).abs() < 1e-12);
    for (raw, expected) in [("-0.5", -0.5), ("0.0", 0.0), ("1.5", 1.5)] {
        let updated = boundary_patch_edit(&mut doc, &mut eval, &current, &scalar_edit_args(raw))
            .expect("boundaryPatch square crown edit");
        assert_square_crown_and_boundary(&updated, expected, &opts);
    }
}

fn planar_circle_def(planarity_tol: f64) -> PartFeatureDefinition {
    let boundary = keypoint_circle([0.0; 3], [0.0, 0.0, 1.0], 2.0).expect("circle");
    let op = SurfacingOperation::SetPlanar {
        boundary,
        planarity_tol,
    };
    PartFeatureDefinition::Surfacing(Box::new(
        SurfacingFeatureDefinition::new(op).expect("set planar"),
    ))
}

#[test]
fn boundary_patch_set_planar_updates_tolerance_and_declines_non_positive() {
    let current = planar_circle_def(0.01);
    let (mut doc, mut eval) = empty_doc("bp-planar");
    let scalars = boundary_patch_scalars(&current, doc.parameters());
    assert_eq!(
        (scalars[0].label.as_str(), scalars[0].unit.as_str()),
        ("Tolerance", "cm")
    );
    assert!((scalars[0].value - 0.01).abs() < 1e-12);
    let updated = boundary_patch_edit(&mut doc, &mut eval, &current, &scalar_edit_args("0.05"))
        .expect("positive tolerance edit");
    let PartFeatureDefinition::Surfacing(s) = updated else {
        panic!("expected Surfacing");
    };
    let SurfacingOperation::SetPlanar { planarity_tol, .. } = s.operation() else {
        panic!("expected SetPlanar");
    };
    assert!((*planarity_tol - 0.05).abs() < 1e-12);
    assert!(boundary_patch_edit(&mut doc, &mut eval, &current, &scalar_edit_args("0.0")).is_err());
    assert!(
        boundary_patch_edit(&mut doc, &mut eval, &current, &scalar_edit_args("-0.01")).is_err()
    );
}

#[test]
fn rebuild_surfacing_with_mesh_options_preserves_boundary_and_curve_recipe() {
    let (PartFeatureDefinition::Surfacing(base), opts) = constrained_square_def(0.4) else {
        panic!("expected Surfacing");
    };
    let recipe = CurveEditRecipe::Rebuild {
        degree: 3,
        spans: 4,
    };
    let base = base.with_curve_edit_recipe(recipe.clone());
    let mesh_opts = Some(MeshFeatureOptions {
        solid: true,
        target_spans: None,
    });
    let rebuilt = rebuild_surfacing_with_mesh_options(
        &base,
        base.operation().clone(),
        mesh_opts,
        "test.rebuild",
    )
    .expect("rebuild");
    let PartFeatureDefinition::Surfacing(after) = rebuilt else {
        panic!("expected Surfacing");
    };
    assert_eq!(after.mesh_options(), mesh_opts);
    assert_eq!(after.boundary_options(), Some(&opts));
    assert_eq!(after.curve_edit_recipe(), Some(&recipe));
}
