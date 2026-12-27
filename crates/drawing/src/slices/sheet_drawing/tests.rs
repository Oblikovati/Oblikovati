// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::DrawingSheetModel;
use crate::model::{
    DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument,
    DrawingGeneralTableDefinition, TableAutoWrapMode, TableHeadingPlacement,
};
use oblikovati_foundation::SheetScene;

fn length(kind: DrawingDimensionKind, ends: [[f64; 2]; 2], text: [f64; 2]) -> SheetScene {
    let dimension = DrawingDimensionDefinition::new("D1", "", kind, ends[0], ends[1], text, 40.0);
    let mut scene = SheetScene::empty("S", [420.0, 297.0]);
    let doc = DrawingDocument::new();
    draw_dimension(&mut scene, &doc, &dimension, SheetInk::Dimension);
    scene
}

/// The strokes with two points: extension lines and parts of the dimension line.
fn straight(scene: &SheetScene) -> Vec<[[f64; 2]; 2]> {
    let two = |points: &Vec<[f64; 2]>| <[[f64; 2]; 2]>::try_from(points.as_slice()).ok();
    scene
        .strokes
        .iter()
        .filter_map(|(_, points)| two(points))
        .collect()
}

#[test]
fn sheet_drawing_puts_a_horizontal_dimension_line_through_its_text() {
    let ends = [[100.0, 50.0], [180.0, 60.0]];
    let scene = length(DrawingDimensionKind::LinearHorizontal, ends, [140.0, 80.0]);
    let lines = straight(&scene);
    assert_eq!(lines[0], [[100.0, 51.0], [100.0, 82.0]], "first extension");
    assert_eq!(lines[1], [[180.0, 61.0], [180.0, 82.0]], "second extension");
    let row = &lines[2..];
    assert_eq!(row.len(), 2, "the text cuts the line: {row:?}");
    assert!(row.iter().flatten().all(|point| point[1] == 80.0));
    assert!(row[0][0] == [100.0, 80.0] && row[1][1] == [180.0, 80.0]);
    assert!(row[0][1][0] < 140.0 && row[1][0][0] > 140.0);
    let text = &scene.texts[0];
    assert!(text.centred && text.position_mm == [140.0, 80.0]);
}

#[test]
fn sheet_drawing_keeps_the_dimension_line_whole_beside_its_text() {
    let ends = [[100.0, 50.0], [104.0, 50.0]];
    let scene = length(DrawingDimensionKind::LinearHorizontal, ends, [130.0, 60.0]);
    let lines = straight(&scene);
    assert_eq!(lines[2..], [[[100.0, 60.0], [104.0, 60.0]]]);
}

#[test]
fn sheet_drawing_joins_a_text_beside_the_line_with_a_leader() {
    let kind = DrawingDimensionKind::LinearHorizontal;
    let ends = [[100.0, 50.0], [140.0, 50.0]];
    let mut dimension =
        DrawingDimensionDefinition::new("D1", "", kind, ends[0], ends[1], [120.0, 60.0], 40.0);
    dimension.set_leader(true);
    dimension.text_position_mm = [120.0, 90.0];
    let mut scene = SheetScene::empty("S", [420.0, 297.0]);
    let doc = DrawingDocument::new();
    draw_dimension(&mut scene, &doc, &dimension, SheetInk::Dimension);
    let lines = straight(&scene);
    assert_eq!(lines[2], [[100.0, 60.0], [140.0, 60.0]], "the whole line");
    let [from, to] = lines[3];
    assert!(from[0] == 120.0 && from[1] < 90.0 && to == [120.0, 60.0]);
}

#[test]
fn sheet_drawing_puts_vertical_and_aligned_dimensions_beside_their_edge() {
    let ends = [[100.0, 50.0], [100.0, 90.0]];
    let scene = length(DrawingDimensionKind::LinearVertical, ends, [80.0, 70.0]);
    let lines = straight(&scene);
    assert!(
        lines[2..].iter().flatten().all(|point| point[0] == 80.0),
        "{lines:?}"
    );
    let ends = [[0.0, 0.0], [30.0, 40.0]];
    let scene = length(DrawingDimensionKind::LinearAligned, ends, [7.0, 26.0]);
    let [from, to] = straight(&scene)[0];
    let along = [to[0] - from[0], to[1] - from[1]];
    let turn = along[0] * 30.0 + along[1] * 40.0;
    assert!(
        turn.abs() < 1e-9,
        "an extension line is perpendicular: {along:?}"
    ); // tol:test
}

fn table(rows: usize) -> DrawingGeneralTableDefinition {
    let mut table = DrawingGeneralTableDefinition::empty("T", [80.0, 220.0], 4, rows);
    for (index, row) in table.rows.iter_mut().enumerate() {
        row.cells[0] = format!("row {index}");
    }
    table
}

fn drawn(table: &DrawingGeneralTableDefinition) -> SheetScene {
    let mut scene = SheetScene::empty("S", [420.0, 297.0]);
    super::general_table::draw(&mut scene, table);
    scene
}

fn place_of(scene: &SheetScene, text: &str) -> [f64; 2] {
    let found = scene.texts.iter().find(|shown| shown.text == text);
    found
        .unwrap_or_else(|| panic!("no text {text:?}"))
        .position_mm
}

