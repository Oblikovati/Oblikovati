// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration coverage for `PartFeatureSlice::dispatch_wire` across feature lifecycle,
//! datum work features, model tree & health, thread tables, associative cut-edge projections,
//! transient B-Rep primitives, and slice catalog/router registration (#4307).

use crate::support::{annulus_sketch, part_doc, rect_sketch, xy_at_z};
use oblikovati_api::{
    types::{
        WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS, WORK_PLANE_OFFSET, WORK_PLANE_THREE_POINTS,
        WORK_POINT_ON_POINT, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_X_AXIS,
        WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS, WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::{
        CreateWorkAxisArgs, CreateWorkPlaneArgs, CreateWorkPointArgs, DeleteWorkFeatureArgs,
        FeatureDependenciesArgs, FeatureRefArgs, FlipWorkPlaneArgs, METHOD_ANALYSIS_MODEL_HEALTH,
        METHOD_FEATURES_DELETE, METHOD_FEATURES_DEPENDENCIES, METHOD_FEATURES_GET,
        METHOD_FEATURES_RENAME, METHOD_FEATURES_REORDER, METHOD_FEATURES_SET_SUPPRESSED,
        METHOD_MODEL_TREE, METHOD_SKETCH_PROJECT_CUT_EDGES, METHOD_THREADS_RESOLVE,
        METHOD_THREADS_TABLE_QUERY, METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST,
        METHOD_WORK_FEATURES_DELETE, METHOD_WORK_FEATURES_SET_VISIBLE, METHOD_WORK_PLANES_CREATE,
        METHOD_WORK_PLANES_FLIP_NORMAL, METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE,
        METHOD_WORK_POINTS_CREATE, METHOD_WORK_POINTS_LIST, ProjectCutEdgesArgs,
        RedefineWorkPlaneArgs, RenameFeatureArgs, ReorderFeatureArgs, ResolveThreadArgs,
        ScalarEdit, SetFeatureSuppressedArgs, SetWorkFeatureVisibleArgs, ThreadTableQueryArgs,
    },
};
use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
use oblikovati_foundation::FeatureId;
use oblikovati_part::{
    PartDocument, PartEvaluationService, PartFeatureDefinition, PartFeatureKind, PartFeatureSlice,
};
use serde::Serialize;
use serde_json::{Value, json};

fn call_wire<T: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &T,
) -> Value {
    let raw = serde_json::to_string(req).unwrap();
    let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_str(&reply).unwrap()
}

fn call_wire_err<T: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &T,
) {
    let raw = serde_json::to_string(req).unwrap();
    assert!(
        PartFeatureSlice::dispatch_wire(doc, eval, method, &raw).is_err(),
        "expected wire {method} to reject invalid request"
    );
}

#[test]
fn part_feature_slice_registers_catalog_repl_bindings_and_edit_tool() {
    let mut catalog = CommandCatalog::new();
    PartFeatureSlice::register_slices(&mut catalog).unwrap();
    let mut repl = CommandRepl::new(catalog);
    PartFeatureSlice::register_tool_factories(&mut repl);
    let mut router = KeyboardRouter::new();
    PartFeatureSlice::register_bindings(&mut router).unwrap();
    assert!(PartFeatureSlice::new(PartFeatureKind::Extrude).kind() == PartFeatureKind::Extrude);

    let mut doc = part_doc(901, "EditToolDoc");
    let (s, sel) = rect_sketch(0.0, 0.0, 2.0, 2.0);
    let sk = doc.add_sketch("S1", xy_at_z(0.0), s).unwrap();
    let fid = doc
        .append_feature(
            "Box",
            PartFeatureDefinition::extrude_new_body(sk, sel, 2.0, 0.0).unwrap(),
        )
        .unwrap();
    let tool = PartFeatureSlice::edit_tool(&doc, FeatureId::new(fid.0).unwrap()).unwrap();
    assert!(!tool.panel_spec().sections.is_empty());
}

