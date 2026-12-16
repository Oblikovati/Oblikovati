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
