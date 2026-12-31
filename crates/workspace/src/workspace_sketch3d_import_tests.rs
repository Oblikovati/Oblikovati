// SPDX-License-Identifier: GPL-2.0-only
//! A workbook and a drawing become geometry of the open 3D sketch in one step of Undo (#4430).

use crate::{MemoryDocumentFiles, Workspace, point_workbook::tests::workbook};
use oblikovati_foundation::{DocumentGuid, DocumentKind, GuidSource, IdentityTransitionError};
use std::path::Path;

const FILE: &str = "/points/a.xlsx";
const DRAWING: &str = "9\n$INSUNITS\n70\n4\n0\nLINE\n10\n0\n20\n0\n11\n20\n21\n0\n0\nLINE\n10\n20\n20\n0\n11\n20\n21\n10\n0\nEOF\n";
const ROWS: &str = "<row><c><v>0</v></c><c><v>0</v></c><c><v>0</v></c></row><row><c><v>10</v></c><c><v>0</v></c><c><v>5</v></c></row><row><c><v>10</v></c><c><v>20</v></c><c><v>5</v></c></row>";

struct OneGuid;

impl GuidSource for OneGuid {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        Ok("4f424c4b-5654-4000-8000-000000000001".parse().unwrap())
    }
}

/// A part with an open 3D sketch that has one point, and the file `path`.
fn with_file(path: &str, contents: Vec<u8>) -> Workspace<MemoryDocumentFiles> {
    let mut files = MemoryDocumentFiles::default();
    files.insert(path, contents).expect("a file");
    let mut ws = Workspace::new(files);
    ws.create_document(DocumentKind::Part, "Part", "0.1.0", &mut OneGuid)
        .expect("a part");
    let drawn = ws.submit_command_line("POINT3D 9,9,9");
    assert_eq!(drawn.error, "");
    ws
}

/// The numbers of points, lines, and splines, and the last point.
fn counts(ws: &Workspace<MemoryDocumentFiles>) -> ([usize; 3], [f64; 3]) {
    let part = ws
        .active_document()
        .and_then(|it| it.as_part())
        .expect("a part");
    let recipe = part.document().sketches().spatial_sketches()[0].recipe();
    let last = recipe.points.last().expect("a point").position;
    let numbers = [
        recipe.points.len(),
        recipe.lines.len(),
        recipe.splines.len(),
    ];
    (numbers, last)
}

#[test]
fn a_workbook_gives_points_lines_or_a_spline_in_the_unit_of_the_part() {
    let expected = [[4, 0, 0], [4, 2, 0], [4, 0, 1]];
    for (form, numbers) in expected.into_iter().enumerate() {
        let mut ws = with_file(FILE, workbook(ROWS));
        let imported = match form {
            0 => ws.import_spatial_points(Path::new(FILE)),
            1 => ws.import_spatial_lines(Path::new(FILE)),
            _ => ws.import_spatial_spline(Path::new(FILE)),
        };
        imported.expect("the import");
        assert_eq!(counts(&ws), (numbers, [1.0, 2.0, 0.5]));
    }
}

#[test]
fn a_row_without_z_is_refused_and_adds_nothing() {
    let rows = "<row><c><v>0</v></c><c><v>0</v></c></row>";
    let mut ws = with_file(FILE, workbook(rows));
    let refused = ws.import_spatial_points(Path::new(FILE)).unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("columns A, B, and C, found only two"),
        "{refused}"
    );
    assert_eq!(counts(&ws).0, [1, 0, 0]);
}

#[test]
fn a_drawing_goes_on_the_xy_plane_without_constraints() {
    let path = Path::new("/drawings/a.dxf");
    let mut ws = with_file("/drawings/a.dxf", DRAWING.into());
    let refused = ws.import_spatial_drawing(path, None, [true, true, false]);
    assert!(refused.unwrap_err().to_string().contains("no constraints"));
    ws.import_spatial_drawing(path, None, [true, false, false])
        .expect("the import");
    assert_eq!(counts(&ws), ([4, 2, 0], [2.0, 1.0, 0.0]));
}
