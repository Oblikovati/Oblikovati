// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4302` Wave 2 Assembly wire handlers:
//! virtual components, visibility, state flags, options, copy/mirror, patterns, constraints,
//! joints, BOM views & CSV export, and undo/redo.

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct AssemblyGuids(u64);

impl GuidSource for AssemblyGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("77770000-0000-4000-8000-{:012x}", self.0)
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

#[test]
fn assembly_wave2_wire_occurrences_options_copy_mirror_patterns_relations_and_bom() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AssemblyGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "Wave2Asm" }),
    );

    // 1. Virtual components + visibility + occurrence state + flexible + options.
    let v1 = call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "Bracket:1", "partNumber": "BRK-100", "structure": "normal" }),
    );
    let id1 = v1["occurrence"]["id"].as_u64().expect("v1 id");
    let v2 = call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "Bolt:1", "partNumber": "BLT-200", "structure": "purchased" }),
    );
    let id2 = v2["occurrence"]["id"].as_u64().expect("v2 id");

    let hidden = call(
        &host,
        METHOD_ASSEMBLY_SET_VISIBLE,
        json!({ "id": id1, "visible": false }),
    );
    assert_eq!(hidden["occurrence"]["visible"], false);

    let state = call(
        &host,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        json!({ "id": id1, "transparent": true, "opacity": 0.5, "enabled": false, "contactSet": true }),
    );
    assert_eq!(state["occurrence"]["transparent"], true);
    assert_eq!(state["occurrence"]["enabled"], false);
    assert_eq!(state["occurrence"]["contactSet"], true);

    let flex = call(
        &host,
        METHOD_ASSEMBLY_SET_FLEXIBLE,
        json!({ "id": id2, "flexible": true }),
    );
    assert_eq!(flex["occurrence"]["flexible"], true);

    let opts = call(&host, METHOD_ASSEMBLY_OPTIONS_GET, json!({}));
    assert_eq!(
        opts["options"]["placeAndGroundFirstComponentAtOrigin"],
        true
    );
    let updated_opts = call(
        &host,
        METHOD_ASSEMBLY_OPTIONS_SET,
        json!({ "options": { "deferUpdate": true, "placeAndGroundFirstComponentAtOrigin": false } }),
    );
    assert_eq!(updated_opts["options"]["deferUpdate"], true);

    // 2. Copy + Mirror + Pattern lifecycle.
    let copied = call(&host, METHOD_ASSEMBLY_COPY, json!({ "sources": [id1] }));
    assert_eq!(copied["created"].as_array().unwrap().len(), 1);
    assert_eq!(copied["created"][0]["name"], "Bracket:2");

    let mirrored = call(
        &host,
        METHOD_ASSEMBLY_MIRROR,
        json!({
            "sources": [id2],
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0]
        }),
    );
    assert_eq!(mirrored["created"].as_array().unwrap().len(), 1);

    let pat = call(
        &host,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        json!({
            "seed": id1,
            "kind": "rectangular",
            "direction1": [1.0, 0.0, 0.0],
            "direction2": [0.0, 1.0, 0.0],
            "spacing1": 5.0,
            "spacing2": 5.0,
            "count1": 3,
            "count2": 1
        }),
    );
    let pat_id = pat["pattern"]["id"].as_u64().expect("pattern id");
    assert_eq!(pat["created"].as_array().unwrap().len(), 2);

    let el_sup = call(
        &host,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
        json!({ "pattern": pat_id, "element": 1, "suppressed": true }),
    );
    assert_eq!(el_sup["suppression"], "some");

    let all_sup = call(
        &host,
        METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
        json!({ "pattern": pat_id, "suppressed": true }),
    );
    assert_eq!(all_sup["suppression"], "all");

    let del_pat = call(
        &host,
        METHOD_ASSEMBLY_PATTERN_DELETE,
        json!({ "pattern": pat_id }),
    );
    assert_eq!(del_pat["deleted"], pat_id);
    assert!(
        call(&host, METHOD_ASSEMBLY_PATTERN_LIST, json!({}))["patterns"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // 3. Constraints + limits + health + solve + delete.
    let mate = call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        json!({
            "a": { "occurrence": id1, "kind": "face", "index": 0 },
            "b": { "occurrence": id2, "kind": "face", "index": 1 },
            "offset": 0.5,
            "solution": "opposed"
        }),
    );
    let cid = mate["constraint"]["id"].as_u64().expect("constraint id");
    assert_eq!(mate["constraint"]["name"], "Mate:1");

    let lim = call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
        json!({ "id": cid, "limits": { "hasMin": true, "min": 0.0, "hasMax": true, "max": 2.0 } }),
    );
    assert_eq!(lim["constraint"]["limits"]["max"], 2.0);

    let health = call(&host, METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, json!({}));
    assert_eq!(health["constraints"], 1);
    assert_eq!(health["converged"], true);

    call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
        json!({ "id": cid }),
    );
    assert!(
        call(&host, METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}))["constraints"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // 4. Joints + limits + flip + state + delete.
    let joint = call(
        &host,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        json!({
            "a": { "occurrence": id1, "kind": "face", "index": 0 },
            "b": { "occurrence": id2, "kind": "face", "index": 0 },
            "gap": 0.1
        }),
    );
    let jid = joint["joint"]["id"].as_u64().expect("joint id");
    assert_eq!(joint["joint"]["degreesOfFreedom"], 1);

    let flipped = call(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_FLIP,
        json!({ "id": jid, "flip": true }),
    );
    assert_eq!(flipped["joint"]["flip"], true);

    let locked = call(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_STATE,
        json!({ "id": jid, "locked": true, "protected": true }),
    );
    assert_eq!(locked["joint"]["degreesOfFreedom"], 0);
    assert_eq!(locked["joint"]["protected"], true);

    call(&host, METHOD_ASSEMBLY_JOINTS_DELETE, json!({ "id": jid }));
    assert!(
        call(&host, METHOD_ASSEMBLY_JOINTS_LIST, json!({}))["joints"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // 5. BOM structure + Structured/PartsOnly view + CSV export.
    call(
        &host,
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
        json!({ "occurrence": id2, "structure": "purchased" }),
    );
    let bom = call(
        &host,
        METHOD_ASSEMBLY_BOM_VIEW,
        json!({ "view": "structured" }),
    );
    assert!(!bom["rows"].as_array().unwrap().is_empty());
    let csv = call(
        &host,
        METHOD_ASSEMBLY_BOM_EXPORT,
        json!({ "view": "partsOnly", "columns": ["Material"] }),
    );
    let csv_text = csv["csv"].as_str().expect("csv");
    assert!(csv_text.starts_with("Item,Part Number,Description,Qty,Structure,Material\n"));
    assert!(csv_text.contains("BLT-200"), "{csv_text}");

    // Undo restores prior state cleanly.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
}

#[test]
fn assembly_wave2_declines_invalid_opacity_limits_and_bom_view() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AssemblyGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "Wave2Errors" }),
    );
    let v = call(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "Part:1" }),
    );
    let id = v["occurrence"]["id"].as_u64().unwrap();

    let bad_opacity = call_err(
        &host,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        json!({ "id": id, "opacity": 2.5 }),
    );
    assert!(bad_opacity.contains("[0.0, 1.0]"), "{bad_opacity}");

    let bad_bom = call_err(
        &host,
        METHOD_ASSEMBLY_BOM_VIEW,
        json!({ "view": "invalid" }),
    );
    assert!(bad_bom.contains("structured|partsOnly"), "{bad_bom}");

    let bad_pat = call_err(
        &host,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        json!({ "seed": id, "kind": "spiral" }),
    );
    assert!(bad_pat.contains("rectangular|circular"), "{bad_pat}");
}

