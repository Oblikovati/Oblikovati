// SPDX-License-Identifier: GPL-2.0-only
//! A drawing keeps its size when it comes into a part by the API, and when it leaves it (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{METHOD_EXPORT_DXF, METHOD_IMPORT_DXF};
use serde_json::json;

const LINE: &str = "0\nLINE\n10\n0\n20\n0\n11\n20\n21\n0\n0\nEOF\n";

/// The length of the first line of the newest sketch, in centimeters.
fn imported_length(bench: &mut SketchBench, path: &std::path::Path) -> f64 {
    bench.ok(METHOD_IMPORT_DXF, json!({"path": path, "plane": "XY"}));
    let part = bench
        .workspace
        .active_document()
        .and_then(|it| it.as_part());
    let sketches = part.expect("a part").document().sketches().sketches();
    let geometry = sketches.last().expect("a sketch").geometry();
    let ends = geometry.lines()[0].endpoints;
    let [from, to] = ends.map(|end| geometry.point(end).expect("an end").position);
    (to[0] - from[0]).hypot(to[1] - from[1])
}

fn length_of(drawing: &str) -> f64 {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("a.dxf");
    std::fs::write(&path, drawing).expect("a drawing");
    imported_length(&mut SketchBench::new(), &path)
}

#[test]
fn an_imported_drawing_has_the_size_of_its_unit() {
    let with_unit = |unit: u8| format!("9\n$INSUNITS\n70\n{unit}\n{LINE}");
    assert!(
        (length_of(&with_unit(4)) - 2.0).abs() < 1.0e-9,
        "millimeters"
    );
    assert!((length_of(&with_unit(1)) - 50.8).abs() < 1.0e-9, "inches");
    assert!(
        (length_of(LINE) - 2.0).abs() < 1.0e-9,
        "the document has mm"
    );
}

#[test]
fn an_exported_drawing_comes_back_with_the_same_size() {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("b.dxf");
    let mut bench = SketchBench::new();
    bench.add("line", json!({"points": [[0.0, 0.0], [3.0, 4.0]]}));
    bench.ok(METHOD_EXPORT_DXF, json!({"path": path}));
    assert!((imported_length(&mut bench, &path) - 5.0).abs() < 1.0e-9);
}
