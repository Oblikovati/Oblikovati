// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests verifying 80/80 `METHOD_ASSEMBLY_*` wire endpoints are exposed by
//! `WorkspaceHost::supported_methods()` and execute end to end (#4302).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct ParityGuids(u64);

impl GuidSource for ParityGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("88880000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode");
    host.call(method, &raw)
        .expect_err("expected error")
        .to_string()
}

const ALL_80_ASSEMBLY_METHODS: [&str; 80] = [
    METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_ASSEMBLY_SUPPRESS,
    METHOD_ASSEMBLY_REMOVE,
    METHOD_ASSEMBLY_REPLACE,
    METHOD_ASSEMBLY_GROUND,
    METHOD_ASSEMBLY_TRANSFORM,
    METHOD_ASSEMBLY_PLACE,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
    METHOD_ASSEMBLY_ADD_VIRTUAL,
    METHOD_ASSEMBLY_SET_VISIBLE,
    METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
    METHOD_ASSEMBLY_SET_FLEXIBLE,
    METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
    METHOD_ASSEMBLY_SUBSTITUTE,
    METHOD_ASSEMBLY_OPTIONS_GET,
    METHOD_ASSEMBLY_OPTIONS_SET,
    METHOD_ASSEMBLY_COPY,
    METHOD_ASSEMBLY_MIRROR,
    METHOD_ASSEMBLY_MIRROR_INTO_PART,
    METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    METHOD_ASSEMBLY_DERIVE_CREATE,
    METHOD_ASSEMBLY_DERIVE_STATUS,
    METHOD_ASSEMBLY_DERIVE_UPDATE,
    METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
    METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
    METHOD_ASSEMBLY_BOM_VIEW,
    METHOD_ASSEMBLY_BOM_EXPORT,
    METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
    METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
    METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
    METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH,
    METHOD_ASSEMBLY_CONSTRAINTS_SOLVE,
    METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
    METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
    METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
    METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
    METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
    METHOD_ASSEMBLY_JOINTS_ADD_BALL,
    METHOD_ASSEMBLY_JOINTS_DELETE,
    METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
    METHOD_ASSEMBLY_JOINTS_SET_FLIP,
    METHOD_ASSEMBLY_JOINTS_SET_STATE,
    METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
    METHOD_ASSEMBLY_DRIVE_PREVIEW,
    METHOD_ASSEMBLY_PATTERN_CREATE,
    METHOD_ASSEMBLY_PATTERN_LIST,
    METHOD_ASSEMBLY_PATTERN_DELETE,
    METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
    METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_ASSEMBLY_FEATURES_ADD,
    METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
    METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
    METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
    METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
    METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
    METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
    METHOD_ASSEMBLY_FEATURES_EDIT,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
    METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
    METHOD_ASSEMBLY_GET_END_OF_FEATURES,
    METHOD_ASSEMBLY_SET_END_OF_FEATURES,
];

#[test]
fn workspace_host_supported_methods_exposes_all_80_assembly_methods() {
    let supported = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for method in ALL_80_ASSEMBLY_METHODS {
        assert!(
            supported.iter().any(|m| m == method),
            "WorkspaceHost::supported_methods() missing {method}"
        );
    }
}

