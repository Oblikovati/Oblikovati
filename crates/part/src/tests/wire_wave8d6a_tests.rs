// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-6a unit tests for `modelStates.*`, `partDesignViews.*`, feature lifecycle,
//! `model.tree`, `document.{get/set}EndOfPart`, `document.{get/set}SketchSettings`,
//! `workFeatures.setVisible`, and `freeform.*` wire handlers on [`PartFeatureSlice`].

use crate::{
    PartDocument, PartEvaluationService, PartFeatureSlice,
    feature::{
        freeform::{FreeformBoxDirection, FreeformBoxSpec, FreeformDefinition},
        part::PartFeatureDefinition,
    },
};
use oblikovati_api::{
    types::{
        MODEL_STATE_TABLE_PARAMETER_COLUMN, ORTHOGRAPHIC_PROJECTION, PartDesignViewCamera, Point,
        SketchSettings, Vector, WORK_PLANE_OFFSET, WORK_REF_XY_PLANE,
    },
    wire::*,
};
use oblikovati_foundation::{DocumentId, WorkPlaneOrigin, WorkPlaneReference};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

fn call_part<Req: Serialize, Resp: DeserializeOwned>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &Req,
) -> Resp {
    let raw = serde_json::to_string(req).unwrap();
    let out = PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{method} decode failed: {e} ({out})"))
}

#[test]
fn wave8d6a_model_states_and_part_design_views_round_trip() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "ParityPart");
    let mut eval = PartEvaluationService::new();
    let p_id = doc.add_user_parameter("Width", "20 mm").unwrap();

    // Model states: list, create, rename, copy, activate, getTable, verifyTable, setTable, delete.
    let list0: ModelStatesResult =
        call_part(&mut doc, &mut eval, METHOD_MODEL_STATES_LIST, &json!({}));
    assert_eq!(list0.model_states.unwrap().len(), 1);

    let created: ModelStateResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_CREATE,
        &CreateModelStateArgs {
            name: "VariantA".into(),
            ..Default::default()
        },
    );
    assert_eq!(created.model_state.name, "VariantA");
    assert!(
        PartFeatureSlice::dispatch_wire(
            &mut doc,
            &mut eval,
            METHOD_MODEL_STATES_CREATE,
            r#"{"name":"Bad","designView":"DV1"}"#,
        )
        .is_err()
    );

    let renamed: ModelStateResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_RENAME,
        &ModelStateNameArgs {
            id: created.model_state.id,
            name: "VariantB".into(),
        },
    );
    assert_eq!(renamed.model_state.name, "VariantB");

    let copied: ModelStateResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_COPY,
        &ModelStateNameArgs {
            id: renamed.model_state.id,
            name: "VariantC".into(),
        },
    );
    let act: ModelStateResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_ACTIVATE,
        &RepRef {
            id: copied.model_state.id,
        },
    );
    assert!(act.model_state.active);

    let tbl0: ModelStateTableView = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_GET_TABLE,
        &json!({}),
    );
    assert_eq!(tbl0.rows.as_ref().unwrap().len(), 3);

    let edit_args = SetModelStateTableArgs {
        expected_generation: tbl0.generation,
        rows: tbl0.rows.clone(),
        columns: Some(vec![ModelStateTableColumnRef {
            kind: MODEL_STATE_TABLE_PARAMETER_COLUMN,
            parameter_id: p_id.raw(),
            ..Default::default()
        }]),
        properties: None,
        suppressions: None,
        parameters: Some(vec![ModelStateTableParameter {
            parameter_id: p_id.raw(),
            base: "20 mm".into(),
            cells: Some(vec![ModelStateTableParameterCell {
                row: ModelStateTableRowRef {
                    member_id: copied.model_state.id,
                    draft_key: String::new(),
                },
                expression: Some(Box::new("30 mm".into())),
            }]),
        }]),
    };
    let ver: ModelStateTableVerification = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_VERIFY_TABLE,
        &edit_args,
    );
    assert!(ver.valid, "diagnostics={:?}", ver.diagnostics);
    let tbl1: ModelStateTableView = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_SET_TABLE,
        &edit_args,
    );
    assert_eq!(tbl1.parameters.unwrap().len(), 1);

    let after_del: ModelStatesResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_MODEL_STATES_DELETE,
        &RepRef {
            id: copied.model_state.id,
        },
    );
    assert_eq!(after_del.model_states.unwrap().len(), 2);

    // Part design views: list, copy, rename, activate, captureCamera, getCamera, setOptions, body/collection vis.
    let dv0: PartDesignViewsResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_LIST,
        &json!({}),
    );
    let primary_id = dv0.views.unwrap()[0].id;
    let dv_copy: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_COPY,
        &CopyPartDesignViewArgs {
            source_id: primary_id,
            name: "IsoView".into(),
        },
    );
    let dv_ren: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_RENAME,
        &RenamePartDesignViewArgs {
            id: dv_copy.view.id,
            name: "SectionIso".into(),
        },
    );
    assert_eq!(dv_ren.view.name, "SectionIso");
    let dv_act: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_ACTIVATE,
        &PartDesignViewRef { id: dv_ren.view.id },
    );
    assert!(dv_act.view.active);

    let cam = PartDesignViewCamera {
        eye: Point {
            x: 10.0,
            y: 10.0,
            z: 10.0,
        },
        target: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        scale: 1.0,
        near: 0.1,
        far: 100.0,
        projection: ORTHOGRAPHIC_PROJECTION,
    };
    let _: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA,
        &CapturePartDesignViewCameraArgs {
            id: dv_ren.view.id,
            camera: cam.clone(),
        },
    );
    let got_cam: PartDesignViewCamera = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_GET_CAMERA,
        &PartDesignViewRef { id: dv_ren.view.id },
    );
    assert_eq!(got_cam.eye, cam.eye);

    let _: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_SET_OPTIONS,
        &SetPartDesignViewOptionsArgs {
            id: dv_ren.view.id,
            published: Some(Box::new(true)),
            ..Default::default()
        },
    );
    let _: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY,
        &SetPartDesignViewBodyVisibilityArgs {
            id: dv_ren.view.id,
            body_keys: Some(vec!["body-0".into()]),
            visible: false,
        },
    );
    let col_res: CollectionResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_COLLECTIONS_CREATE,
        &json!({"name": "Group1"}),
    );
    let _: PartDesignViewResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY,
        &SetPartDesignViewCollectionVisibilityArgs {
            id: dv_ren.view.id,
            collection_i_ds: Some(vec![col_res.collection.id]),
            visible: false,
        },
    );
}

