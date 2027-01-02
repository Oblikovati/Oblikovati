// SPDX-License-Identifier: GPL-2.0-only
//! Create, edit, copy and undo an appearance of the active document (#4429).

use oblikovati_command_core::SurfaceValue;
use oblikovati_foundation::{DocumentGuid, DocumentKind, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace};

/// One document for each name, thus the length of the name makes the identity unique.
struct NamedGuid(usize);

impl GuidSource for NamedGuid {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        let text = format!("aaaa4429-0000-4000-8000-{:012x}", self.0);
        Ok(text.parse().unwrap())
    }
}

fn create(ws: &mut Workspace<MemoryDocumentFiles>, kind: DocumentKind, name: &str) {
    let mut guids = NamedGuid(name.len());
    ws.create_document(kind, name, "0.170.0", &mut guids)
        .unwrap();
}

fn part() -> Workspace<MemoryDocumentFiles> {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    create(&mut ws, DocumentKind::Part, "Hull");
    ws
}

fn names(ws: &Workspace<MemoryDocumentFiles>) -> Vec<String> {
    let rows = ws.document_appearances().unwrap();
    rows.into_iter().map(|row| row.name).collect()
}

#[test]
fn a_new_appearance_is_one_undo_step() {
    let mut ws = part();
    ws.create_appearance("Ceramic").unwrap();
    ws.create_appearance("Ceramic").unwrap();
    assert_eq!(names(&ws), ["Default Ceramic", "Default Ceramic(1)"]);
    let id = ws.active_document_id().unwrap();
    ws.undo(id).unwrap();
    assert_eq!(names(&ws), ["Default Ceramic"]);
}

#[test]
fn only_apply_changes_the_document() {
    let mut ws = part();
    let id = ws.create_appearance("Generic").unwrap();
    ws.open_appearance_edit(&id).unwrap();
    let gloss = SurfaceValue::Number(17.0);
    let edit = ws.appearance_edit_mut().unwrap();
    edit.change(None, "glossiness", gloss).unwrap();
    let before = ws.active_document().unwrap().generation();
    assert!(ws.appearance_edit().unwrap().1.is_changed());
    ws.apply_appearance_edit().unwrap();
    assert!(!ws.appearance_edit().unwrap().1.is_changed());
    assert_ne!(ws.active_document().unwrap().generation(), before);
}

#[test]
fn an_edit_belongs_to_its_document() {
    let mut ws = part();
    let id = ws.create_appearance("Generic").unwrap();
    ws.open_appearance_edit(&id).unwrap();
    create(&mut ws, DocumentKind::Part, "Keel deck");
    assert!(ws.appearance_edit().is_none());
    assert!(ws.appearance_edit_mut().is_err());
}

#[test]
fn the_libraries_have_categories_and_a_drawing_has_no_appearances() {
    let mut ws = part();
    let library = ws.library_appearances();
    assert!(library.iter().any(|row| row.category != "Uncategorized"));
    assert!(library.iter().all(|row| !row.in_document));
    create(&mut ws, DocumentKind::Drawing, "Sheet");
    assert!(ws.create_appearance("Generic").is_err());
}

#[test]
fn clearing_body_appearance_restores_as_part_and_is_undoable() {
    use crate::{host_caller::call, mass_rollup_host::create_block_part};
    use oblikovati_api::wire::{METHOD_BODY_LIST, METHOD_MODEL_ASSIGN_APPEARANCE};
    use oblikovati_workspace::WorkspaceHost;
    use serde_json::json;

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let look = ws.library_appearances()[0].id.clone();
    let mut guids = NamedGuid(99);
    let key = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
        create_block_part(&host, "Block", None);
        let bodies = call(&host, METHOD_BODY_LIST, json!({}));
        let key = bodies["bodies"][0]["key"].as_str().unwrap().to_owned();
        call(
            &host,
            METHOD_MODEL_ASSIGN_APPEARANCE,
            json!({"scope": "body", "key": key, "appearanceId": look}),
        );
        key
    };
    let count = |ws: &Workspace<MemoryDocumentFiles>| {
        ws.active_document()
            .unwrap()
            .assets()
            .unwrap()
            .assignments
            .body_appearances()
            .count()
    };
    assert_eq!(count(&ws), 1);
    ws.clear_body_appearance(&key).unwrap();
    assert_eq!(count(&ws), 0);
    let doc_id = ws.active_document_id().unwrap();
    ws.undo(doc_id).unwrap();
    assert_eq!(count(&ws), 1);
    assert!(ws.clear_body_appearance("not-hex").is_err());
}

#[test]
fn a_merge_and_a_colored_appearance_are_one_undo_step_each() {
    let mut ws = part();
    let [red, green] = [("Red", [255, 0, 0]), ("Green", [0, 255, 0])]
        .map(|(name, color)| ws.create_colored_appearance(name, color).unwrap());
    let assets = ws.active_document().unwrap().assets().unwrap();
    let color = assets.appearances().get(&red).unwrap().info().base.color;
    assert_eq!([color.r, color.g, color.b], [1.0, 0.0, 0.0]);
    assert_eq!(ws.body_appearance_ids("00"), [None, None]);
    ws.open_appearance_edit(&green).unwrap();
    assert!(ws.merge_appearances(&red, &["missing".into()]).is_err());
    ws.merge_appearances(&red, &[green]).unwrap();
    assert_eq!(names(&ws), ["Red"]);
    assert!(ws.appearance_edit().is_none(), "its appearance is gone");
    let id = ws.active_document_id().unwrap();
    ws.undo(id).unwrap();
    assert_eq!(names(&ws), ["Red", "Green"]);
}
