// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    MemoryDocumentFiles, Workspace,
    wave4_edit_commit_tests::{EditGuids, call_part},
};
use serde_json::{Value, json};

const KINDS: [&str; 4] = ["part", "assembly", "drawing", "presentation"];

fn names(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut EditGuids) -> Vec<String> {
    let listed = call_part(ws, guids, METHOD_VIEWS_LIST_NAMED, json!({}));
    let rows = listed["views"].as_array().cloned().unwrap_or_default();
    let name = |row: &Value| row["name"].as_str().unwrap().to_owned();
    rows.iter().map(name).collect()
}

/// A camera was only in the session: undo did not know it, and the file did not have it (#4405).
#[test]
fn a_camera_is_one_undo_step_and_stays_in_the_file_of_each_kind_of_document() {
    for kind in KINDS {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = EditGuids::default();
        let mut call = |ws: &mut _, method, args| call_part(ws, &mut guids, method, args);
        call(
            &mut ws,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": kind, "name": "P"}),
        );
        call(
            &mut ws,
            METHOD_VIEWS_CAPTURE_NAMED,
            json!({"name": "Camera#1"}),
        );
        call(&mut ws, METHOD_TRANSACTION_UNDO, json!({}));
        assert!(ws.camera_names().is_empty(), "{kind}");
        call(&mut ws, METHOD_TRANSACTION_REDO, json!({}));
        assert_eq!(ws.camera_names(), ["Camera#1"], "{kind}");
        let id = ws.active_document_id().unwrap();
        ws.save_document_as(id, std::path::Path::new("/cameras.obk"), "1", &mut guids)
            .unwrap();
        ws.close_document(id, true).unwrap();
        ws.open_document(std::path::Path::new("/cameras.obk"), "1", &mut guids)
            .unwrap();
        assert_eq!(names(&mut ws, &mut guids), ["Camera#1"], "{kind}");
    }
}

#[test]
fn a_deleted_camera_comes_back_with_undo_and_an_unknown_one_is_an_error() {
    let (mut ws, mut guids) = crate::wave4_edit_commit_tests::new_part_ws("P");
    let camera = json!({"name": "Camera#1"});
    let methods = [METHOD_VIEWS_CAPTURE_NAMED, METHOD_VIEWS_DELETE_NAMED];
    for method in methods {
        call_part(&mut ws, &mut guids, method, camera.clone());
    }
    assert!(names(&mut ws, &mut guids).is_empty());
    call_part(&mut ws, &mut guids, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(names(&mut ws, &mut guids), ["Camera#1"]);
    let unknown = serde_json::to_vec(&json!({"name": "X"})).unwrap();
    let cause = delete(&mut ws.state, &unknown).unwrap_err();
    assert!(cause.0.contains("\"X\""), "{cause:?}");
}