#[test]
fn wave8d6a_lifecycle_tree_eop_settings_visibility_and_freeform() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "LifePart");
    let mut eval = PartEvaluationService::new();

    // Add two work planes to test rename, reorder, suppress, dependencies, perf, EOP, delete.
    let _: WorkPlaneInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_WORK_PLANES_CREATE,
        &json!({"kind": WORK_PLANE_OFFSET.0, "refs": [WORK_REF_XY_PLANE], "offset": "5 mm"}),
    );
    let _: WorkPlaneInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_WORK_PLANES_CREATE,
        &json!({"kind": WORK_PLANE_OFFSET.0, "refs": [WORK_REF_XY_PLANE], "offset": "10 mm"}),
    );
    let wp1_id = doc.features().features()[0].id().0;
    let wp2_id = doc.features().features()[1].id().0;

    let ren: FeatureDetailResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_RENAME,
        &RenameFeatureArgs {
            id: wp1_id,
            name: "DatumA".into(),
        },
    );
    assert_eq!(ren.feature.feature_info.name, "DatumA");
    let reord: FeatureDetailResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_REORDER,
        &ReorderFeatureArgs {
            id: wp2_id,
            new_index: 0,
        },
    );
    assert_eq!(reord.feature.index, 0);
    let sup: FeatureDetailResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_SET_SUPPRESSED,
        &SetFeatureSuppressedArgs {
            id: wp1_id,
            suppressed: true,
        },
    );
    assert!(sup.feature.feature_info.suppressed);
    let deps: FeatureDependenciesResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_DEPENDENCIES,
        &FeatureDependenciesArgs {
            document: 0,
            id: wp1_id,
        },
    );
    assert_eq!(deps.id, wp1_id);

    let perf_all: serde_json::Value = call_part(&mut doc, &mut eval, "features.perf", &json!({}));
    assert_eq!(perf_all["features"].as_array().unwrap().len(), 2);
    let perf_one: serde_json::Value =
        call_part(&mut doc, &mut eval, "features.perf", &json!({"id": wp1_id}));
    assert_eq!(perf_one["name"], "DatumA");

    let tree: ModelTreeResult = call_part(&mut doc, &mut eval, METHOD_MODEL_TREE, &json!({}));
    assert_eq!(tree.features.unwrap().len(), 2);

    let eop0: EndOfPartResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_DOCUMENT_GET_END_OF_PART,
        &json!({}),
    );
    assert!(!eop0.rolled_back);
    let eop1: EndOfPartResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_DOCUMENT_SET_END_OF_PART,
        &SetEndOfPartArgs { position: 1 },
    );
    assert!(eop1.rolled_back && eop1.position == 1);
    let _: EndOfPartResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_DOCUMENT_SET_END_OF_PART,
        &SetEndOfPartArgs { position: -1 },
    );

    let sk0: SketchSettingsResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
        &GetSketchSettingsArgs::default(),
    );
    let sk1: SketchSettingsResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
        &SetSketchSettingsArgs {
            document: 0,
            settings: SketchSettings {
                infer_constraints: !sk0.settings.infer_constraints,
                ..sk0.settings
            },
        },
    );
    assert_ne!(
        sk1.settings.infer_constraints,
        sk0.settings.infer_constraints
    );

    let _: OKResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_WORK_FEATURES_SET_VISIBLE,
        &SetWorkFeatureVisibleArgs {
            ref_: WORK_REF_XY_PLANE.into(),
            visible: false,
        },
    );
    let _: OKResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_WORK_FEATURES_SET_VISIBLE,
        &SetWorkFeatureVisibleArgs {
            ref_: "DatumA".into(),
            visible: false,
        },
    );
    let _: OKResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_DELETE,
        &FeatureRefArgs { id: wp1_id },
    );

    // Freeform: setLevel, moveVertices, creaseEdges, getCage, convertToNurbs.
    let ff_def = FreeformDefinition::from_box(
        FreeformBoxSpec {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: 4.0,
            width_cm: 4.0,
            height_cm: 4.0,
            length_faces: 1,
            width_faces: 1,
            height_faces: 1,
            direction: FreeformBoxDirection::OneSide,
            symmetry_length: false,
            symmetry_width: false,
            symmetry_height: false,
        },
        true,
    )
    .unwrap();
    let ff_id = doc
        .append_feature(
            "Freeform1",
            PartFeatureDefinition::Freeform(Box::new(ff_def)),
        )
        .unwrap();
    let _: FeatureDetailResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FREEFORM_SET_LEVEL,
        &SetFreeformLevelArgs {
            id: ff_id.0,
            level: 2,
        },
    );
    let _: FeatureDetailResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FREEFORM_MOVE_VERTICES,
        &MoveFreeformVerticesArgs {
            id: ff_id.0,
            vertices: Some(vec![0, 1]),
            translation: [0.0, 0.0, 1.0],
        },
    );
    let _: FeatureDetailResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FREEFORM_CREASE_EDGES,
        &CreaseFreeformEdgesArgs {
            id: ff_id.0,
            edges: Some(vec![[0, 1]]),
            sharpness: 0.75,
        },
    );
    let cage: FreeformGetCageResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FREEFORM_GET_CAGE,
        &FreeformGetCageArgs { id: ff_id.0 },
    );
    assert_eq!(cage.level, 2);
    assert_eq!(cage.vertices.unwrap().len(), 8);
    assert_eq!(cage.creased_edges.unwrap().len(), 1);

    let nurbs: FreeformConvertToNurbsResult = call_part(
        &mut doc,
        &mut eval,
        METHOD_FREEFORM_CONVERT_TO_NURBS,
        &FreeformConvertToNurbsArgs {
            id: ff_id.0,
            replace: false,
            name: "NurbsSolid".into(),
        },
    );
    assert_eq!(nurbs.feature.feature_info.name, "NurbsSolid");
}
