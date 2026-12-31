// SPDX-License-Identifier: GPL-2.0-only

//! The line formats and the Fix relations of the selected curves, which a menu shows (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::METHOD_SKETCH_ADD_CONSTRAINT;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::Workspace;
use serde_json::json;

/// A construction line, a regular line, and a circle.
fn curves() -> (SketchBench, [u64; 3]) {
    let mut bench = SketchBench::open();
    let line = json!({"points": [[0.0, 5.0], [4.0, 5.0]], "construction": true});
    let construction = bench.add("line", line);
    let regular = bench.add("line", json!({"points": [[0.0, 7.0], [4.0, 7.0]]}));
    let circle = json!({"points": [[1.0, 1.0]], "radius": "20 mm"});
    let circle = bench.add("circle", circle);
    (bench, [construction, regular, circle])
}

/// Whether the selected curves are construction geometry, and whether they are centerlines.
fn formats(workspace: &Workspace<MemoryDocumentFiles>) -> [Option<bool>; 2] {
    let construction = workspace.selected_curves_are_construction();
    [construction, workspace.selected_lines_are_centerlines()]
}

#[test]
fn the_formats_are_those_that_all_selected_curves_have() {
    let (mut bench, [construction, regular, circle]) = curves();
    let workspace = &mut bench.workspace;
    assert_eq!(formats(workspace), [None, None]);
    workspace.select_sketch_entity(construction, false);
    assert_eq!(formats(workspace), [Some(true), Some(false)]);
    workspace.select_sketch_entity(regular, true);
    assert_eq!(formats(workspace), [Some(false), Some(false)]);
    workspace.select_sketch_entity(circle, false);
    assert_eq!(formats(workspace), [Some(false), None]);
}

#[test]
fn only_the_fixed_curve_has_a_fix_to_remove() {
    let (mut bench, [_, regular, circle]) = curves();
    let fix = json!({"sketchIndex": bench.sketch, "kind": "ground", "entities": [circle]});
    bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, fix);
    let workspace = &mut bench.workspace;
    workspace.select_sketch_entity(regular, false);
    assert!(workspace.selected_fix_relations().is_empty());
    workspace.select_sketch_entity(circle, false);
    assert_eq!(workspace.selected_fix_relations().len(), 1);
}

#[test]
fn a_format_goes_to_the_selected_curve_and_to_the_next_one() {
    let (mut bench, [_, regular, circle]) = curves();
    let workspace = &mut bench.workspace;
    workspace.select_sketch_entity(circle, false);
    let changed = workspace.format_curves(|format| format.line_weight = 0.61);
    changed.expect("a weight");
    let weights = |workspace: &Workspace<MemoryDocumentFiles>| {
        let formats = workspace.selected_curve_formats().into_iter();
        formats.map(|format| format.line_weight).collect::<Vec<_>>()
    };
    assert_eq!(weights(workspace), [0.61]);
    let document = workspace.active_document_id().expect("the part");
    workspace.undo(document).expect("one step");
    workspace.select_sketch_entity(circle, false);
    assert_eq!(weights(workspace), [0.0]);
    workspace.select_sketch_entity(regular, false);
    assert_eq!(weights(workspace), [0.0]);
    assert_eq!(workspace.next_curve_format().line_weight, 0.61);
}