#[test]
fn sheet_drawing_shows_the_title_the_headings_and_the_rows_of_a_general_table() {
    let scene = drawn(&table(10));
    // The title and 11 rows of 4 cells.
    assert_eq!(scene.strokes.len(), 1 + 11 * 4);
    assert_eq!(place_of(&scene, "TABLE"), [80.0 + 56.0, 220.0 - 4.0]);
    assert_eq!(place_of(&scene, "Column 1"), [80.0 + 14.0, 220.0 - 12.0]);
    assert_eq!(place_of(&scene, "row 0")[1], 220.0 - 20.0);
}

#[test]
fn sheet_drawing_wraps_a_general_table_and_does_not_show_hidden_rows() {
    let mut table = table(7);
    table.rows[0].visible = false;
    table.auto_wrap_enabled = true;
    table.auto_wrap_mode = TableAutoWrapMode::MaximumRows;
    table.auto_wrap_count = 3;
    let scene = drawn(&table);
    let headings = scene.texts.iter().filter(|text| text.text == "Column 1");
    assert_eq!(headings.count(), 2, "each section repeats the headings");
    let [first, second] = ["row 1", "row 4"].map(|text| place_of(&scene, text));
    assert_eq!([second[0] - first[0], second[1] - first[1]], [112.0, 0.0]);
    assert!(scene.texts.iter().all(|text| text.text != "row 0"));
    let titles = scene.texts.iter().filter(|text| text.text == "TABLE");
    assert_eq!(titles.count(), 2, "each section repeats the title");
}

#[test]
fn sheet_drawing_puts_the_title_below_the_headings_that_are_below_the_rows() {
    let mut table = table(2);
    table.heading_placement = TableHeadingPlacement::Bottom;
    let scene = drawn(&table);
    let heights = ["row 0", "row 1", "Column 1", "TABLE"].map(|text| place_of(&scene, text)[1]);
    assert_eq!(heights, [216.0, 208.0, 200.0, 192.0]);
    table.heading_placement = TableHeadingPlacement::None;
    let scene = drawn(&table);
    assert_eq!(place_of(&scene, "TABLE")[1], 216.0);
    assert!(scene.texts.iter().all(|text| text.text != "Column 1"));
}

#[test]
fn sheet_drawing_turns_the_texts_of_a_table_with_its_grid() {
    let mut table = table(1);
    table.rotation_deg = 90;
    let scene = drawn(&table);
    assert!(scene.texts.iter().all(|text| text.clockwise_deg == 90.0));
    let [x, y] = place_of(&scene, "TABLE");
    // tol:test
    assert!(
        (x - 76.0).abs() < 1e-9 && (y - 164.0).abs() < 1e-9,
        "{x} {y}"
    );
}

#[test]
fn sheet_drawing_shows_the_border_and_the_title_block_of_a_new_sheet() {
    let scene = sheet_scene(&DrawingDocument::new(), &DrawingSheetModel::default()).unwrap();
    let border = SheetInk::Border;
    let corner = |at: [f64; 2]| {
        let mut strokes = scene.strokes.iter();
        strokes.any(|(ink, points)| *ink == border && points.contains(&at))
    };
    assert!(corner([20.0, 10.0]) && corner([410.0, 287.0]));
    assert!(
        scene.texts.iter().any(|text| text.text == "Size A3"),
        "{:?}",
        scene.texts
    );
    assert!(scene.defects.is_empty());
}

#[test]
fn sheet_drawing_shows_the_rows_of_a_parts_list_or_why_there_are_none() {
    let mut doc = DrawingDocument::new();
    let mut call = |method: &str, args: &str| {
        crate::DrawingCommandSlice::dispatch_wire(&mut doc, None, method, args).unwrap()
    };
    call(
        "drawing.setModelReference",
        r#"{"fullDocumentName":"a.oba"}"#,
    );
    let args = r#"{"name":"BOM","xmm":50,"ymm":200}"#;
    call("drawingAnnotations.addPartsList", args);
    let mut model = DrawingSheetModel::default();
    let scene = sheet_scene(&doc, &model).unwrap();
    assert_eq!(scene.defects[0].code, "drawing.partsList.rows");
    let (part_number, description) = ("BLT-M6".into(), "Hex Bolt".into());
    model.parts = Ok(vec![crate::DrawingPartsListRow {
        item: 1,
        part_number,
        description,
        quantity: 4,
    }]);
    let scene = sheet_scene(&doc, &model).unwrap();
    assert!(scene.defects.is_empty());
    let _ = place_of(&scene, "BLT-M6");
}

/// A user must be able to select a detail of a plain face and to correct its fence (#4434).
#[test]
fn sheet_drawing_gives_a_view_with_only_a_frame_its_place() {
    use oblikovati_foundation::PlanarCurve;
    let (start, end) = ([10.0, 20.0], [30.0, 40.0]);
    let geometry = ViewGeometry {
        symbols: vec![PlanarCurve::Segment { start, end }],
        ..ViewGeometry::default()
    };
    let view = DrawingBaseViewDefinition::new(
        "A",
        oblikovati_api::types::BASE_VIEW_FRONT,
        1.0,
        [20.0, 30.0],
    )
    .unwrap();
    let mut scene = SheetScene::empty("S", [420.0, 297.0]);
    let place = draw_view(&mut scene, &view, &geometry);
    assert_eq!(place, Some([start, end]));
    let nothing = draw_view(&mut scene, &view, &ViewGeometry::default());
    assert_eq!(nothing, None);
}
