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
