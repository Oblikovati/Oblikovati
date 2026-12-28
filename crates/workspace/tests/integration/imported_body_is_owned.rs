// SPDX-License-Identifier: GPL-2.0-only
//! A part owns the bodies that it imports, thus the source file can go away (#4417, #4377).

use crate::{
    document_import_host::{export_block, scratch_file},
    host_caller::{call, call_err},
    part_harness::{TestPart, part_beside_file},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

const SAVED: &str = "imported.opd";
static NEXT_SCRATCH_ID: AtomicU64 = AtomicU64::new(1);

/// A part with an imported block, and the path where its file was before the deletion.
fn part_without_its_source(format: &str) -> (TestPart, PathBuf) {
    let seq = NEXT_SCRATCH_ID.fetch_add(1, Ordering::Relaxed);
    let path = scratch_file(&format!("owned_{seq}.{format}"));
    export_block(&path, format);
    let mut part = part_beside_file(&path, std::fs::read(&path).unwrap());
    let args = json!({"path": path, "format": format});
    call(&part.host(), METHOD_DOCUMENTS_IMPORT, args);
    std::fs::remove_file(&path).unwrap();
    (part, path)
}

fn save_and_open_again(part: &mut TestPart) {
    let host = part.host();
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": SAVED}),
    );
    call(&host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": SAVED}),
    );
}

fn bodies(part: &mut TestPart) -> Value {
    call(&part.host(), METHOD_BODY_LIST, json!({}))["bodies"].clone()
}

fn width(part: &mut TestPart) -> f64 {
    let args = json!({"bodyIndex": 0, "precise": true});
    let range = call(&part.host(), METHOD_BODY_RANGE_BOX, args);
    let at = |end: &str| range[end][0].as_f64().unwrap_or_else(|| panic!("{range}"));
    at("max") - at("min")
}

fn import_id(part: &mut TestPart) -> Value {
    call(&part.host(), METHOD_MODEL_TREE, json!({}))["features"][0]["id"].clone()
}

#[test]
fn a_reopened_part_has_its_bodies_without_the_source_file() {
    for format in ["step", "stl"] {
        let (mut part, _) = part_without_its_source(format);
        let before = bodies(&mut part);
        assert_eq!(before.as_array().map_or(0, Vec::len), 1, "{format}");
        save_and_open_again(&mut part);
        assert_eq!(bodies(&mut part), before, "{format}");
    }
}

#[test]
fn an_edit_of_the_scale_does_not_need_the_source_file() {
    for format in ["step", "stl"] {
        let (mut part, _) = part_without_its_source(format);
        let before = width(&mut part);
        let id = import_id(&mut part);
        let twice = json!({"id": id, "args": {"unitScale": 0.2}});
        call(&part.host(), METHOD_FEATURES_EDIT, twice);
        let after = width(&mut part);
        assert!((after - 2.0 * before).abs() < 1e-6, "{before} -> {after}");
    }
}

#[test]
fn an_edit_that_names_a_missing_file_is_refused_and_keeps_the_body() {
    let (mut part, path) = part_without_its_source("step");
    let before = bodies(&mut part);
    let id = import_id(&mut part);
    let again = json!({"id": id, "args": {"sourcePath": path}});
    let error = call_err(&part.host(), METHOD_FEATURES_EDIT, again);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .expect("temp file name");
    assert!(error.contains(file_name), "{error}");
    assert_eq!(bodies(&mut part), before);
}
