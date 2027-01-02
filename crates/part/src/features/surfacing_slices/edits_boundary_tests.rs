// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for `features.edit` preservation of `SquareBoundaryOptions` and multi-edge
//! `boundaryPatch` `Square` crown editing (#4251).

use super::edits::{
    boundary_patch_edit, boundary_patch_scalars, fill_edit, rebuild_surfacing_with_mesh_options,
};
use super::edits_ext::{curve_edit, curve_scalars};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, MeshFeatureOptions, SquareBoundaryConstraint, SquareBoundaryOptions,
            SurfacingEvalOptions, SurfacingFeatureDefinition, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
    features::wire_surfacing_curves::{wire_add_cv_curve, wire_add_edit_point_curve},
    kernel::body_queries::hex_key,
    surfacing::{
        ContinuityOrder, NurbsCurve3D, keypoint_curves::keypoint_circle,
        primary_surfaces::primitive_plane, symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};
use oblikovati_api::wire::{EditFeatureArgs, ScalarEdit};
use oblikovati_foundation::DocumentId;
use serde_json::json;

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
            master_param_range: None,
            master_ref: None,
        }],
        guide_rails: vec![rail],
        guide_rail_refs: Vec::new(),
        side_curve_refs: Vec::new(),
        edge_orders: Vec::new(),
        require_planar: false,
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
        fill: Default::default(),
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
        more_loops: Vec::new(),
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

fn add_parent_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let payload = json!({ "degree": 3, "points": pts });
    let (name, def) = wire_add_cv_curve(doc, eval, &payload).expect("parent cvCurve");
    let fid = doc.append_feature(&name, def).expect("append parent");
    let evaluated = eval.evaluate(doc).expect("eval parent");
    let (_, solid) = evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)
        .expect("parent slot");
    let key = hex_key(
        solid
            .body_reference_key(evaluated.scope(), evaluated.document_guid())
            .expect("body key"),
    );
    (fid, key)
}

fn resolve_curve_op(doc: &PartDocument, fid: FeatureId) -> NurbsCurve3D {
    let PartFeatureDefinition::Surfacing(s) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected Surfacing");
    };
    let SurfacingOperation::Curve3D { curve, .. } = s
        .resolve_with_snapshot(&doc.to_eval_snapshot(), Some(fid))
        .expect("resolve curve")
    else {
        panic!("expected Curve3D");
    };
    curve
}

#[test]
fn snapped_cv_curve_edit_persists_across_recompute_and_keeps_parent_snap_associative() {
    let (mut doc, mut eval) = empty_doc("snapped-cv-edit");
    let (parent_id, parent_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[0., 0., 0.], [1., 0., 0.], [2., 0., 0.], [3., 0., 0.]],
    );
    let child_payload = json!({
        "degree": 3,
        "points": [[3., 0., 0.], [4., 0., 0.5], [5., 0., 1.0], [6., 0., 0.]],
        "startSnap": { "target": { "referenceKey": parent_key }, "at": "end", "continuity": "g1" }
    });
    let (cname, cdef) = wire_add_cv_curve(&mut doc, &mut eval, &child_payload).expect("snapped cv");
    let child_id = doc.append_feature(&cname, cdef).expect("append child");

    let current = doc.features().get(child_id).unwrap().definition().clone();
    let mut req = scalar_edit_args("4.25");
    req.id = child_id.0;
    let edited = curve_edit(&mut doc, &mut eval, &current, &req).expect("curve_edit");
    assert!((curve_scalars(&edited, doc.parameters())[0].value - 4.25).abs() < 1e-12);
    doc.replace_feature(child_id, edited)
        .expect("replace child");

    // Recompute immediately preserves the edited interior CV Z = 4.25.
    let after_edit = resolve_curve_op(&doc, child_id);
    assert!((after_edit.control_points[2][2] - 4.25).abs() < 1e-9);
    assert!(vec3::dist(after_edit.eval(0.0), [3.0, 0.0, 0.0]) < 1e-6);

    // Move parent endpoint Z from 0.0 to 2.0 and recompute: snap follows parent while edit stays!
    let moved_payload = json!({
        "degree": 3,
        "points": [[0., 0., 2.], [1., 0., 2.], [2., 0., 2.], [3., 0., 2.]]
    });
    let (_, moved_def) = wire_add_cv_curve(&mut doc, &mut eval, &moved_payload).expect("moved");
    doc.replace_feature(parent_id, moved_def)
        .expect("replace parent");

    let after_parent_move = resolve_curve_op(&doc, child_id);
    assert!(vec3::dist(after_parent_move.eval(0.0), [3.0, 0.0, 2.0]) < 1e-6);
    assert!(
        (after_parent_move.control_points[2][2] - 4.25).abs() < 1e-9,
        "edited interior CV Z must survive parent recompute: {:?}",
        after_parent_move.control_points
    );
}

