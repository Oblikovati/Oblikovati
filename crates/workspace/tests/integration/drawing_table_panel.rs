// SPDX-License-Identifier: GPL-2.0-only
//! OK in the table panel reads the source file through the files of the workspace, and the tables of
//! a sheet follow their files (#4399).

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

fn table_panel(workspace: &mut Workspace<MemoryDocumentFiles>, source: &str) {
    let started = workspace.start_command_in_repl("Drawing.GeneralTable", ToolLaunchMode::Create);
    assert!(started.is_ok(), "{started:?}");
    let source = PanelValue::Text(source.into());
    let edited = workspace.edit_active_tool_field("source", source);
    assert!(edited.error.is_empty(), "{edited:?}");
    workspace
        .repl_mut()
        .apply_viewport_pick(ToolPick::Point2D([80.0, 220.0]));
}

#[test]
fn a_table_takes_its_rows_from_the_file_or_names_the_missing_file() {
    let mut files = MemoryDocumentFiles::default();
    let rows = b"Item,Length\nRail,40\n".to_vec();
    files.insert("cuts.csv", rows).unwrap();
    let mut workspace = Workspace::new(files);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    create_document(&host, "drawing", "Cuts");

    table_panel(&mut workspace, "missing.csv");
    let refused = workspace.commit_active_tool(false).unwrap_err();
    assert!(refused.to_string().contains("missing.csv"), "{refused}");

    workspace.repl_mut().escape();
    table_panel(&mut workspace, "cuts.csv");
    workspace.commit_active_tool(false).unwrap();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let listed = call(&host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    assert_eq!(listed["annotations"].as_array().map(Vec::len), Some(1));
    let drawing = workspace.active_document_id().unwrap();
    let scene = workspace.drawing_sheet_scene(drawing).unwrap();
    let texts: Vec<_> = scene.texts.iter().map(|it| it.text.as_str()).collect();
    for cell in ["Item", "Length", "Rail", "40"] {
        assert!(texts.contains(&cell), "{cell}: {texts:?}");
    }
}

/// OK of a new table comes before the click for its place.
#[test]
fn a_new_table_has_no_preview_until_it_has_a_place() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    create_document(&host, "drawing", "Empty");
    let create = ToolLaunchMode::Create;
    let started = workspace.start_command_in_repl("Drawing.GeneralTable", create);
    let panel = started.expect("a panel");
    assert!(panel.is_valid(), "OK is ready before the click: {panel:?}");
    assert!(workspace.drawing_tool_preview().unwrap().is_none());
    let placed = workspace.pick_on_drawing(ToolPick::Point2D([80.0, 220.0]));
    assert!(placed.error.is_empty(), "{placed:?}");
    let shown = workspace.drawing_tool_preview().unwrap().expect("a sheet");
    assert!(shown.texts.iter().any(|text| text.text == "Column 1"));
}

/// A drawing with two tables from the file "cuts.csv".
fn two_tables() -> Workspace<MemoryDocumentFiles> {
    let mut files = MemoryDocumentFiles::default();
    let rows = b"Item,Length\nRail,40\n".to_vec();
    files.insert("cuts.csv", rows).unwrap();
    let mut workspace = Workspace::new(files);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    create_document(&host, "drawing", "Cuts");
    for _ in 0..2 {
        table_panel(&mut workspace, "cuts.csv");
        workspace.commit_active_tool(false).unwrap();
    }
    workspace
}

#[test]
fn an_update_changes_all_tables_of_the_file_in_one_undo_step() {
    let mut workspace = two_tables();
    assert!(!workspace.is_sheet_table_outdated("TABLE"));
    assert!(workspace.update_sheet_table("OTHER").is_err());
    let newer = b"Item,Length\nRail,40\nPost,90\n".to_vec();
    workspace.files_mut().insert("cuts.csv", newer).unwrap();
    assert!(workspace.is_sheet_table_outdated("TABLE:2"));
    assert_eq!(workspace.update_sheet_table("TABLE").unwrap(), 2);
    assert!(!workspace.is_sheet_table_outdated("TABLE:2"));
    let rows = |workspace: &Workspace<MemoryDocumentFiles>| {
        let tables = workspace.sheet_tables().unwrap();
        let count = |table: &serde_json::Value| table["rows"].as_array().map(Vec::len);
        tables.iter().filter_map(count).collect::<Vec<_>>()
    };
    assert_eq!(rows(&workspace), [2, 2]);
    let drawing = workspace.active_document_id().unwrap();
    workspace.undo(drawing).unwrap();
    assert_eq!(rows(&workspace), [1, 1]);
}

#[test]
fn a_changed_table_replaces_the_table_with_its_name() {
    let mut workspace = two_tables();
    let mut table = workspace.sheet_tables().unwrap().remove(1);
    table["rows"][0]["cells"][0] = json!("Beam");
    workspace.change_sheet_table(table.clone()).unwrap();
    assert_eq!(workspace.sheet_tables().unwrap()[1], table);
    table["lineSpacing"] = json!(0);
    let refused = workspace.change_sheet_table(table).unwrap_err();
    assert!(refused.to_string().contains("line spacing"), "{refused}");
    // The two tables are at the same place, and the last one is in front.
    let found = workspace.sheet_table_at([82.0, 218.0]);
    assert_eq!(found.as_deref(), Some("TABLE:2"));
    assert_eq!(workspace.sheet_table_bounds("TABLE").unwrap()[0][0], 80.0);
}

#[test]
fn only_a_file_with_rows_becomes_the_source_of_the_panel() {
    let mut workspace = two_tables();
    let model = b"not a table".to_vec();
    workspace.files_mut().insert("block.opd", model).unwrap();
    let start = |workspace: &mut Workspace<MemoryDocumentFiles>| {
        workspace.start_command_in_repl("Drawing.GeneralTable", ToolLaunchMode::Create)
    };
    start(&mut workspace).unwrap();
    for path in ["block.opd", "missing.csv"] {
        let refused = workspace.give_source_to_table(path).unwrap_err();
        assert!(refused.to_string().contains(path), "{refused}");
    }
    let given = workspace.give_source_to_table("cuts.csv").unwrap();
    assert!(given.error.is_empty(), "{given:?}");
}
