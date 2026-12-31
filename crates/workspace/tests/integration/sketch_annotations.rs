// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels and marks of the sketches, as the window gets them (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use serde_json::{Value, json};

/// A horizontal line of 40 mm with a dimension.
fn dimensioned(expression: &str) -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    let width = json!({"sketchIndex": bench.sketch, "kind": "distance", "entities": [line],
        "expression": expression});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, width);
    (bench, line)
}

fn annotations(bench: &mut SketchBench) -> Vec<SketchAnnotation> {
    let rows = bench.workspace.sketch_annotations().expect("annotations");
    let declined = |row: &&SketchAnnotation| matches!(row, SketchAnnotation::Declined { .. });
    assert_eq!(rows.iter().find(declined), None);
    rows
}

fn label(bench: &mut SketchBench) -> SketchDimensionLabel {
    let mut rows = annotations(bench).into_iter();
    let label = rows.find_map(|row| match row {
        SketchAnnotation::Dimension(label) => Some(*label),
        _ => None,
    });
    label.expect("dimension label")
}

fn settings(bench: &mut SketchBench, change: &Value) {
    let mut view = bench.ok(METHOD_PARAMETERS_GET_SETTINGS, json!({}));
    for (key, value) in change.as_object().expect("settings") {
        view[key] = value.clone();
    }
    bench.ok(METHOD_PARAMETERS_SET_SETTINGS, view);
}

#[test]
fn a_dimension_has_a_label_with_its_value_line_and_editor_text() {
    let (mut bench, _) = dimensioned("40 mm");
    let label = label(&mut bench);
    assert_eq!((label.text.as_str(), label.unit.as_str()), ("40", "mm"));
    assert_eq!(label.expression, "40 mm");
    assert!(!label.driven && !label.basic_box);
    // The user did not place the label: it stands beside the middle of the line.
    assert!((label.at[0] - 2.0).abs() < 1.0e-6 && label.at[1].abs() > 0.1);
    let [from, to] = label.line.expect("dimension line");
    assert!((from[1] - label.at[1]).abs() < 1.0e-6);
    assert!((to[0] - from[0]).abs() > 3.9);
    assert!(label.witnesses.is_some());
}

#[test]
fn a_label_follows_its_new_value() {
    let (mut bench, _) = dimensioned("40 mm");
    let name = label(&mut bench).parameter;
    let change = json!({"name": name, "expression": "20 mm * 3"});
    bench.ok(METHOD_PARAMETERS_SET, change);
    let changed = label(&mut bench);
    assert_eq!(changed.text, "60");
    let [from, to] = changed.witnesses.expect("measured points");
    assert!(((to[0] - from[0]).abs() - 6.0).abs() < 1.0e-6);
}

#[test]
fn the_document_selects_what_a_label_shows() {
    let (mut bench, _) = dimensioned("40 mm");
    let name = label(&mut bench).parameter;
    for (mode, expected) in [
        ("name", name.clone()),
        ("expression", format!("{name} = 40 mm")),
        ("value", "40".to_owned()),
    ] {
        settings(&mut bench, &json!({"dimensionDisplayType": mode}));
        assert_eq!(label(&mut bench).text, expected, "{mode}");
    }
}

#[test]
fn a_hidden_sketch_has_labels_only_during_its_edit() {
    let (mut bench, _) = dimensioned("40 mm");
    let index = bench.sketch;
    let hide = json!({"index": index, "property": "visible", "value": "false"});
    bench.ok(METHOD_SKETCH_SET_PROPERTY, hide);
    assert_eq!(label(&mut bench).text, "40");
    bench.ok(METHOD_SKETCH_EXIT_EDIT, json!({"sketchIndex": index}));
    assert_eq!(annotations(&mut bench), Vec::new());
}

fn marks(bench: &mut SketchBench) -> Vec<(&'static str, bool)> {
    let rows = annotations(bench).into_iter();
    let marks = rows.filter_map(|row| match row {
        SketchAnnotation::Relation { text, shown, .. } => Some((text, shown)),
        _ => None,
    });
    marks.collect()
}

#[test]
fn show_constraints_changes_the_marks_of_the_open_sketch() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.1]]}));
    let level = json!({"sketchIndex": bench.sketch, "kind": "horizontal", "entities": [line]});
    bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, level);
    assert!(marks(&mut bench).contains(&("H", false)));
    let toggle = |bench: &mut SketchBench| {
        let shown = bench
            .workspace
            .toggle_sketch_marks("Sketch.ShowConstraints");
        shown.expect("open sketch")
    };
    assert_eq!(toggle(&mut bench), Some(true));
    assert!(marks(&mut bench).contains(&("H", true)));
    assert_eq!(bench.workspace.sketch_marks_shown(), [true, false]);
    assert_eq!(toggle(&mut bench), Some(false));
    assert!(marks(&mut bench).contains(&("H", false)));
}

#[test]
fn show_format_is_one_undo_step_and_the_wire_tells_it() {
    let mut bench = SketchBench::open();
    let hidden = |bench: &mut SketchBench| {
        let modes = bench.ok(METHOD_SKETCH_GET_FORMAT_MODES, json!({}));
        let shown = bench.workspace.sketch_format_modes();
        assert_eq!(
            modes["modes"]["suppressFormatOverrides"],
            shown.suppress_format_overrides
        );
        shown.suppress_format_overrides
    };
    assert!(!hidden(&mut bench));
    let toggled = bench.workspace.toggle_sketch_marks("Sketch.ShowFormat");
    assert_eq!(toggled.expect("open sketch"), Some(false));
    assert!(hidden(&mut bench));
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert!(!hidden(&mut bench));
}

