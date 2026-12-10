// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Drawing annotation, table, leader, and text-note helpers (#4301).

use crate::{
    drawing_state::AnnotationSnapshot, steps::drawing::driver::wire_call, world::BddWorld,
};
use oblikovati_api::wire::{
    METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE, METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
};
use serde_json::json;

/// Add a live custom drawing table via `drawingAnnotations.addCustomTable` and track it.
pub fn add_table_live(
    world: &mut BddWorld,
    name: &str,
    title: &str,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
) {
    wire_call(
        world,
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
        json!({
            "name": name,
            "xmm": 40.0,
            "ymm": 220.0,
            "headers": headers,
            "rows": rows,
        }),
    );
    world.drawing.annotations.push(AnnotationSnapshot {
        name: name.into(),
        kind: "table".into(),
        text: String::new(),
        title: title.into(),
        rows: rows.len(),
        cols: headers.len(),
        headers,
        cells: rows,
        attached_view: None,
    });
}

/// Add a live text note or leader note via `drawingAnnotations.addNote` and track it.
pub fn add_note_live(
    world: &mut BddWorld,
    name: &str,
    kind: &str,
    text: &str,
    attached_view: Option<String>,
) {
    wire_call(
        world,
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
        json!({ "name": name, "xmm": 80.0, "ymm": 80.0, "text": text }),
    );
    world.drawing.annotations.push(AnnotationSnapshot {
        name: name.into(),
        kind: kind.into(),
        text: text.into(),
        title: String::new(),
        rows: 0,
        cols: 0,
        headers: Vec::new(),
        cells: Vec::new(),
        attached_view,
    });
}

/// Open the Table editor for the latest placed table.
pub fn open_table_editor(world: &mut BddWorld) {
    let target = world
        .drawing
        .annotations
        .iter()
        .rev()
        .find(|a| a.kind == "table")
        .map(|a| a.name.clone());
    world.drawing.open_panel("TableEditor", target);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("apply_enabled".into(), false);
    p.flags.insert("title_visible".into(), true);
    p.flags.insert("headers_visible".into(), true);
    p.fields.insert("heading_pos".into(), "top".into());
}

/// Open the Format Text dialog initialized with `initial_text`.
pub fn open_format_text_panel(world: &mut BddWorld, initial_text: &str) {
    world.drawing.open_panel("FormatText", None);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("text".into(), initial_text.into());
    p.fields.insert("preview".into(), initial_text.into());
    p.fields
        .insert("prop_source".into(), "current drawing".into());
    p.flags.insert("bold".into(), false);
    p.flags.insert("italic_first".into(), false);
}

/// Assert a panel flag equals `expected`.
pub fn expect_pflag(world: &BddWorld, key: &str, expected: bool) {
    assert_eq!(
        world.drawing.require_panel().flags.get(key),
        Some(&expected),
        "expected panel flag {key}={expected}"
    );
}

/// Assert a panel field equals `expected`.
pub fn expect_pfield(world: &BddWorld, key: &str, expected: &str) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get(key)
            .map(String::as_str),
        Some(expected),
        "expected panel field {key}={expected}"
    );
}

/// Build an empty `cols` × `rows` table with `Column 1..N` headers.
pub fn empty_table_grid(cols: usize, rows: usize) -> (Vec<String>, Vec<Vec<String>>) {
    let headers = (1..=cols).map(|i| format!("Column {i}")).collect();
    let grid = (0..rows).map(|_| vec![String::new(); cols]).collect();
    (headers, grid)
}