#[test]
fn assembly_wave2_extended_constraints_joints_drive_and_pattern_reposition() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ParityGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "ExtRelations" }),
    );
    let a = call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "GearA:1", "partNumber": "G1" }),
    )["occurrence"]["id"]
        .as_u64()
        .unwrap();
    let b = call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "GearB:1", "partNumber": "G2" }),
    )["occurrence"]["id"]
        .as_u64()
        .unwrap();
    let ga = json!({ "occurrence": a, "entity": "face:0" });
    let gb = json!({ "occurrence": b, "entity": "face:1" });

    for (method, body) in [
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
            json!({ "a": ga, "b": gb, "ratio": 2.0 }),
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
            json!({ "a": ga, "b": gb, "distance": 10.0 }),
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
            json!({ "a": ga, "b": gb, "ratio": 1.5 }),
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
            json!({ "a": ga, "b": gb }),
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
            json!({ "a": ga, "b": gb, "kind": "customTrack", "params": [3.5] }),
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
            json!({ "a": ga, "b": gb, "prefer": "flush" }),
        ),
    ] {
        let res = call(&host, method, body);
        assert!(res["constraint"]["id"].as_u64().unwrap() > 0);
    }

    let joint = call(
        &host,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        json!({ "a": ga, "b": gb }),
    );
    let jid = joint["joint"]["id"].as_u64().unwrap();
    let origin = call(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
        json!({ "id": jid, "which": 1, "mode": "offset", "xOffset": 1.0, "yOffset": 2.0, "faceA": ga, "faceB": gb }),
    );
    assert_eq!(origin["joint"]["id"], jid);

    let drive = call(
        &host,
        METHOD_ASSEMBLY_DRIVE_PREVIEW,
        json!({ "joint": jid, "settings": { "start": 0.0, "end": 90.0, "step": 30.0 } }),
    );
    assert_eq!(drive["frames"].as_array().unwrap().len(), 4);

    let pat = call(
        &host,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        json!({ "seed": a, "kind": "rectangular", "direction1": [1.0, 0.0, 0.0], "count1": 2, "spacing1": 20.0, "count2": 1 }),
    );
    let pid = pat["pattern"]["id"].as_u64().unwrap();
    let repos = call(
        &host,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
        json!({
            "pattern": pid,
            "element": 1,
            "transform": [1.0,0.0,0.0,50.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0]
        }),
    );
    assert_eq!(repos["elements"][1]["repositioned"], true);
}

#[test]
fn assembly_wave2_derive_substitute_mirror_into_part_and_assembly_features() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ParityGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "ExtFeatures" }),
    );
    let occ = call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "Plate:1", "partNumber": "PL-1" }),
    )["occurrence"]["id"]
        .as_u64()
        .unwrap();

    let flex = call(
        &host,
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
        json!({
            "occurrence": occ,
            "child": "SubPart:1",
            "transform": [1.0,0.0,0.0,5.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0]
        }),
    );
    assert_eq!(flex["occurrence"]["flexible"], true);

    let mirrored = call(
        &host,
        METHOD_ASSEMBLY_MIRROR_INTO_PART,
        json!({ "sources": [occ], "origin": [0.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0] }),
    );
    assert_eq!(mirrored["created"].as_array().unwrap().len(), 1);

    let sub = call(
        &host,
        METHOD_ASSEMBLY_SUBSTITUTE,
        json!({ "sources": [occ], "document": 42, "name": "SubPlate:1", "transform": [0.0,0.0,0.0,0.0, 0.0,0.0,0.0,0.0, 0.0,0.0,0.0,0.0, 0.0,0.0,0.0,0.0] }),
    );
    assert_eq!(sub["occurrence"]["substitute"], true);

    let sw = call(
        &host,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        json!({ "source": 1, "minPartVolume": 10.0 }),
    );
    assert_eq!(sw["feature"]["kind"], "shrinkwrap");

    let drv = call(&host, METHOD_ASSEMBLY_DERIVE_CREATE, json!({ "source": 1 }));
    let did = drv["feature"]["id"].as_u64().unwrap();
    let status = call(&host, METHOD_ASSEMBLY_DERIVE_STATUS, json!({ "id": did }));
    assert_eq!(status["linked"], true);
    let updated = call(&host, METHOD_ASSEMBLY_DERIVE_UPDATE, json!({ "id": did }));
    assert_eq!(updated["outOfDate"], false);
    let broken = call(
        &host,
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
        json!({ "id": did }),
    );
    assert_eq!(broken["feature"]["id"], did);
    assert!(
        call_err(&host, METHOD_ASSEMBLY_DERIVE_UPDATE, json!({ "id": did })).contains("broken")
    );

    let f_box = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD,
        json!({ "toolMin": [0.0, 0.0, 0.0], "toolMax": [10.0, 10.0, 10.0], "operation": "cut" }),
    );
    let f_ext = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        json!({ "sketchIndex": 0, "profileIndex": 0, "distance": 12.0, "operation": "cut" }),
    );
    let fid = f_ext["feature"]["id"].as_u64().unwrap();
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        json!({ "sketchIndex": 0, "profileIndex": 0, "origin": [0.0,0.0,0.0], "axis": [0.0,0.0,1.0], "angle": 180.0, "operation": "cut" }),
    );
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        json!({ "sketchIndex": 0, "profileIndex": 0, "path": [[0.0,0.0,0.0],[0.0,0.0,20.0]], "operation": "cut" }),
    );
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
        json!({ "center": [5.0,5.0,0.0], "axis": [0.0,0.0,1.0], "diameter": 4.0, "depth": 10.0 }),
    );
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        json!({ "edges": [{ "occurrence": occ, "edge": "e1" }], "radius": 2.0 }),
    );
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        json!({ "edges": [{ "occurrence": occ, "edge": "e1" }], "distance": 1.5 }),
    );
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
        json!({ "faces": [{ "occurrence": occ, "face": "f1" }], "translation": [1.0, 0.0, 0.0] }),
    );
    call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
        json!({ "source": occ, "operation": "cut" }),
    );
    assert!(f_box["feature"]["id"].as_u64().unwrap() > 0);

    let edited = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_EDIT,
        json!({ "id": fid, "scalars": [{ "index": 0, "value": "25.0" }] }),
    );
    assert_eq!(edited["feature"]["scalars"][0]["value"], 25.0);

    let parts = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
        json!({ "id": fid, "participants": [occ] }),
    );
    assert_eq!(parts["feature"]["participants"], json!([occ]));

    let paths = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
        json!({ "id": fid, "paths": [["Sub:1", "Plate:1"]] }),
    );
    assert_eq!(paths["feature"]["participantPaths"][0][0], "Sub:1");

    let supp = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
        json!({ "ids": [fid], "suppressed": true }),
    );
    assert_eq!(supp["features"][1]["suppressed"], true);

    let eof0 = call(&host, METHOD_ASSEMBLY_GET_END_OF_FEATURES, json!({}));
    assert_eq!(eof0["rolledBack"], false);
    let rolled = call(
        &host,
        METHOD_ASSEMBLY_SET_END_OF_FEATURES,
        json!({ "position": 2 }),
    );
    assert_eq!(rolled["endOfFeatures"], 2);
    assert_eq!(rolled["rolledBack"], true);

    let listed = call(&host, METHOD_ASSEMBLY_FEATURES_LIST, json!({}));
    assert_eq!(listed["features"].as_array().unwrap().len(), 9);
}

