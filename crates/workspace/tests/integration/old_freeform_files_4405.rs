// SPDX-License-Identifier: GPL-2.0-only
//! A file with a form from before the smooth shape tells the user about it one time (#4405).

use crate::{
    host_caller::{call, kept_path},
    part_harness::{TestPart, part_beside_file},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};
use std::path::Path;

const PLANE: &[u8] =
    include_bytes!("../../../../test-utilities/fixtures/old-freeform/edited-plane-delete-face.opd");
const PATH: &str = "/work/old-plane.opd";

/// The old file is open beside the empty part of the harness.
fn opened_old_plane() -> TestPart {
    let path = kept_path(PATH);
    let mut part = part_beside_file(Path::new(&path), PLANE.to_vec());
    open(&mut part);
    part
}

fn open(part: &mut TestPart) {
    let open = json!({"fullDocumentName": kept_path(PATH), "visible": true});
    call(&part.host(), METHOD_DOCUMENTS_OPEN, open);
}

fn logged_sections(part: &mut TestPart) -> Vec<Value> {
    let logged = call(&part.host(), METHOD_ERRORS_LIST, json!({}));
    let sections = logged["root"]["sections"].as_array();
    sections.cloned().unwrap_or_default()
}

/// Save the active document in its file, close it, and open the file again.
fn save_and_reopen(part: &mut TestPart) {
    let id = part.document().raw();
    call(&part.host(), METHOD_DOCUMENTS_SAVE, json!({"document": id}));
    let close = json!({"id": id, "force": true});
    call(&part.host(), METHOD_DOCUMENTS_CLOSE, close);
    open(part);
}

#[test]
fn an_old_form_gives_one_warning_below_the_name_of_its_file() {
    let mut part = opened_old_plane();
    let sections = logged_sections(&mut part);
    assert_eq!(sections.len(), 1, "{sections:?}");
    assert_eq!(sections[0]["title"], kept_path(PATH));
    let messages = sections[0]["messages"].as_array().expect("messages");
    assert_eq!(messages.len(), 1, "{messages:?}");
    let text = messages[0]["text"].as_str().expect("text");
    for part_of_text in [
        "The freeform shape ",
        "different now",
        "lose their references",
    ] {
        assert!(text.contains(part_of_text), "{text}");
    }
    let shown = format!("{}: {text}", kept_path(PATH));
    assert_eq!(part.workspace.take_file_warnings(), [shown]);
    assert!(part.workspace.take_file_warnings().is_empty());
}

#[test]
fn an_add_in_that_has_an_open_section_does_not_get_the_warning() {
    let path = kept_path(PATH);
    let mut part = part_beside_file(Path::new(&path), PLANE.to_vec());
    let title = json!({"title": "Add-in work"});
    call(&part.host(), METHOD_ERRORS_BEGIN_SECTION, title);
    open(&mut part);
    let sections = logged_sections(&mut part);
    let titles: Vec<_> = sections.iter().map(|one| one["title"].clone()).collect();
    assert_eq!(titles, [json!("Add-in work"), json!(path)]);
    assert!(sections[0]["messages"].is_null(), "{sections:?}");
}

#[test]
fn after_a_save_the_warning_does_not_come_back() {
    let mut part = opened_old_plane();
    save_and_reopen(&mut part);
    assert_eq!(logged_sections(&mut part).len(), 1);
}

#[test]
fn the_face_of_the_old_shape_makes_delete_face_fail_with_its_cause() {
    let mut part = opened_old_plane();
    for _ in 0..2 {
        let tree = call(&part.host(), METHOD_MODEL_TREE, json!({})).to_string();
        assert_eq!(tree.matches("has a new shape").count(), 1, "{tree}");
        save_and_reopen(&mut part);
    }
}
