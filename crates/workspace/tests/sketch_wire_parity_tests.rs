// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Integration tests verifying that `WorkspaceHost::supported_methods()` registers
//! all 67 2D Sketch `METHOD_SKETCH_*` wire endpoints and routes them end-to-end (#4306).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use std::collections::BTreeSet;

struct FixedGuids(u64);

impl GuidSource for FixedGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        format!("4f424c4b-5654-4000-8000-{:012x}", self.0)
            .parse()
            .map_err(|e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            })
    }
}

const ALL_67_SKETCH_METHODS: &[&str] = &[
    METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
    METHOD_SKETCH_ADD_BLOCK_INSTANCE,
    METHOD_SKETCH_ADD_CONSTRAINT,
    METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_ADD_FILL_REGION,
    METHOD_SKETCH_ADD_IMAGE,
    METHOD_SKETCH_ADD_PATTERN,
    METHOD_SKETCH_ADD_TEXT,
    METHOD_SKETCH_AUTO_DIMENSION,
    METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
    METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
    METHOD_SKETCH_BLOCK_DEFINITION_LIST,
    METHOD_SKETCH_COMMIT_MOVE,
    METHOD_SKETCH_CONSTRAINTS,
    METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_CONSTRAINT_STATUS,
    METHOD_SKETCH_COPY_TO,
    METHOD_SKETCH_CREATE,
    METHOD_SKETCH_DELETE,
    METHOD_SKETCH_DELETE_CONSTRAINT,
    METHOD_SKETCH_DELETE_DIMENSION,
    METHOD_SKETCH_DEPENDENTS,
    METHOD_SKETCH_DIMENSIONS,
    METHOD_SKETCH_DRIVE_DIMENSION,
    METHOD_SKETCH_EDIT,
    METHOD_SKETCH_EDIT_TEXT,
    METHOD_SKETCH_ENTITIES,
    METHOD_SKETCH_EXIT_EDIT,
    METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
    METHOD_SKETCH_GET,
    METHOD_SKETCH_GET_COORDINATE_FRAME,
    METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_GET_ENTITY_FORMAT,
    METHOD_SKETCH_GET_FORMAT_MODES,
    METHOD_SKETCH_GET_INFERENCE_OPTIONS,
    METHOD_SKETCH_GET_INFERENCE_SCOPE,
    METHOD_SKETCH_GET_TEXT,
    METHOD_SKETCH_LIST,
    METHOD_SKETCH_LIST_BLOCK_INSTANCES,
    METHOD_SKETCH_MOVE_DIMENSION,
    METHOD_SKETCH_OFFSET,
    METHOD_SKETCH_PLAN_MOVE,
    METHOD_SKETCH_PREVIEW_COORDINATE_FRAME,
    METHOD_SKETCH_PROFILES,
    METHOD_SKETCH_PROJECT,
    METHOD_SKETCH_PROJECT_CUT_EDGES,
    METHOD_SKETCH_PROJECT_SILHOUETTE,
    METHOD_SKETCH_RECTANGLE,
    METHOD_SKETCH_REFERENCE_KEY,
    METHOD_SKETCH_REGION_PROPERTIES,
    METHOD_SKETCH_RESOLVE_REFERENCE,
    METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR,
    METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR,
    METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_SET_COORDINATE_FRAME,
    METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_SET_ENTITY_FORMAT,
    METHOD_SKETCH_SET_FORMAT_MODES,
    METHOD_SKETCH_SET_INFERENCE_OPTIONS,
    METHOD_SKETCH_SET_INFERENCE_SCOPE,
    METHOD_SKETCH_SET_PROPERTY,
    METHOD_SKETCH_SET_SPLINE_HANDLE,
    METHOD_SKETCH_SET_TEXT_FONT,
    METHOD_SKETCH_SOLVE,
    METHOD_SKETCH_TRANSFORM,
];

#[test]
fn workspace_host_supported_methods_registers_all_67_2d_sketch_methods() {
    let supported: BTreeSet<String> = WorkspaceHost::<MemoryDocumentFiles>::supported_methods()
        .into_iter()
        .collect();
    assert_eq!(ALL_67_SKETCH_METHODS.len(), 67);
    let missing: Vec<&str> = ALL_67_SKETCH_METHODS
        .iter()
        .copied()
        .filter(|m| !supported.contains(*m))
        .collect();
    assert!(
        missing.is_empty(),
        "missing METHOD_SKETCH_* handlers: {missing:?}"
    );
}