#[test]
fn snapped_edit_point_curve_edit_persists_across_recompute_and_keeps_snap() {
    let (mut doc, mut eval) = empty_doc("snapped-ep-edit");
    let (parent_id, parent_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[0., 0., 0.], [1., 0., 0.], [2., 0., 0.], [3., 0., 0.]],
    );
    let ep_payload = json!({
        "degree": 3,
        "points": [[3., 0., 0.], [4.5, 0., 0.5], [6., 0., 0.]],
        "startSnap": { "target": { "referenceKey": parent_key }, "at": "end", "continuity": "g1" }
    });
    let (ename, edef) =
        wire_add_edit_point_curve(&mut doc, &mut eval, &ep_payload).expect("snapped ep");
    let child_id = doc.append_feature(&ename, edef).expect("append ep");

    let current = doc.features().get(child_id).unwrap().definition().clone();
    let mut req = scalar_edit_args("3.5");
    req.id = child_id.0;
    let edited = curve_edit(&mut doc, &mut eval, &current, &req).expect("ep curve_edit");
    doc.replace_feature(child_id, edited).expect("replace ep");

    // Recompute passes through the edited edit point Z = 3.5.
    let c1 = resolve_curve_op(&doc, child_id);
    let max_z1 = (0..=40)
        .map(|i| c1.eval(i as f64 / 40.0)[2])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        max_z1 >= 3.4,
        "edited edit point must lift curve: max_z={max_z1}"
    );

    // Move parent endpoint Y from 0.0 to 1.5: start snap follows while Z edit survives.
    let moved_payload = json!({
        "degree": 3,
        "points": [[0., 1.5, 0.], [1., 1.5, 0.], [2., 1.5, 0.], [3., 1.5, 0.]]
    });
    let (_, moved_def) = wire_add_cv_curve(&mut doc, &mut eval, &moved_payload).expect("moved");
    doc.replace_feature(parent_id, moved_def)
        .expect("replace parent");

    let c2 = resolve_curve_op(&doc, child_id);
    assert!(vec3::dist(c2.eval(0.0), [3.0, 1.5, 0.0]) < 1e-6);
    let max_z2 = (0..=40)
        .map(|i| c2.eval(i as f64 / 40.0)[2])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        max_z2 >= 3.4,
        "edited edit point lost after parent move: max_z={max_z2}"
    );
}

#[test]
fn snapped_cv_curve_edit_propagates_broken_parent_snapshot_error() {
    let (mut doc, mut eval) = empty_doc("snapped-broken-parent");
    let (_, parent_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[0., 0., 0.], [1., 0., 0.], [2., 0., 0.], [3., 0., 0.]],
    );
    let child_payload = json!({
        "degree": 3,
        "points": [[3., 0., 0.], [4., 0., 0.5], [5., 0., 1.0], [6., 0., 0.]],
        "startSnap": { "target": { "referenceKey": parent_key }, "at": "end", "continuity": "g1" }
    });
    let (cname, cdef) = wire_add_cv_curve(&mut doc, &mut eval, &child_payload).expect("snapped cv");
    let child_id = doc.append_feature(&cname, cdef).expect("append child");
    let current = doc.features().get(child_id).unwrap().definition().clone();

    // Editing against a document missing the snapped parent must return Err, not swallow it.
    let (mut empty, mut empty_eval) = empty_doc("missing-parent");
    let mut req = scalar_edit_args("2.5");
    req.id = child_id.0;
    assert!(
        curve_edit(&mut empty, &mut empty_eval, &current, &req).is_err(),
        "curve.edit must propagate resolve_with_snapshot failure"
    );
}

#[test]
fn snapped_cv_curve_edit_declines_when_snaps_lock_all_interior_cvs() {
    let (mut doc, mut eval) = empty_doc("snapped-fully-locked");
    let (_, start_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[0., 0., 0.], [1., 0., 0.], [2., 0., 0.], [3., 0., 0.]],
    );
    let (_, end_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[6., 0., 0.], [7., 0., 0.], [8., 0., 0.], [9., 0., 0.]],
    );
    let locked_payload = json!({
        "degree": 3,
        "points": [[3., 0., 0.], [4., 0., 0.5], [5., 0., 0.5], [6., 0., 0.]],
        "startSnap": { "target": { "referenceKey": start_key }, "at": "end", "continuity": "g1" },
        "endSnap": { "target": { "referenceKey": end_key }, "at": "start", "continuity": "g1" }
    });
    let (cname, cdef) =
        wire_add_cv_curve(&mut doc, &mut eval, &locked_payload).expect("dual-snapped cv");
    let child_id = doc
        .append_feature(&cname, cdef)
        .expect("append locked child");
    let current = doc.features().get(child_id).unwrap().definition().clone();

    let mut req = scalar_edit_args("2.0");
    req.id = child_id.0;
    let err = curve_edit(&mut doc, &mut eval, &current, &req)
        .expect_err("all 4 CVs locked by start+end G1 snaps must decline edit");
    assert!(
        err.to_string().contains("unlocked interior CV"),
        "unexpected error message: {err}"
    );
}

