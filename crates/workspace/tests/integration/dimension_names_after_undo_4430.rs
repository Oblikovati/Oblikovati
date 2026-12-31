// SPDX-License-Identifier: GPL-2.0-only
//! A new dimension does not get the name of an undone dimension: a formula or a note of the user
//! can still have that name (dimension-settings-18, #4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::Workspace;
use serde_json::json;

const PART: &str = "/parts/undone.opd";

/// Give `line` a dimension, and return the name of that dimension.
fn dimension_line(bench: &mut SketchBench, line: u64) -> String {
    let before = names(bench);
    let size = json!({"sketchIndex": bench.sketch, "kind": "distance",
        "entities": [line], "expression": "40 mm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, size);
    let mut added = names(bench);
    added.retain(|name| !before.contains(name));
    assert_eq!(added.len(), 1, "one new name after {before:?}: {added:?}");
    added.remove(0)
}

fn names(bench: &mut SketchBench) -> Vec<String> {
    let listed = bench.ok(METHOD_PARAMETERS_LIST, json!({}));
    let rows = listed["parameters"].as_array().cloned().unwrap_or_default();
    let name = |row: &serde_json::Value| row["name"].as_str().expect("name").to_owned();
    rows.iter().map(name).collect()
}

fn bench_with_line() -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0, 0], [4, 0]]}));
    (bench, line)
}

fn undo(bench: &mut SketchBench) {
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
}

/// Save the part, and open the file in a new workspace.
fn reopened(mut bench: SketchBench) -> SketchBench {
    let save = json!({"document": bench.document.raw(), "newFullDocumentName": PART});
    bench.ok(METHOD_DOCUMENTS_SAVE_AS, save);
    let files: MemoryDocumentFiles = bench.workspace.files().clone();
    bench.workspace = Workspace::new(files);
    bench.ok(METHOD_DOCUMENTS_OPEN, json!({"fullDocumentName": PART}));
    bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": bench.sketch}));
    bench
}

#[test]
fn the_dimension_after_an_undo_has_a_new_name() {
    let (mut bench, line) = bench_with_line();
    assert_eq!(dimension_line(&mut bench, line), "d0");
    undo(&mut bench);
    assert!(names(&mut bench).is_empty());
    assert_eq!(dimension_line(&mut bench, line), "d1");
}

#[test]
fn a_redo_gives_the_dimension_its_own_name_again() {
    let (mut bench, line) = bench_with_line();
    let other = bench.add("line", json!({"points": [[0, 2], [5, 2]]}));
    dimension_line(&mut bench, line);
    undo(&mut bench);
    bench.ok(METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(names(&mut bench), ["d0"]);
    assert_eq!(dimension_line(&mut bench, other), "d1");
}

#[test]
fn an_aborted_transaction_does_not_free_the_name() {
    let (mut bench, line) = bench_with_line();
    bench.ok(METHOD_TRANSACTION_BEGIN, json!({"name": "Try a size"}));
    assert_eq!(dimension_line(&mut bench, line), "d0");
    bench.ok(METHOD_TRANSACTION_ABORT, json!({}));
    assert!(names(&mut bench).is_empty());
    assert_eq!(dimension_line(&mut bench, line), "d1");
}

#[test]
fn a_saved_file_keeps_the_names_of_undone_dimensions() {
    let (mut bench, line) = bench_with_line();
    dimension_line(&mut bench, line);
    undo(&mut bench);
    let mut bench = reopened(bench);
    assert_eq!(dimension_line(&mut bench, line), "d1");
}

/// The marks of an undone sketch stay in the file, and the file opens again.
#[test]
fn the_undo_of_a_sketch_keeps_the_file_readable_and_a_redo_brings_its_names() {
    let mut bench = SketchBench::new();
    let first = bench.sketch;
    let created = bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    bench.sketch = created["sketchIndex"].as_i64().expect("sketch index");
    let line = bench.add("line", json!({"points": [[0, 0], [4, 0]]}));
    let name = dimension_line(&mut bench, line);
    (0..3).for_each(|_| undo(&mut bench));
    bench.sketch = first;
    let listed = bench.ok(METHOD_SKETCH_LIST, json!({}));
    assert_eq!(listed["sketches"].as_array().map(Vec::len), Some(1));
    (0..3).for_each(|_| drop(bench.ok(METHOD_TRANSACTION_REDO, json!({}))));
    assert_eq!(names(&mut bench), [name]);
    (0..3).for_each(|_| undo(&mut bench));
    let mut bench = reopened(bench);
    let line = bench.add("line", json!({"points": [[0, 0], [4, 0]]}));
    assert_eq!(
        dimension_line(&mut bench, line),
        "d0",
        "each sketch has its own marks"
    );
}
