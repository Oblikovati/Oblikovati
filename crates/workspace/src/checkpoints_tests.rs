// SPDX-License-Identifier: GPL-2.0-only
use crate::{MemoryDocumentFiles, Workspace, WorkspaceError};
use oblikovati_foundation::{DocumentId, DocumentKind, SystemGuidSource};
use std::path::Path;

const VERSION: &str = "0.171.0";

fn root() -> &'static Path {
    Path::new("/checkpoints")
}

fn workspace_with_part() -> (Workspace<MemoryDocumentFiles>, DocumentId) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let id = ws.create_document(DocumentKind::Part, "Hood", VERSION, &mut SystemGuidSource);
    (ws, id.unwrap())
}

fn names(ws: &mut Workspace<MemoryDocumentFiles>, id: DocumentId) -> Vec<String> {
    let found = ws.checkpoints(root(), id).unwrap();
    found.into_iter().map(|it| it.name).collect()
}

#[test]
fn the_limit_deletes_only_the_oldest_automatic_checkpoints() {
    let (mut ws, id) = workspace_with_part();
    let guids = &mut SystemGuidSource;
    ws.save_checkpoint(root(), (id, "Mine"), VERSION, guids)
        .unwrap();
    for _ in 0..11 {
        ws.save_automatic_checkpoint(root(), (id, 2), VERSION, guids)
            .unwrap();
    }
    // The tenth one comes after the ninth one, thus the order is not the order of the text.
    assert_eq!(names(&mut ws, id), ["Mine", "Hood_cp10", "Hood_cp11"]);
}

#[test]
fn a_checkpoint_name_is_a_new_file_name() {
    let (mut ws, id) = workspace_with_part();
    let guids = &mut SystemGuidSource;
    ws.save_checkpoint(root(), (id, "Mine"), VERSION, guids)
        .unwrap();
    for name in ["", "  ", "../Mine", "a/b", ".hidden", "Mine"] {
        let refusal = ws.save_checkpoint(root(), (id, name), VERSION, guids);
        assert!(
            matches!(refusal, Err(WorkspaceError::Invalid(_))),
            "{name:?}"
        );
    }
}

#[test]
fn an_opened_checkpoint_replaces_the_document_and_keeps_its_file() {
    let (mut ws, id) = workspace_with_part();
    let guids = &mut SystemGuidSource;
    let file = Path::new("/work/hood.opd");
    ws.save_document_as(id, file, VERSION, guids).unwrap();
    let saved = ws
        .save_checkpoint(root(), (id, "Start"), VERSION, guids)
        .unwrap();
    let guid = ws.documents()[&id].guid();
    let opened = ws.open_checkpoint(id, &saved.path).unwrap();
    assert!(!ws.documents().contains_key(&id));
    let document = &ws.documents()[&opened];
    assert!(document.path().unwrap().ends_with("hood.opd"));
    assert_eq!(document.guid(), guid);
    assert!(document.is_dirty(), "the file has another content");
    assert_eq!(names(&mut ws, opened), ["Start"]);
}

#[test]
fn a_damaged_checkpoint_keeps_the_document() {
    let (mut ws, id) = workspace_with_part();
    let bad = Path::new("/checkpoints/bad.opd");
    ws.files_mut().insert(bad, b"no document".to_vec()).unwrap();
    assert!(ws.open_checkpoint(id, bad).is_err());
    assert!(ws.documents().contains_key(&id));
}
