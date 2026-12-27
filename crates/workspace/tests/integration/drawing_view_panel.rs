// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a view starts with values from the drawing, shows its result before OK, and follows
//! the view that it hangs from (#4434).

use crate::{
    drawing_dimensions_follow::{block, front_view},
    host_caller::call,
    mass_rollup_host::create_document,
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;
use std::path::Path;

type Files = Workspace<MemoryDocumentFiles>;

fn open(workspace: &mut Files, command: &str) {
    let started = workspace.start_command_in_repl(command, ToolLaunchMode::Create);
    assert!(started.is_ok(), "{started:?}");
}

fn value(workspace: &Files, field: &str) -> Option<PanelValue> {
    let tool = workspace.repl().active_tool()?;
    tool.commit_values().get(field).cloned()
}

fn view_count(workspace: &mut Files) -> usize {
    let drawing = workspace.active_document_id().unwrap();
    workspace.drawing_sheet_scene(drawing).unwrap().views.len()
}

#[test]
fn a_new_base_view_is_on_the_sheet_before_ok_and_in_the_drawing_after_it() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    block(&host);
    create_document(&host, "drawing", "Empty");

    open(&mut workspace, "Drawing.BaseView");
    let model = value(&workspace, "model");
    assert!(
        matches!(&model, Some(PanelValue::Text(path)) if path.ends_with("block.opd")),
        "{model:?}"
    );
    let shown = workspace.drawing_tool_preview().unwrap().unwrap();
    assert_eq!(shown.views.len(), 1);
    assert_eq!(view_count(&mut workspace), 0, "the drawing has not changed");

    workspace.commit_active_tool(false).unwrap();
    assert_eq!(view_count(&mut workspace), 1);
}

#[test]
fn a_model_that_was_never_saved_is_named_before_the_base_view() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let part = create_document(&host, "part", "Fresh");
    create_document(&host, "drawing", "Empty");
    let unsaved = workspace.unsaved_model_of_base_view();
    assert_eq!(unsaved.map(|id| id.raw()), Some(part));

    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    let name = json!({"newFullDocumentName": "fresh.opd"});
    call(&host, METHOD_DOCUMENTS_SAVE_AS, name);
    create_document(&host, "drawing", "Second");
    assert_eq!(workspace.unsaved_model_of_base_view(), None);
}

#[test]
fn a_projected_view_takes_the_scale_of_the_view_that_the_user_selects() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    block(&host);
    front_view(&host);
    let half = json!({
        "name": "Half", "orientation": "front", "scale": 0.5,
        "centerXmm": 200.0, "centerYmm": 100.0
    });
    call(&host, METHOD_DRAWING_VIEWS_ADD_BASE, half);

    open(&mut workspace, "Drawing.ProjectedView");
    for (parent, scale) in [("view:Half", "1:2"), ("view:Front", "1:1")] {
        let parent = PanelValue::Selection(vec![parent.into()]);
        let reply = workspace.edit_active_tool_field("parent", parent);
        assert!(reply.error.is_empty(), "{reply:?}");
        let expected = PanelValue::Text(scale.into());
        assert_eq!(value(&workspace, "scale"), Some(expected));
    }
    let reply = workspace.pick_on_drawing(ToolPick::Point2D([100.0, 200.0]));
    assert!(reply.error.is_empty(), "{reply:?}");
    let shown = workspace.drawing_tool_preview().unwrap().unwrap();
    assert_eq!(shown.views.len(), 3);
}

#[test]
fn a_file_goes_to_the_open_base_view_and_the_drawing_stays_in_front() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    block(&host);
    let drawing = create_document(&host, "drawing", "Empty");
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": "sheet.odd"}),
    );
    open(&mut workspace, "Drawing.BaseView");
    let cleared = workspace.edit_active_tool_field("model", PanelValue::Text(String::new()));
    assert!(cleared.error.is_empty(), "{cleared:?}");

    let block = Path::new("block.opd");
    let given = workspace.give_model_to_base_view(block, "test", &mut guids);
    assert!(given.unwrap().error.is_empty());
    let model = value(&workspace, "model");
    assert!(
        matches!(&model, Some(PanelValue::Text(path)) if path.ends_with("block.opd")),
        "{model:?}"
    );
    assert_eq!(
        workspace.active_document_id().map(|id| id.raw()),
        Some(drawing)
    );

    let sheet = Path::new("sheet.odd");
    let refused = workspace.give_model_to_base_view(sheet, "test", &mut guids);
    let cause = refused.unwrap_err().to_string();
    assert!(cause.contains("expected a part or an assembly"), "{cause}");
}
