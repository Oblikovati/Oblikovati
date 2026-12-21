// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests verifying all 27 `METHOD_SKETCH3_D_*` endpoints in `WorkspaceHost`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_sketch::Sketch3D;
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::json;

struct FixedGuids(u64);
impl GuidSource for FixedGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(DocumentGuid::from_bytes([self.0 as u8; 16]))
    }
}

fn call_json(
    host: &WorkspaceHost<'_, MemoryDocumentFiles>,
    method: &str,
    body: serde_json::Value,
) -> serde_json::Value {
    let raw = serde_json::to_vec(&body).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("WorkspaceHost::{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

#[test]
fn workspace_host_exposes_all_27_sketch3d_methods() {
    let supported = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for method in Sketch3D::WIRE_METHODS {
        assert!(
            supported.iter().any(|m| m == method),
            "WorkspaceHost missing {method}"
        );
    }
}

#[test]
fn workspace_host_drives_sketch3d_round_trip_on_active_part() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FixedGuids(1);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    let _ = call_json(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Sketch3DPart"}),
    );
    let created = call_json(&host, METHOD_SKETCH3_D_CREATE, json!({"name": "Guide3D"}));
    assert_eq!(created["sketchIndex"], 0);

    let line_id = add_constrained_dimensioned_line(&host);

    let ents = call_json(&host, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    assert_eq!(ents["entities"].as_array().expect("entities").len(), 3);
    assert!(line_id > 0);

    let listed = call_json(&host, METHOD_SKETCH3_D_LIST, json!({}));
    assert_eq!(listed["sketches"][0]["name"], "Guide3D");
}

/// Add a 10 mm line on sketch 0, constrain it parallel to X, and dimension it to 120 mm.
fn add_constrained_dimensioned_line(host: &WorkspaceHost<'_, MemoryDocumentFiles>) -> u64 {
    let line = call_json(
        host,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]
        }),
    );
    let line_id = line["entityId"].as_u64().expect("line id");
    let _ = call_json(
        host,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({
            "sketchIndex": 0, "kind": "parallelToXAxis", "entities": [line_id]
        }),
    );
    dimension_line_to_120_mm(host, line_id);
    line_id
}

fn dimension_line_to_120_mm(host: &WorkspaceHost<'_, MemoryDocumentFiles>, line_id: u64) {
    let _ = call_json(
        host,
        METHOD_SKETCH3_D_ADD_DIMENSION,
        json!({
            "sketchIndex": 0, "kind": "lineLength", "entities": [line_id], "expression": "120 mm"
        }),
    );
}

#[test]
fn wire_command_line_submit_commits_line3d_and_circle3d() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FixedGuids(10);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let _ = call_json(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "WireRepl3D"}),
    );
    let line_res = call_json(
        &host,
        METHOD_COMMAND_LINE_SUBMIT,
        json!({"line": "LINE3D 0,0,0 10,0,5"}),
    );
    assert!(line_res["error"].as_str().unwrap_or("").is_empty());
    let circle_res = call_json(
        &host,
        METHOD_COMMAND_LINE_SUBMIT,
        json!({"line": "CIRCLE3D 0,0,0 5"}),
    );
    assert!(circle_res["error"].as_str().unwrap_or("").is_empty());
    let ents = call_json(&host, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let list = ents["entities"].as_array().expect("entities");
    let arcs = list.iter().filter(|e| e["kind"] == "arc").count();
    let lines = list.iter().filter(|e| e["kind"] == "line").count();
    assert_eq!((lines, arcs), (1, 2));
}

#[test]
fn commit_sketch3d_batch_is_atomic_on_error_and_single_undo_on_success() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FixedGuids(20);
    let doc_id = ws
        .create_document(
            oblikovati_foundation::DocumentKind::Part,
            "Batch3D",
            "0.170.0",
            &mut guids,
        )
        .expect("create part");
    let err = ws.commit_sketch3d_batch("Bad Batch", false, |sid| {
        let good = serde_json::to_vec(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: "point".into(),
            points: Some(vec![Some(vec![1.0, 2.0, 3.0])]),
            ..Default::default()
        })
        .expect("encode");
        let bad = serde_json::to_vec(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: "unknownKind".into(),
            ..Default::default()
        })
        .expect("encode");
        Ok(vec![
            (METHOD_SKETCH3_D_ADD_ENTITY.into(), good),
            (METHOD_SKETCH3_D_ADD_ENTITY.into(), bad),
        ])
    });
    assert!(err.is_err());
    assert!(ws.undo(doc_id).is_err());
    let ok = ws.commit_sketch3d_batch("Good Batch", false, |sid| {
        let pt = serde_json::to_vec(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: "point".into(),
            points: Some(vec![Some(vec![1.0, 2.0, 3.0])]),
            ..Default::default()
        })
        .expect("encode");
        Ok(vec![(METHOD_SKETCH3_D_ADD_ENTITY.into(), pt)])
    });
    assert!(ok.is_ok());
    assert!(ws.undo(doc_id).is_ok());
}

#[test]
fn repl_spline3d_requires_three_points_and_non_point_commands_do_not_commit() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = FixedGuids(30);
    let _ = ws
        .create_document(
            oblikovati_foundation::DocumentKind::Part,
            "SplineRepl",
            "0.170.0",
            &mut guids,
        )
        .expect("create part");
    let _ = ws.submit_command_line("SPLINE3D 0,0,0 1,1,1");
    let too_few = ws.submit_command_line("");
    assert!(too_few.error.contains("expected >= 3"));
    let _ = ws.submit_command_line("2,0,2");
    let done = ws.submit_command_line("");
    assert!(done.error.is_empty());
    let _ = ws.submit_command_line("HELIX3D");
    let rejected = ws.submit_command_line("");
    assert!(!rejected.error.is_empty());
    assert!(ws.repl().active_tool().is_some());
}
