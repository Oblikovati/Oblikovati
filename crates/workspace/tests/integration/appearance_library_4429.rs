// SPDX-License-Identifier: GPL-2.0-only
//! Appearances move between the libraries and the document, and a project keeps its own (#4429).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::create_block_part,
};
use oblikovati_api::wire::{
    METHOD_APPEARANCES_CREATE, METHOD_BODY_LIST, METHOD_MATERIALS_CREATE,
    METHOD_MODEL_ASSIGN_APPEARANCE,
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::path::Path;

type Files = Workspace<MemoryDocumentFiles>;

const PROJECT: &str = "/work/acme/gear.opj";

struct OneGuid;

impl GuidSource for OneGuid {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        Ok("aaaa4429-0000-4000-8000-000000000077".parse().unwrap())
    }
}

fn ask(ws: &mut Files, method: &str, args: Value) -> Value {
    let mut guids = OneGuid;
    call(&WorkspaceHost::new(ws, &mut guids, "0.170.0"), method, args)
}

/// A part with one block, whose project has a folder for its design data.
fn block() -> Files {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let text = "schemaVersion: 1\nname: Gear\ndesignData: design\n";
    let files = ws.files_mut();
    files.insert(PROJECT, text.into()).unwrap();
    ws.load_project_file(Path::new(PROJECT)).unwrap();
    assert!(ws.project().design_data().is_some());
    let mut guids = OneGuid;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    create_block_part(&host, "Block", None);
    ws
}

fn ids(ws: &Files) -> Vec<String> {
    let rows = ws.document_appearances().unwrap();
    rows.into_iter().map(|row| row.id).collect()
}

fn has_project_look(ws: &Files, id: &str) -> bool {
    let library = &ws.preferences().project_assets;
    library.appearances().get(id).is_some()
}

#[test]
fn an_unused_appearance_goes_away_and_undo_brings_it_back() {
    let mut ws = block();
    let steel = ws.library_appearances()[0].id.clone();
    ws.add_library_appearance(&steel).unwrap();
    assert_eq!(ids(&ws), std::slice::from_ref(&steel));
    assert!(ws.add_library_appearance(&steel).is_err(), "it is there");
    ws.open_appearance_edit(&steel).unwrap();
    ws.delete_appearance(&steel).unwrap();
    assert!(ids(&ws).is_empty() && ws.appearance_edit().is_none());
    let document = ws.active_document_id().unwrap();
    ws.undo(document).unwrap();
    assert_eq!(ids(&ws), [steel]);
    assert!(ws.delete_appearance("no-such").is_err());
    assert!(ws.add_library_appearance("no-such").is_err());
}

#[test]
fn an_appearance_in_use_stays_and_the_refusal_names_its_users() {
    let mut ws = block();
    let id = ws.create_appearance("Metal").unwrap();
    let body = ask(&mut ws, METHOD_BODY_LIST, json!({}))["bodies"][0].clone();
    for (scope, key) in [("part", json!("")), ("body", body["key"].clone())] {
        let args = json!({"scope": scope, "key": key, "appearanceId": id});
        ask(&mut ws, METHOD_MODEL_ASSIGN_APPEARANCE, args);
    }
    let refusal = ws.delete_appearance(&id).unwrap_err();
    let name = body["name"].as_str().unwrap();
    let expected = format!("Default Metal is in use by Block, {name}");
    assert_eq!(refusal, expected);
    assert_eq!(ids(&ws), [id]);
}

#[test]
fn the_library_of_the_project_is_on_disk_after_each_change() {
    let mut ws = block();
    let own = ws.create_appearance("Metal").unwrap();
    ws.add_appearance_to_project(&own).unwrap();
    assert!(ws.add_appearance_to_project(&own).is_err(), "it is there");
    let look = ws.library_appearances().pop().unwrap().id;
    let look = json!({"baseId": look, "name": "Shop Paint"});
    ask(&mut ws, METHOD_APPEARANCES_CREATE, look);
    let base = ws.preferences().builtin_assets.materials();
    let base = base.ordered().next().unwrap().info().id;
    let brass = json!({"baseId": base, "name": "Shop Brass"});
    ask(&mut ws, METHOD_MATERIALS_CREATE, brass);
    ws.load_project_file(Path::new(PROJECT)).unwrap();
    assert!(has_project_look(&ws, &own) && has_project_look(&ws, "shop-paint"));
    let materials = ws.preferences().project_assets.materials();
    assert!(materials.get("shop-brass").is_some());
}

#[test]
fn a_library_that_changed_on_disk_refuses_the_change_and_keeps_the_last_one() {
    let mut ws = block();
    let look = ws.library_appearances()[0].id.clone();
    let folder = ws.project().design_data().unwrap().to_owned();
    let other = "appearances:\n  - id: other\n    displayName: Other\n";
    let file = folder.join("appearances.yaml");
    ws.files_mut().insert(&file, other.into()).unwrap();
    let mut guids = OneGuid;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let args = json!({"baseId": look, "name": "Mine"});
    let cause = call_err(&host, METHOD_APPEARANCES_CREATE, args);
    assert!(cause.contains("changed on disk"), "{cause}");
    assert!(!has_project_look(&ws, "mine"));
}

#[test]
fn a_project_without_design_data_refuses_an_appearance() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = OneGuid;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    create_block_part(&host, "Block", None);
    let id = ws.create_appearance("Metal").unwrap();
    let cause = ws.add_appearance_to_project(&id).unwrap_err();
    assert!(cause.contains("design data"), "{cause}");
}