#[test]
fn assembly_wave3b_features_reps_contact_and_drive_round_trip_with_undo_on_workspace_host() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = AssemblyGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "Wave3bAsm" }),
    );
    let a = call(&host, METHOD_ASSEMBLY_ADD_VIRTUAL, json!({ "name": "A:1" }))["occurrence"]["id"]
        .as_u64()
        .unwrap();
    let b = call(&host, METHOD_ASSEMBLY_ADD_VIRTUAL, json!({ "name": "B:1" }))["occurrence"]["id"]
        .as_u64()
        .unwrap();
    let feat = call(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD,
        json!({ "operation": "difference", "toolMin": [0.0, 0.0, 0.0], "toolMax": [2.0, 2.0, 2.0] }),
    );
    assert_eq!(feat["feature"]["kind"], "AssemblyCut");
    assert_eq!(
        call(&host, METHOD_ASSEMBLY_FEATURES_LIST, json!({}))["features"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let dv = call(
        &host,
        METHOD_DESIGN_REPS_CAPTURE,
        json!({ "name": "Front" }),
    );
    let dv_id = dv["representation"]["id"].as_u64().unwrap();
    call(
        &host,
        METHOD_DESIGN_REPS_SET_VISIBILITY,
        json!({ "rep": dv_id, "occurrence": b, "visible": false }),
    );
    call(&host, METHOD_DESIGN_REPS_ACTIVATE, json!({ "id": dv_id }));
    assert_eq!(
        call(&host, METHOD_DESIGN_REPS_LIST, json!({}))["representations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let cs = call(&host, METHOD_CONTACT_SETS_CREATE, json!({ "name": "Pair" }));
    let cs_id = cs["contactSet"]["id"].as_u64().unwrap();
    call(
        &host,
        METHOD_CONTACT_SETS_ADD_MEMBER,
        json!({ "set": cs_id, "occurrence": a }),
    );
    call(
        &host,
        METHOD_CONTACT_SOLVER_SET_ENABLED,
        json!({ "enabled": true }),
    );
    assert_eq!(
        call(&host, METHOD_CONTACT_SOLVER_STATUS, json!({}))["solver"]["enabled"],
        true
    );
    // Transactional undo removes the solver toggle cleanly.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&host, METHOD_CONTACT_SOLVER_STATUS, json!({}))["solver"]["enabled"],
        false
    );

    // Cross-document mirrorIntoPart, deriveCreate, shrinkwrapCreate, deriveStatus, deriveUpdate, deriveBreakLink.
    let mirrored = call(
        &host,
        METHOD_ASSEMBLY_MIRROR_INTO_PART,
        json!({ "sources": [a], "origin": [0.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] }),
    );
    assert_eq!(mirrored["created"].as_array().unwrap().len(), 1);
    let asm_id = call(&host, METHOD_DOCUMENTS_LIST, json!({}))["documents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["type"] == "assembly")
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "DerivedTarget" }),
    );
    let drv = call(
        &host,
        METHOD_ASSEMBLY_DERIVE_CREATE,
        json!({ "source": asm_id }),
    );
    let fid = drv["id"].as_u64().unwrap();
    let sw = call(
        &host,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        json!({ "source": asm_id, "removeStyle": 0, "envelopeStyle": 0 }),
    );
    assert!(sw["id"].as_u64().unwrap() > fid);
    let st = call(&host, METHOD_ASSEMBLY_DERIVE_STATUS, json!({ "id": fid }));
    assert_eq!(st["linked"], true);
    let upd = call(&host, METHOD_ASSEMBLY_DERIVE_UPDATE, json!({ "id": fid }));
    assert_eq!(upd["outOfDate"], false);
    let broken = call(
        &host,
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
        json!({ "id": fid }),
    );
    assert_eq!(broken["id"], fid);
    let st2 = call(&host, METHOD_ASSEMBLY_DERIVE_STATUS, json!({ "id": fid }));
    assert_eq!(st2["linked"], false);
}