#[test]
fn an_opened_document_shows_its_formats_and_has_no_change_to_save() {
    let mut bench = SketchBench::open();
    let toggled = bench.workspace.toggle_sketch_marks("Sketch.ShowFormat");
    assert_eq!(toggled.expect("open sketch"), Some(false));
    let path = "/formats.opd";
    let target = json!({"document": bench.document.raw(), "newFullDocumentName": path});
    bench.ok(METHOD_DOCUMENTS_SAVE_AS, target);
    bench.ok(METHOD_DOCUMENTS_CLOSE, json!({"id": bench.document.raw()}));
    bench.ok(METHOD_DOCUMENTS_OPEN, json!({"fullDocumentName": path}));
    let modes = bench.ok(METHOD_SKETCH_GET_FORMAT_MODES, json!({}));
    assert_eq!(modes["modes"]["suppressFormatOverrides"], false);
    let opened = bench.workspace.active_document_id();
    let document = opened.and_then(|id| bench.workspace.document(id));
    assert!(!document.expect("open document").is_dirty());
}

#[test]
fn freedom_marks_show_where_a_line_can_still_move() {
    let mut bench = SketchBench::open();
    // A sloped line gets no relation, thus it can still turn and become longer.
    bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 3.0]]}));
    let freedoms = |bench: &mut SketchBench| {
        let rows = annotations(bench).into_iter();
        rows.filter(|row| matches!(row, SketchAnnotation::Freedom { .. }))
            .count()
    };
    assert_eq!(freedoms(&mut bench), 0);
    let command = "Sketch.ShowDegreesOfFreedom";
    let shown = bench.workspace.toggle_sketch_marks(command);
    assert_eq!(shown.expect("open sketch"), Some(true));
    assert!(freedoms(&mut bench) > 0);
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(freedoms(&mut bench), 0);
}

#[test]
fn a_label_shows_the_tolerance_of_its_parameter() {
    let (mut bench, _) = dimensioned("40 mm");
    settings(&mut bench, &json!({"dimensionDisplayType": "tolerance"}));
    let name = label(&mut bench).parameter;
    for (mode, sizes, expected) in [
        ("symmetric", json!({"upper": "0.2 mm"}), "40 \u{00B1} 0.2"),
        (
            "deviation",
            json!({"upper": "0.2 mm", "lower": "-0.1 mm"}),
            "40 +0.2 / -0.1",
        ),
        ("max", json!({}), "40 MAX"),
        ("min", json!({}), "40 MIN"),
        ("basic", json!({}), "40"),
        ("fits", json!({"hole": "H7", "shaft": "g6"}), "40 H7/g6"),
        ("default", json!({}), "40"),
    ] {
        let mut body = sizes;
        body["name"] = json!(name);
        body["mode"] = json!(mode);
        bench.ok(METHOD_PARAMETERS_SET_TOLERANCE, body);
        let label = label(&mut bench);
        assert_eq!(label.text, expected, "{mode}");
        assert_eq!(label.basic_box, mode == "basic", "{mode}");
    }
}

#[test]
fn only_a_fix_that_the_user_made_is_always_visible() {
    let mut bench = SketchBench::open();
    assert_eq!(marks(&mut bench), [("Fix", false)]);
    let point = bench.add("point", json!({"points": [[1.0, 1.0]]}));
    let fix = json!({"sketchIndex": bench.sketch, "kind": "fix", "entities": [point]});
    bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, fix);
    assert_eq!(marks(&mut bench), [("Fix", false), ("Fix", true)]);
}

#[test]
fn spatial_sketch_annotations_are_returned_without_2d_sketches() {
    use crate::seq_guids::SeqGuids;
    use oblikovati_api::{
        client::Caller,
        types::{GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_LINE},
    };
    use oblikovati_foundation::DocumentKind;
    use oblikovati_storage::MemoryDocumentFiles;
    use oblikovati_workspace::{Workspace, WorkspaceHost};

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    ws.create_document(DocumentKind::Part, "Part", "0.1.0", &mut guids)
        .expect("part");
    let call = |ws: &mut Workspace<MemoryDocumentFiles>,
                guids: &mut SeqGuids,
                method: &str,
                body: Value| {
        let host = WorkspaceHost::new(ws, guids, "0.1.0");
        let raw = host
            .call(method, body.to_string().as_bytes())
            .expect(method);
        serde_json::from_slice::<Value>(&raw).unwrap_or(Value::Null)
    };
    let created = call(&mut ws, &mut guids, METHOD_SKETCH3_D_CREATE, json!({}));
    let sid = created["sketchIndex"].as_i64().expect("3D sketch index");
    call(
        &mut ws,
        &mut guids,
        METHOD_SKETCH3_D_EDIT,
        json!({"sketchIndex": sid}),
    );
    let line = call(
        &mut ws,
        &mut guids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": sid, "kind": SKETCH3_D_ENTITY_LINE.0.as_ref(), "points": [[0.0, 0.0, 0.0], [4.0, 0.2, 0.0]]}),
    );
    let line_id = line["entityId"].as_u64().expect("line entityId");
    call(
        &mut ws,
        &mut guids,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({"sketchIndex": sid, "kind": GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(), "entities": [line_id]}),
    );
    let rows = ws.sketch_annotations().expect("3D annotations");
    let has_parallel_x = rows.iter().any(|row| {
        matches!(
            row,
            SketchAnnotation::Relation { related, .. } if related.contains(&line_id)
        )
    });
    assert!(
        has_parallel_x,
        "expected 3D sketch constraint annotation on part with zero 2D sketches, got {rows:?}"
    );
}
