// SPDX-License-Identifier: GPL-2.0-only
//! A damaged value of an old file does not stop its opening, and the user gets a warning (#4405).

use crate::{
    host_caller::{call, kept_path},
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const PATH: &str = "/work/damaged.opd";
const DAMAGED: &str = "[{broken";

fn old_text(part: &mut TestPart) -> Value {
    let id = part.document().raw();
    let listed = call(
        &part.host(),
        METHOD_ATTRIBUTES_LIST,
        json!({"document": id}),
    );
    let rows = listed["attributes"].as_array().cloned().unwrap_or_default();
    let found = rows
        .into_iter()
        .find(|row| row["set"] == "oblikovati.layers");
    found.map_or(Value::Null, |row| row["value"]["value"].clone())
}

fn save_and_reopen(part: &mut TestPart) {
    let id = part.document().raw();
    let path = kept_path(PATH);
    let save = json!({"document": id, "newFullDocumentName": path});
    call(&part.host(), METHOD_DOCUMENTS_SAVE_AS, save);
    call(
        &part.host(),
        METHOD_DOCUMENTS_CLOSE,
        json!({"id": id, "force": true}),
    );
    let open = json!({"fullDocumentName": path, "visible": true});
    call(&part.host(), METHOD_DOCUMENTS_OPEN, open);
}

fn opened_damaged() -> TestPart {
    let mut part = part_mm();
    let args = json!({
        "document": part.document().raw(), "set": "oblikovati.layers", "name": "folders",
        "value": {"type": "string", "value": DAMAGED},
    });
    call(&part.host(), METHOD_ATTRIBUTES_SET, args);
    save_and_reopen(&mut part);
    part
}

fn folder_count(part: &mut TestPart) -> usize {
    let listed = call(&part.host(), METHOD_COLLECTION_FOLDERS_LIST, json!({}));
    listed["folders"].as_array().map_or(0, Vec::len)
}

#[test]
fn a_damaged_value_gives_a_warning_and_its_text_stays_in_the_file() {
    let mut part = opened_damaged();
    for _ in 0..2 {
        assert_eq!(folder_count(&mut part), 0);
        assert_eq!(old_text(&mut part), DAMAGED);
        let warnings = part.workspace.take_file_warnings();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        for expected in [&kept_path(PATH), "layer folders", DAMAGED, "line 1"] {
            assert!(warnings[0].contains(expected), "{}", warnings[0]);
        }
        save_and_reopen(&mut part);
    }
    let logged = call(&part.host(), METHOD_ERRORS_LIST, json!({}));
    let section = &logged["root"]["sections"][0];
    assert_eq!(section["title"], kept_path(PATH));
    assert_eq!(section["messages"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_change_takes_the_damaged_text_away_and_an_undo_gives_it_back() {
    let mut part = opened_damaged();
    let folder = json!({"name": "Roof", "members": []});
    call(&part.host(), METHOD_COLLECTION_FOLDERS_CREATE, folder);
    assert_eq!(old_text(&mut part), Value::Null);
    let id = part.document();
    part.workspace.undo(id).expect("undo");
    assert_eq!(old_text(&mut part), DAMAGED);
    part.workspace.redo(id).expect("redo");
    part.workspace.take_file_warnings();
    save_and_reopen(&mut part);
    assert_eq!(folder_count(&mut part), 1);
    assert!(part.workspace.take_file_warnings().is_empty());
}
