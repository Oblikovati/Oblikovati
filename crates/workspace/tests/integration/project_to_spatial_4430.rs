// SPDX-License-Identifier: GPL-2.0-only
//! Project to 3D Sketch makes one 3D sketch with a link to the open 2D sketch (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::json;

fn spatial_counts(bench: &SketchBench) -> Vec<(usize, usize)> {
    let document = bench.workspace.active_document();
    let part = document.and_then(|it| it.as_part()).expect("a part");
    let sketches = part.document().sketches().spatial_sketches().iter();
    sketches
        .map(|it| (it.circles().len(), it.projected_from_2d().len()))
        .collect()
}

#[test]
fn the_open_sketch_goes_onto_a_plane_as_one_undo_step() {
    let mut bench = SketchBench::new();
    let circle = json!({
        "sketchIndex": bench.sketch, "kind": "circle", "points": [[0.5, 0.62]], "radius": "4 mm",
    });
    bench.ok(METHOD_SKETCH_ADD_ENTITY, circle);
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "7 mm"});
    let made = bench.ok(METHOD_WORK_PLANES_CREATE, plane);
    let planes = bench.ok(METHOD_WORK_PLANES_LIST, json!({}));
    let rows = planes["planes"].as_array().expect("planes");
    let row = &rows[usize::try_from(made["index"].as_u64().unwrap()).unwrap()];
    let target = row["name"].as_str().expect("a name").to_owned();
    bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": bench.sketch}));
    let projected = bench.workspace.project_open_sketch_to_spatial(&[target]);
    projected.expect("the projection");
    assert_eq!(spatial_counts(&bench), [(1, 1)]);
    let document = bench
        .workspace
        .active_document()
        .and_then(|it| it.as_part());
    let sketch = &document
        .expect("a part")
        .document()
        .sketches()
        .spatial_sketches()[0];
    assert_eq!(
        sketch.projected_from_2d()[0].display_name(),
        "Project from Sketch1"
    );
    assert!((sketch.circles()[0].center[2] - 0.7).abs() < 1e-9);
    let id = bench.workspace.active_document_id().expect("a document");
    bench.workspace.undo(id).expect("undo");
    assert!(spatial_counts(&bench).is_empty());
}

#[test]
fn an_unknown_face_changes_nothing() {
    let mut bench = SketchBench::new();
    bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": bench.sketch}));
    let refused = bench
        .workspace
        .project_open_sketch_to_spatial(&["face:99".into()]);
    let refused = refused.expect_err("no face").to_string();
    assert!(refused.contains("face:99"), "{refused}");
    assert!(spatial_counts(&bench).is_empty());
}
