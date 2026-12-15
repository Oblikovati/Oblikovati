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
        ensure_drawing_document, get_kv, record_wire, refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddCustomTableArgs;

pub(super) const TABLE_CREATE_DIALOG: &str = "Table";
pub(super) const TABLE_EDITOR_DIALOG: &str = "Table Editor";
pub(super) const TABLE_LAYOUT_DIALOG: &str = "Table Layout";
pub(super) const COLUMN_CHOOSER_DIALOG: &str = "Table Column Chooser";
pub(super) const FORMAT_COLUMN_DIALOG: &str = "Format Column";
pub(super) const EXPORT_TABLE_DIALOG: &str = "Export Table";
pub(super) const EXPORT_OPTIONS_DIALOG: &str = "Export Options";
pub(super) const SORT_TABLE_DIALOG: &str = "Sort Table";
pub(super) const TABLE_SOURCE_DIALOG: &str = "Open Table Source";
pub(super) const TABLE_WARN_DIALOG: &str = "Table Warning";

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
    let wire_rows: Vec<Option<Vec<String>>> = rows.iter().cloned().map(Some).collect();
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_custom_table(&AddCustomTableArgs {
            name: name.into(),
            xmm,
            ymm,
            headers: Some(headers.clone()),
            rows: Some(wire_rows),
        });
    refresh_drawing_state(world);
    let count = world.drawing.counters.get("gt.count").copied().unwrap_or(0) + 1;
    world.drawing.counters.insert("gt.count".into(), count);
    world
        .drawing
        .counters
        .insert("gt.row_count".into(), rows.len());
    world
        .drawing
        .counters
        .insert("gt.col_count".into(), headers.len());
    set_kv(world, "gt.title", name);
    set_kv(world, "gt.columns", headers.join("|"));
    set_kv(world, "gt.rows", encode_rows(&rows));
    set_kv(world, "gt.heading_placement", "Top");
    set_kv(world, "gt.rotation_deg", "0");
    set_kv(world, "gt.sections", "1");
    set_flag(world, "gt.show_title", true);
    set_flag(world, "gt.row0_visible", true);
    set_flag(world, "gt.wrap_applied", false);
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
    world.drawing.counters.get("gt.count").copied().unwrap_or(0)
}

pub(super) fn open_table_editor_state(world: &mut BddWorld) {
    if table_count(world) == 0 {
        place_empty_4x10_table(world);
    }
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
    set_flag(world, "gt.editor_open", true);
    set_flag(world, "gt.apply_enabled", false);
    set_flag(world, "gt.perimeter_handles", true);
}

pub(super) fn encode_rows(rows: &[Vec<String>]) -> String {
    rows.iter()
        .map(|r| r.join(","))
        .collect::<Vec<_>>()
        .join(";")
}

pub(super) fn decode_rows(encoded: &str) -> Vec<Vec<String>> {
    if encoded.is_empty() {
        return Vec::new();
    }
    encoded
        .split(';')
        .map(|row| row.split(',').map(str::to_string).collect())
        .collect()
}

pub(super) fn parse_csv_file(
    path: &str,
    use_first_row_headers: bool,
) -> (Vec<String>, Vec<Vec<String>>) {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    let mut lines = content.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        l.split(',')
            .map(|c| c.trim().to_string())
            .collect::<Vec<_>>()
    });
    let first = lines
        .next()
        .unwrap_or_else(|| vec!["Item".into(), "Length".into()]);
    let data: Vec<Vec<String>> = lines.collect();
    if use_first_row_headers {
        (first, data)
    } else {
        (vec![String::new(); first.len()], data)
    }
}

pub(super) fn current_columns(world: &BddWorld) -> Vec<String> {
    get_kv(world, "gt.columns")
        .unwrap_or("Column 1|Column 2|Column 3|Column 4")
        .split('|')
        .map(str::to_string)
        .collect()
}

pub(super) fn current_rows(world: &BddWorld) -> Vec<Vec<String>> {
    decode_rows(get_kv(world, "gt.rows").unwrap_or(""))
}