#[test]
fn wire_lifecycle_handles_rename_dependencies_suppress_reorder_delete_and_model_tree() {
    let mut doc = part_doc(902, "LifecyclePart");
    let mut eval = PartEvaluationService::new();
    let (s1, sel1) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk1 = doc.add_sketch("BaseSketch", xy_at_z(0.0), s1).unwrap();
    let f1 = doc
        .append_feature(
            "BaseBox",
            PartFeatureDefinition::extrude_new_body(sk1, sel1, 3.0, 0.0).unwrap(),
        )
        .unwrap();
    let (s2, sel2) = rect_sketch(6.0, 0.0, 2.0, 2.0);
    let sk2 = doc.add_sketch("SideSketch", xy_at_z(0.0), s2).unwrap();
    let f2 = doc
        .append_feature(
            "SideBox",
            PartFeatureDefinition::extrude_new_body(sk2, sel2, 2.0, 0.0).unwrap(),
        )
        .unwrap();

    verify_feature_inspect_and_rename(&mut doc, &mut eval, f1.0);
    verify_suppress_reorder_and_tree(&mut doc, &mut eval, f1.0, f2.0);
}

fn verify_feature_inspect_and_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: u64,
) {
    let detail = call_wire(doc, eval, METHOD_FEATURES_GET, &FeatureRefArgs { id });
    assert_eq!(detail["feature"]["id"], id);
    let deps = call_wire(
        doc,
        eval,
        METHOD_FEATURES_DEPENDENCIES,
        &FeatureDependenciesArgs {
            id,
            ..FeatureDependenciesArgs::default()
        },
    );
    assert_eq!(deps["id"], id);
    let renamed = call_wire(
        doc,
        eval,
        METHOD_FEATURES_RENAME,
        &RenameFeatureArgs {
            id,
            name: "MainBlock".into(),
        },
    );
    assert_eq!(renamed["feature"]["name"], "MainBlock");
}

fn verify_suppress_reorder_and_tree(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    f1: u64,
    f2: u64,
) {
    let sup = call_wire(
        doc,
        eval,
        METHOD_FEATURES_SET_SUPPRESSED,
        &SetFeatureSuppressedArgs {
            id: f2,
            suppressed: true,
        },
    );
    assert_eq!(sup["feature"]["suppressed"], true);
    let _ = call_wire(
        doc,
        eval,
        METHOD_FEATURES_SET_SUPPRESSED,
        &SetFeatureSuppressedArgs {
            id: f2,
            suppressed: false,
        },
    );
    let reordered = call_wire(
        doc,
        eval,
        METHOD_FEATURES_REORDER,
        &ReorderFeatureArgs {
            id: f2,
            new_index: 0,
        },
    );
    assert_eq!(reordered["feature"]["id"], f2);
    call_wire_err(
        doc,
        eval,
        METHOD_FEATURES_REORDER,
        &ReorderFeatureArgs {
            id: f1,
            new_index: -1,
        },
    );

    let tree = call_wire(doc, eval, METHOD_MODEL_TREE, &json!({}));
    assert_eq!(tree["sketches"], 2);
    let health = call_wire(doc, eval, METHOD_ANALYSIS_MODEL_HEALTH, &json!({}));
    assert_eq!(health["overall"], "ok");
    let deleted = call_wire(
        doc,
        eval,
        METHOD_FEATURES_DELETE,
        &FeatureRefArgs { id: f2 },
    );
    assert_eq!(deleted["deleted"], true);
}

#[test]
fn wire_datum_work_features_visibility_redefine_flip_and_cascade_delete() {
    let mut doc = part_doc(903, "DatumPart");
    let mut eval = PartEvaluationService::new();
    verify_origin_visibility_and_delete_rejection(&mut doc, &mut eval);
    let (pt1_ref, pt2_ref) = create_points_and_axes(&mut doc, &mut eval);
    create_redefine_flip_and_delete_planes(&mut doc, &mut eval, &pt1_ref, &pt2_ref);
}

fn verify_origin_visibility_and_delete_rejection(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) {
    for item in [
        WORK_REF_XY_PLANE,
        WORK_REF_XZ_PLANE,
        WORK_REF_YZ_PLANE,
        WORK_REF_X_AXIS,
        WORK_REF_Y_AXIS,
        WORK_REF_Z_AXIS,
        WORK_REF_CENTER,
    ] {
        let res = call_wire(
            doc,
            eval,
            METHOD_WORK_FEATURES_SET_VISIBLE,
            &SetWorkFeatureVisibleArgs {
                ref_: item.into(),
                visible: false,
            },
        );
        assert_eq!(res["ok"], true);
    }
    call_wire_err(
        doc,
        eval,
        METHOD_WORK_FEATURES_DELETE,
        &DeleteWorkFeatureArgs {
            ref_: WORK_REF_XY_PLANE.into(),
            retain_dependents: false,
        },
    );
}

