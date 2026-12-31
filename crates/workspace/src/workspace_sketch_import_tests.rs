// SPDX-License-Identifier: GPL-2.0-only
//! Points, lines, and a spline from the same positions, and the unit of a drawing (#4430).

use super::{PointImportForm, add_positions, centimeters};
use crate::workspace_unit_tests::SeqGuids;
use crate::{
    MemoryDocumentFiles, Workspace, WorkspaceHost,
    point_workbook::tests::{number_rows, workbook},
};
use oblikovati_api::{
    client::Caller,
    wire::{METHOD_SKETCH_CREATE, METHOD_SKETCH_EDIT},
};
use oblikovati_foundation::DocumentKind;
use oblikovati_sketch::{Sketch2D, SketchEntityId};

fn imported(form: PointImportForm) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let mut ids = (1..).map(SketchEntityId);
    let mut next = || Ok(ids.next().expect("an identity"));
    let places = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5]];
    add_positions(&mut sketch, &places, form, &mut next).expect("the import");
    sketch
}

#[test]
fn each_form_has_one_point_for_each_position() {
    let count = |form| {
        let sketch = imported(form);
        let curves = [sketch.lines().len(), sketch.splines().len()];
        (sketch.points().len(), curves)
    };
    assert_eq!(count(PointImportForm::Points), (3, [0, 0]));
    assert_eq!(count(PointImportForm::Lines), (3, [2, 0]));
    assert_eq!(count(PointImportForm::Spline), (3, [0, 1]));
}

#[test]
fn only_a_length_is_a_drawing_unit() {
    assert_eq!(centimeters("in").unwrap(), 2.54);
    let refused = centimeters("deg").unwrap_err().to_string();
    assert!(refused.contains("deg"), "{refused}");
}

/// Tools give the format of the next curves to what they draw, and the import does the same.
#[test]
fn imported_lines_get_the_format_of_the_next_curves() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let created = ws.create_document(DocumentKind::Part, "Part", "0.1.0", &mut guids);
    let document = created.expect("a part");
    for (method, body) in [
        (METHOD_SKETCH_CREATE, r#"{"plane":"xy"}"#),
        (METHOD_SKETCH_EDIT, r#"{"sketchIndex":0}"#),
    ] {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
        host.call(method, body.as_bytes()).expect("a sketch");
    }
    let path = "/points/a.xlsx";
    let bytes = workbook(&number_rows(&[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]]));
    ws.files_mut().insert(path, bytes).expect("a file");
    ws.format_curves(|format| format.line_weight = 0.61)
        .expect("a format");
    ws.import_sketch_point_lines(path.as_ref())
        .expect("the import");
    let sketches = ws.state.sketches_of(document).expect("sketches");
    let formats = sketches.sketches()[0].geometry().entity_format_overrides();
    assert_eq!(formats.len(), 2, "two lines and no point");
}