#[test]
fn snapped_two_point_edit_point_curve_handles_start_end_and_dual_snaps() {
    let (mut doc, mut eval) = empty_doc("snapped-ep-2pt");
    let (_, start_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[0., 0., 0.], [1., 0., 0.], [2., 0., 0.], [3., 0., 0.]],
    );
    let (_, end_key) = add_parent_curve(
        &mut doc,
        &mut eval,
        vec![[6., 0., 0.], [7., 0., 0.], [8., 0., 0.], [9., 0., 0.]],
    );

    // 1. end_snap only -> index 1 is locked, so edit must modify unlocked index 0.
    let end_only = json!({
        "degree": 2,
        "points": [[3., 0., 0.], [6., 0., 0.]],
        "endSnap": { "target": { "referenceKey": end_key }, "at": "start", "continuity": "g1" }
    });
    let (n1, d1) = wire_add_edit_point_curve(&mut doc, &mut eval, &end_only).expect("end-snap ep");
    let id1 = doc.append_feature(&n1, d1).expect("append end-snap ep");
    let cur1 = doc.features().get(id1).unwrap().definition().clone();
    let mut req1 = scalar_edit_args("2.5");
    req1.id = id1.0;
    let ed1 = curve_edit(&mut doc, &mut eval, &cur1, &req1).expect("edit end-snapped 2pt ep");
    assert!((curve_scalars(&ed1, doc.parameters())[0].value - 2.5).abs() < 1e-12);
    doc.replace_feature(id1, ed1).expect("replace end-snap ep");
    let c1 = resolve_curve_op(&doc, id1);
    assert!(
        (c1.eval(0.0)[2] - 2.5).abs() < 1e-6,
        "start={:?}",
        c1.eval(0.0)
    );
    assert!(vec3::dist(c1.eval(1.0), [6., 0., 0.]) < 1e-6);

    // 2. start_snap only -> index 0 is locked, so edit must modify unlocked index 1.
    let start_only = json!({
        "degree": 2,
        "points": [[3., 0., 0.], [6., 0., 0.]],
        "startSnap": { "target": { "referenceKey": start_key }, "at": "end", "continuity": "g1" }
    });
    let (n2, d2) =
        wire_add_edit_point_curve(&mut doc, &mut eval, &start_only).expect("start-snap ep");
    let id2 = doc.append_feature(&n2, d2).expect("append start-snap ep");
    let cur2 = doc.features().get(id2).unwrap().definition().clone();
    let mut req2 = scalar_edit_args("2.5");
    req2.id = id2.0;
    let ed2 = curve_edit(&mut doc, &mut eval, &cur2, &req2).expect("edit start-snapped 2pt ep");
    doc.replace_feature(id2, ed2)
        .expect("replace start-snap ep");
    let c2 = resolve_curve_op(&doc, id2);
    assert!(vec3::dist(c2.eval(0.0), [3., 0., 0.]) < 1e-6);
    assert!(
        (c2.eval(1.0)[2] - 2.5).abs() < 1e-6,
        "end={:?}",
        c2.eval(1.0)
    );

    // 3. both start_snap and end_snap -> no unlocked edit point, must return explicit Err.
    let both = json!({
        "degree": 3,
        "points": [[3., 0., 0.], [6., 0., 0.]],
        "startSnap": { "target": { "referenceKey": start_key }, "at": "end", "continuity": "g1" },
        "endSnap": { "target": { "referenceKey": end_key }, "at": "start", "continuity": "g1" }
    });
    let (n3, d3) = wire_add_edit_point_curve(&mut doc, &mut eval, &both).expect("dual-snap ep");
    let id3 = doc.append_feature(&n3, d3).expect("append dual-snap ep");
    let cur3 = doc.features().get(id3).unwrap().definition().clone();
    let mut req3 = scalar_edit_args("2.5");
    req3.id = id3.0;
    let err = curve_edit(&mut doc, &mut eval, &cur3, &req3)
        .expect_err("dual-snapped 2-point edit-point curve must decline edit");
    assert!(
        err.to_string().contains("unlocked edit point"),
        "unexpected error: {err}"
    );
}