fn create_points_and_axes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> (String, String) {
    let p1 = call_wire(
        doc,
        eval,
        METHOD_WORK_POINTS_CREATE,
        &CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.to_string(),
            at: Some(vec![1.0, 0.0, 0.0]),
            ..CreateWorkPointArgs::default()
        },
    );
    let p1_ref = p1["ref"].as_str().unwrap().to_owned();
    let p2 = call_wire(
        doc,
        eval,
        METHOD_WORK_POINTS_CREATE,
        &CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.to_string(),
            at: Some(vec![0.0, 2.0, 0.0]),
            ..CreateWorkPointArgs::default()
        },
    );
    let p2_ref = p2["ref"].as_str().unwrap().to_owned();
    let _ = call_wire(
        doc,
        eval,
        METHOD_WORK_POINTS_CREATE,
        &CreateWorkPointArgs {
            kind: WORK_POINT_ON_POINT.0.to_string(),
            refs: Some(vec![p1_ref.clone()]),
            ..CreateWorkPointArgs::default()
        },
    );
    let pts = call_wire(doc, eval, METHOD_WORK_POINTS_LIST, &json!({}));
    // The center point of the origin frame and three user points.
    assert_eq!(pts["points"].as_array().unwrap().len(), 4);

    let _ = call_wire(
        doc,
        eval,
        METHOD_WORK_AXES_CREATE,
        &CreateWorkAxisArgs {
            kind: WORK_AXIS_LINE.0.to_string(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            direction: Some(vec![0.0, 0.0, 1.0]),
            ..CreateWorkAxisArgs::default()
        },
    );
    let ax2 = call_wire(
        doc,
        eval,
        METHOD_WORK_AXES_CREATE,
        &CreateWorkAxisArgs {
            kind: WORK_AXIS_TWO_POINTS.0.to_string(),
            refs: Some(vec![p1_ref.clone(), p2_ref.clone()]),
            ..CreateWorkAxisArgs::default()
        },
    );
    assert_eq!(ax2["healthy"], true);
    let axes = call_wire(doc, eval, METHOD_WORK_AXES_LIST, &json!({}));
    // The three origin axes and two user axes.
    assert_eq!(axes["axes"].as_array().unwrap().len(), 5);
    (p1_ref, p2_ref)
}

fn create_redefine_flip_and_delete_planes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    pt1_ref: &str,
    pt2_ref: &str,
) {
    let wp1 = call_wire(
        doc,
        eval,
        METHOD_WORK_PLANES_CREATE,
        &CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.to_string(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            offset: "15 mm".into(),
            ..CreateWorkPlaneArgs::default()
        },
    );
    let wp1_idx = wp1["index"].as_i64().unwrap();
    let wp1_ref = wp1["ref"].as_str().unwrap().to_owned();
    let wp2 = call_wire(
        doc,
        eval,
        METHOD_WORK_PLANES_CREATE,
        &CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.to_string(),
            refs: Some(vec![wp1_ref.clone()]),
            offset: "5 mm".into(),
            ..CreateWorkPlaneArgs::default()
        },
    );
    assert_eq!(wp2["healthy"], true);

    let p3 = call_wire(
        doc,
        eval,
        METHOD_WORK_POINTS_CREATE,
        &CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.to_string(),
            at: Some(vec![0.0, 0.0, 3.0]),
            ..CreateWorkPointArgs::default()
        },
    );
    let _ = call_wire(
        doc,
        eval,
        METHOD_WORK_PLANES_CREATE,
        &CreateWorkPlaneArgs {
            kind: WORK_PLANE_THREE_POINTS.0.to_string(),
            refs: Some(vec![
                pt1_ref.into(),
                pt2_ref.into(),
                p3["ref"].as_str().unwrap().into(),
            ]),
            ..CreateWorkPlaneArgs::default()
        },
    );
    let _ = call_wire(
        doc,
        eval,
        METHOD_WORK_PLANES_REDEFINE,
        &RedefineWorkPlaneArgs {
            index: wp1_idx,
            scalars: Some(vec![ScalarEdit {
                index: 0,
                value: "2.5 cm".into(),
            }]),
            ..RedefineWorkPlaneArgs::default()
        },
    );
    let _ = call_wire(
        doc,
        eval,
        METHOD_WORK_PLANES_FLIP_NORMAL,
        &FlipWorkPlaneArgs { index: wp1_idx },
    );
    let _ = call_wire(
        doc,
        eval,
        METHOD_WORK_FEATURES_SET_VISIBLE,
        &SetWorkFeatureVisibleArgs {
            ref_: wp1_ref.clone(),
            visible: false,
        },
    );
    let list = call_wire(doc, eval, METHOD_WORK_PLANES_LIST, &json!({}));
    assert!(list["planes"].as_array().unwrap().len() >= 6);
    let del = call_wire(
        doc,
        eval,
        METHOD_WORK_FEATURES_DELETE,
        &DeleteWorkFeatureArgs {
            ref_: wp1_ref,
            retain_dependents: false,
        },
    );
    assert!(del["deleted"].as_array().unwrap().len() >= 2);
}

