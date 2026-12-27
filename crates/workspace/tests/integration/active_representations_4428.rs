// SPDX-License-Identifier: GPL-2.0-only
//! An edit of the active representation of an assembly shows at once, and a design view refuses
//! what it cannot show (#4428).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceDisplaySnapshot, WorkspaceHost};
use serde_json::{Value, json};

/// Blocks of 2 cm at x = 0 and x = 4; the check gets the identity of the second.
fn on_two_blocks(check: impl FnOnce(&dyn Caller, u64)) -> WorkspaceDisplaySnapshot {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    place(&host, part, "Block:1", IDENTITY);
    let second = place(&host, part, "Block:2", at_x(4.0));
    check(&host, second);
    ws.active_display_snapshot().unwrap().unwrap()
}

fn activate(host: &dyn Caller, capture: &str, activate: &str) -> Value {
    let made = call(host, capture, json!({"name": ""}));
    let id = made["representation"]["id"].clone();
    call(host, activate, json!({"id": id}));
    id
}

fn row(host: &dyn Caller, id: u64) -> Value {
    let listed = call(host, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    let mut rows = listed["occurrences"].as_array().unwrap().iter();
    rows.find(|row| row["id"] == id).unwrap().clone()
}

#[test]
fn a_component_goes_away_when_the_active_design_view_hides_it() {
    let shown = on_two_blocks(|host, second| {
        let rep = activate(
            host,
            METHOD_DESIGN_REPS_CAPTURE,
            METHOD_DESIGN_REPS_ACTIVATE,
        );
        let hide = json!({"rep": rep, "occurrence": second, "visible": false});
        call(host, METHOD_DESIGN_REPS_SET_VISIBILITY, hide);
    });
    assert_eq!(shown.faces.len(), 1);
}

#[test]
fn a_component_goes_away_when_the_active_level_of_detail_suppresses_it() {
    let shown = on_two_blocks(|host, second| {
        let rep = activate(host, METHOD_LOD_REPS_CAPTURE, METHOD_LOD_REPS_ACTIVATE);
        let suppress = json!({"rep": rep, "occurrence": second, "suppressed": true});
        call(host, METHOD_LOD_REPS_SET_SUPPRESSED, suppress);
    });
    assert_eq!(shown.faces.len(), 1);
}

#[test]
fn an_override_of_the_active_position_moves_the_component() {
    on_two_blocks(|host, second| {
        let first =
            call(host, METHOD_ASSEMBLY_OCCURRENCES, json!({}))["occurrences"][0]["id"].clone();
        call(
            host,
            METHOD_ASSEMBLY_GROUND,
            json!({"id": first, "grounded": true}),
        );
        let side = |id: &Value| json!({"occurrence": id, "entity": "YZ Plane"});
        let offset = json!({"a": side(&first), "b": side(&json!(second)), "offset": 4.0});
        let made = call(host, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, offset);
        let relation = made["constraint"]["id"].clone();
        let x = |host| row(host, second)["transform"][3].as_f64().unwrap().abs();
        assert!((x(host) - 4.0).abs() < 1e-9, "{}", x(host));
        let rep = activate(
            host,
            METHOD_POSITIONAL_REPS_CAPTURE,
            METHOD_POSITIONAL_REPS_ACTIVATE,
        );
        let drive = json!({"rep": rep, "relationship": relation, "isJoint": false, "value": 9.0});
        call(host, METHOD_POSITIONAL_REPS_SET_OVERRIDE, drive);
        assert!((x(host) - 9.0).abs() < 1e-9, "{}", x(host));
    });
}

#[test]
fn the_assembly_keeps_a_copy_of_an_appearance_of_the_project() {
    let shown = on_two_blocks(|host, second| {
        let new = json!({"baseId": "default", "name": "Signal red"});
        let made = call(host, METHOD_APPEARANCES_CREATE, new);
        let id = made["id"].clone();
        let source = || {
            let found = call(host, METHOD_APPEARANCES_GET, json!({"id": id}));
            found["source"].as_str().unwrap().to_owned()
        };
        assert_eq!(source(), "project");
        let rep = activate(
            host,
            METHOD_DESIGN_REPS_CAPTURE,
            METHOD_DESIGN_REPS_ACTIVATE,
        );
        let paint = json!({"rep": rep, "occurrence": second, "appearanceId": id});
        call(host, METHOD_DESIGN_REPS_SET_APPEARANCE, paint);
        assert_eq!(source(), "document");
    });
    let painted: Vec<bool> = shown.faces.iter().map(|it| it.color.is_some()).collect();
    assert_eq!(painted, [false, true]);
}

#[test]
fn a_design_view_refuses_an_unknown_appearance_and_a_plane_without_a_normal() {
    on_two_blocks(|host, second| {
        let rep = activate(
            host,
            METHOD_DESIGN_REPS_CAPTURE,
            METHOD_DESIGN_REPS_ACTIVATE,
        );
        let paint = json!({"rep": rep, "occurrence": second, "appearanceId": "no-such-look"});
        let refusal = call_err(host, METHOD_DESIGN_REPS_SET_APPEARANCE, paint);
        assert!(refusal.contains("no-such-look"), "{refusal}");
        let plane = json!({"origin": [0, 0, 0], "normal": [0, 0, 0]});
        let section = json!({"rep": rep, "plane": plane});
        let refusal = call_err(host, METHOD_DESIGN_REPS_ADD_SECTION, section);
        assert!(refusal.contains("nonzero finite normal"), "{refusal}");
        let listed = call(host, METHOD_DESIGN_REPS_LIST, json!({}));
        let view = &listed["representations"][0];
        assert!(view.get("appearanceCount").is_none(), "{view}");
        assert!(view.get("sectionPlanes").is_none(), "{view}");
    });
}

#[test]
fn switching_positional_and_lod_reps_restores_flexibility_and_suppression() {
    let shown = on_two_blocks(|host, second| {
        let rigid = call(
            host,
            METHOD_POSITIONAL_REPS_CAPTURE,
            json!({"name": "Rigid"}),
        )["representation"]["id"]
            .clone();
        let flex = call(
            host,
            METHOD_POSITIONAL_REPS_CAPTURE,
            json!({"name": "Flex"}),
        )["representation"]["id"]
            .clone();
        let set_flex = json!({"rep": flex, "occurrence": second, "flexible": true});
        call(host, METHOD_POSITIONAL_REPS_SET_FLEXIBLE, set_flex);
        call(host, METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": flex}));
        assert_eq!(row(host, second)["flexible"], true);
        call(host, METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": rigid}));
        assert!(!row(host, second)["flexible"].as_bool().unwrap_or(false));

        let full =
            call(host, METHOD_LOD_REPS_CAPTURE, json!({"name": "Full"}))["representation"]["id"]
                .clone();
        let light = call(host, METHOD_LOD_REPS_CAPTURE, json!({"name": "Light"}))["representation"]
            ["id"]
            .clone();
        let hide = json!({"rep": light, "occurrence": second, "suppressed": true});
        call(host, METHOD_LOD_REPS_SET_SUPPRESSED, hide);
        call(host, METHOD_LOD_REPS_ACTIVATE, json!({"id": light}));
        assert_eq!(row(host, second)["suppressed"], true);
        call(host, METHOD_LOD_REPS_ACTIVATE, json!({"id": full}));
        assert!(!row(host, second)["suppressed"].as_bool().unwrap_or(false));
    });
    assert_eq!(shown.faces.len(), 2);
}