#[test]
fn workspace_host_routes_extended_2d_sketch_methods_end_to_end() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FixedGuids(0);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    let doc_req = serde_json::to_vec(&CreateDocumentArgs {
        type_: "part".into(),
        ..CreateDocumentArgs::default()
    })
    .expect("encode create doc");
    host.call(METHOD_DOCUMENTS_CREATE, &doc_req)
        .expect("create part");

    let sk_req = serde_json::to_vec(&CreateSketchArgs {
        plane: "XY".into(),
        ..CreateSketchArgs::default()
    })
    .expect("encode create sketch");
    let sk_raw = host
        .call(METHOD_SKETCH_CREATE, &sk_req)
        .expect("create sketch");
    let created: CreateSketchResult = serde_json::from_slice(&sk_raw).expect("decode sketch");

    let list_raw = host.call(METHOD_SKETCH_LIST, b"{}").expect("sketch.list");
    let listed: ListSketchesResult = serde_json::from_slice(&list_raw).expect("decode list");
    assert_eq!(listed.sketches.as_deref().map(<[_]>::len), Some(1));

    let edit_req = serde_json::to_vec(&SketchArgs {
        sketch_index: created.sketch_index,
    })
    .expect("encode edit");
    let edit_raw = host
        .call(METHOD_SKETCH_EDIT, &edit_req)
        .expect("sketch.edit");
    let edit: EditSketchResult = serde_json::from_slice(&edit_raw).expect("decode edit");
    assert!(edit.editing);

    let inf_raw = host
        .call(METHOD_SKETCH_GET_INFERENCE_OPTIONS, b"{}")
        .expect("inference options");
    let inf: InferenceOptionsView = serde_json::from_slice(&inf_raw).expect("decode inference");
    assert!(inf.infer_enabled);

    let rk_raw = host
        .call(METHOD_SKETCH_REFERENCE_KEY, &edit_req)
        .expect("referenceKey");
    let rk: SketchReferenceKeyResult = serde_json::from_slice(&rk_raw).expect("decode rk");
    let res_req = serde_json::to_vec(&ResolveSketchReferenceArgs {
        reference_key: rk.reference_key,
    })
    .expect("encode resolve");
    let res_raw = host
        .call(METHOD_SKETCH_RESOLVE_REFERENCE, &res_req)
        .expect("resolveReference");
    let res: ResolveSketchReferenceResult = serde_json::from_slice(&res_raw).expect("decode res");
    assert!(res.found);
    assert_eq!(res.sketch_index, created.sketch_index);
}

#[test]
fn workspace_host_registers_exchange_and_sketch_settings_methods() {
    let supported: BTreeSet<String> = WorkspaceHost::<MemoryDocumentFiles>::supported_methods()
        .into_iter()
        .collect();
    for method in [
        METHOD_IMPORT_DWG,
        METHOD_IMPORT_DXF,
        METHOD_EXPORT_DXF,
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
    ] {
        assert!(supported.contains(method), "missing wire method {method}");
    }
}

#[test]
fn dimension_expression_and_real_sketch_ops_work_end_to_end() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FixedGuids(10);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    let doc_req = serde_json::to_vec(&CreateDocumentArgs {
        type_: "part".into(),
        ..CreateDocumentArgs::default()
    })
    .unwrap();
    host.call(METHOD_DOCUMENTS_CREATE, &doc_req).unwrap();

    let sk_raw = host
        .call(
            METHOD_SKETCH_CREATE,
            &serde_json::to_vec(&CreateSketchArgs {
                plane: "XZ".into(),
                ..CreateSketchArgs::default()
            })
            .unwrap(),
        )
        .unwrap();
    let sk: CreateSketchResult = serde_json::from_slice(&sk_raw).unwrap();

    let info_raw = host
        .call(
            METHOD_SKETCH_GET,
            &serde_json::to_vec(&SketchArgs {
                sketch_index: sk.sketch_index,
            })
            .unwrap(),
        )
        .unwrap();
    let info: SketchInfo = serde_json::from_slice(&info_raw).unwrap();
    assert_eq!(info.plane, "XZ");
    assert!(info.healthy);

    let circle_raw = host
        .call(
            METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
            &serde_json::to_vec(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![1.0, 2.0])]),
                radius: "2 cm".into(),
                ..AddSketchEntityArgs::default()
            })
            .unwrap(),
        )
        .unwrap();
    let circle: AddSketchEntityResult = serde_json::from_slice(&circle_raw).unwrap();
    assert!(circle.entity_id > 0);

    let props_raw = host
        .call(
            METHOD_SKETCH_REGION_PROPERTIES,
            &serde_json::to_vec(&RegionPropertiesArgs {
                sketch_index: sk.sketch_index,
                profile_index: 0,
                accuracy: "high".into(),
            })
            .unwrap(),
        )
        .unwrap();
    let props: RegionPropertiesResult = serde_json::from_slice(&props_raw).unwrap();
    assert!((props.area - std::f64::consts::PI * 4.0).abs() < 1e-6);
    assert!((props.perimeter - std::f64::consts::TAU * 2.0).abs() < 1e-6);
    assert_eq!(props.centroid.as_deref(), Some(&[1.0, 2.0][..]));

    host.call(
        METHOD_SKETCH_RECTANGLE,
        &serde_json::to_vec(&SketchRectangleArgs {
            sketch_index: sk.sketch_index,
            width: "20 mm".into(),
            height: "10 mm".into(),
        })
        .unwrap(),
    )
    .unwrap();

    host.call(
        METHOD_SKETCH_DRIVE_DIMENSION,
        &serde_json::to_vec(&DriveDimensionArgs {
            sketch_index: sk.sketch_index,
            dimension_index: 0,
            expression: "30 mm".into(),
            set_driven: false,
            driven: false,
            set_limits: true,
            min: 0.5,
            max: 10.0,
        })
        .unwrap(),
    )
    .unwrap();

    let bad_drive = host.call(
        METHOD_SKETCH_DRIVE_DIMENSION,
        &serde_json::to_vec(&DriveDimensionArgs {
            sketch_index: sk.sketch_index,
            dimension_index: 0,
            expression: "not_a_valid_expr +++".into(),
            ..DriveDimensionArgs::default()
        })
        .unwrap(),
    );
    assert!(bad_drive.is_err());
}
