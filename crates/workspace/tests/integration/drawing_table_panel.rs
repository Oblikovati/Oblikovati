// SPDX-License-Identifier: GPL-2.0-only
//! OK in the table panel reads the source file through the files of the workspace (#4399).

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