#[test]
fn assembly_wave2_multi_doc_derive_out_of_date_and_strict_validation() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ParityGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let src_id = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "SourceAsm" }),
    )["id"]
        .as_u64()
        .unwrap();
    let dst_id = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "TargetAsm" }),
    )["id"]
        .as_u64()
        .unwrap();

    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": dst_id }));
    let drv = call(
        &host,
        METHOD_ASSEMBLY_DERIVE_CREATE,
        json!({ "source": src_id }),
    );
    let did = drv["feature"]["id"].as_u64().unwrap();
    let fresh = call(&host, METHOD_ASSEMBLY_DERIVE_STATUS, json!({ "id": did }));
    assert_eq!(fresh["outOfDate"], false);

    // Mutate source assembly -> deriveStatus in target assembly must flip outOfDate = true!
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": src_id }));
    call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "AddedLater:1", "partNumber": "AL-1" }),
    );
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": dst_id }));
    let stale = call(&host, METHOD_ASSEMBLY_DERIVE_STATUS, json!({ "id": did }));
    assert_eq!(stale["outOfDate"], true);
    let synced = call(&host, METHOD_ASSEMBLY_DERIVE_UPDATE, json!({ "id": did }));
    assert_eq!(synced["outOfDate"], false);

    // Invalid shrinkwrap styles and invalid assembly feature operations/angles/scalar indexes fail closed.
    assert!(
        call_err(
            &host,
            METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
            json!({ "source": src_id, "removeStyle": 99 }),
        )
        .contains("99")
    );
    assert!(
        call_err(
            &host,
            METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
            json!({ "source": src_id, "envelopeStyle": 77 }),
        )
        .contains("77")
    );
    assert!(
        call_err(
            &host,
            METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
            json!({ "sketchIndex": 0, "profileIndex": 0, "distance": 10.0, "operation": "bogusOp" }),
        )
        .contains("bogusOp")
    );
    assert!(
        call_err(
            &host,
            METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
            json!({ "sketchIndex": 0, "profileIndex": 0, "origin": [0.0,0.0,0.0], "axis": [0.0,0.0,1.0], "angle": 720.0, "operation": "cut" }),
        )
        .contains("720")
    );
    let valid_ext = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        json!({ "sketchIndex": 0, "profileIndex": 0, "distance": 10.0, "operation": "cut" }),
    )["feature"]["id"]
        .as_u64()
        .unwrap();
    assert!(
        call_err(
            &host,
            METHOD_ASSEMBLY_FEATURES_EDIT,
            json!({ "id": valid_ext, "scalars": [{ "index": 5, "value": "12.0" }] }),
        )
        .contains("5")
    );
}