#[test]
fn wire_threads_table_query_resolve_and_cut_edge_projections() {
    let mut doc = part_doc(904, "ThreadsAndCutEdges");
    let mut eval = PartEvaluationService::new();
    verify_thread_queries_and_resolutions(&mut doc, &mut eval);
    verify_cut_edge_projection_and_sync(&mut doc, &mut eval);
}

fn verify_thread_queries_and_resolutions(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let root = call_wire(
        doc,
        eval,
        METHOD_THREADS_TABLE_QUERY,
        &ThreadTableQueryArgs::default(),
    );
    assert_eq!(root["threadTypes"].as_array().unwrap().len(), 4);
    for (std_name, nom) in [
        ("ISO", "M8"),
        ("ANSI", "1/4"),
        ("JIS", "13.157"),
        ("JIS Pipe Threads", "13.157"),
    ] {
        let res = call_wire(
            doc,
            eval,
            METHOD_THREADS_TABLE_QUERY,
            &ThreadTableQueryArgs {
                thread_type: std_name.into(),
                nominal_size: nom.into(),
                ..ThreadTableQueryArgs::default()
            },
        );
        assert!(
            res["designations"]
                .as_array()
                .is_some_and(|d| !d.is_empty())
        );
    }
    for desig in ["M10x1.5", "M6", "1/4-20 UNC", "#8-32 UNC", "G 1/4"] {
        let resolved = call_wire(
            doc,
            eval,
            METHOD_THREADS_RESOLVE,
            &ResolveThreadArgs {
                designation: desig.into(),
                class: "6g".into(),
                internal: true,
                ..ResolveThreadArgs::default()
            },
        );
        assert!(resolved["majorDiameter"].as_f64().unwrap() > 0.0);
    }
    call_wire_err(
        doc,
        eval,
        METHOD_THREADS_RESOLVE,
        &ResolveThreadArgs {
            designation: "NOT_A_THREAD".into(),
            ..ResolveThreadArgs::default()
        },
    );
}

fn verify_cut_edge_projection_and_sync(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let (s, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk_base = doc.add_sketch("Base", xy_at_z(0.0), s).unwrap();
    let box_id = doc
        .append_feature(
            "CutTarget",
            PartFeatureDefinition::extrude_new_body(sk_base, sel, 4.0, 0.0).unwrap(),
        )
        .unwrap();
    let sk_sec = doc
        .add_sketch("MidPlane", xy_at_z(2.0), annulus_sketch(0.5, 0.2))
        .unwrap();
    let proj = call_wire(
        doc,
        eval,
        METHOD_SKETCH_PROJECT_CUT_EDGES,
        &ProjectCutEdgesArgs {
            sketch_index: doc.sketches().wire_index(sk_sec).unwrap(),
        },
    );
    assert_eq!(proj["healthy"], true);
    assert_eq!(proj["created"].as_array().unwrap().len(), 4);
    assert!(!PartFeatureSlice::sync_cut_edge_projections(doc, eval).unwrap());
    let (s_wide, sel_wide) = rect_sketch(0.0, 0.0, 6.0, 6.0);
    doc.replace_sketch_geometry(sk_base, s_wide).unwrap();
    doc.replace_feature(
        box_id,
        PartFeatureDefinition::extrude_new_body(sk_base, sel_wide, 4.0, 0.0).unwrap(),
    )
    .unwrap();
    assert!(PartFeatureSlice::sync_cut_edge_projections(doc, eval).unwrap());
}
