// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/general-table/general-table.feature`.

mod csv_and_browser_steps;
mod csv_update_and_rotate_steps;
mod format_export_sort_steps;
mod layout_and_row_steps;
mod sort_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        click_widget_live, ensure_drawing_document, list_annotations, record_wire,
        refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddCustomTableArgs;
use std::path::Path;

pub(super) const TABLE_CREATE_DIALOG: &str = "Table";
pub(super) const TABLE_EDITOR_DIALOG: &str = "Table Editor";
pub(super) const TABLE_LAYOUT_DIALOG: &str = "Table Layout";
pub(super) const COLUMN_CHOOSER_DIALOG: &str = "Column Chooser";
pub(super) const FORMAT_COLUMN_DIALOG: &str = "Format Column";
pub(super) const EXPORT_TABLE_DIALOG: &str = "Export Table";
pub(super) const EXPORT_OPTIONS_DIALOG: &str = "Export Options";
pub(super) const SORT_TABLE_DIALOG: &str = "Sort Table";
pub(super) const TABLE_SOURCE_DIALOG: &str = "Open";
pub(super) const SHEET_TABLE_POS: [i16; 2] = [440, 260];

pub(super) fn place_custom_table_wire(
    world: &mut BddWorld,
    name: &str,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    xmm: f64,
    ymm: f64,
) {
    ensure_drawing_document(world);
    record_wire(world, "drawingAnnotations.addCustomTable");
    let wire_rows: Vec<Option<Vec<String>>> = rows.into_iter().map(Some).collect();
    world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_custom_table(&AddCustomTableArgs {
            name: name.into(),
            xmm,
            ymm,
            headers: Some(headers),
            rows: Some(wire_rows),
        })
        .expect("drawingAnnotations.addCustomTable should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.into());
}

pub(super) fn place_empty_4x10_table(world: &mut BddWorld) {
    let headers = vec![
        "Column 1".into(),
        "Column 2".into(),
        "Column 3".into(),
        "Column 4".into(),
    ];
    let rows = vec![vec![String::new(); 4]; 10];
    place_custom_table_wire(world, "TABLE", headers, rows, 80.0, 220.0);
}

pub(super) fn table_count(world: &BddWorld) -> usize {
    list_annotations(world).len()
}

pub(super) fn start_general_table_ribbon(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "Annotate");
    let _ = click_widget_live(world, "General Table");
}

pub(super) fn open_table_editor_live(world: &mut BddWorld) {
    if table_count(world) == 0 {
        place_empty_4x10_table(world);
    }
    world
        .double_click_at(SHEET_TABLE_POS)
        .expect("double-click table on live sheet");
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

pub(super) fn assert_widget_enabled(world: &BddWorld, query: &str, expected: bool) {
    let node = wait_for_widget(world, query);
    assert_eq!(
        node.enabled, expected,
        "expected accessible widget {query:?} enabled={expected}, got {}",
        node.enabled
    );
}

pub(super) fn staged_csv_path(world: &BddWorld) -> String {
    world
        .drawing
        .model_reference
        .clone()
        .expect("expected staged CSV path in world.drawing.model_reference")
}

pub(super) fn staged_csv_filename(world: &BddWorld) -> String {
    let path = staged_csv_path(world);
    Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("table.csv")
        .to_string()
}

pub(super) fn append_csv_line(world: &BddWorld, line: &str) {
    let path = staged_csv_path(world);
    let mut content = std::fs::read_to_string(&path).expect("read staged CSV");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(line);
    content.push('\n');
    std::fs::write(&path, content).expect("write updated CSV");
}
