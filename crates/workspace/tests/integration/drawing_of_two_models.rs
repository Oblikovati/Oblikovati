// SPDX-License-Identifier: GPL-2.0-only
//! The views of one sheet show different models, and a drawing brings its models into memory (#4434).

use crate::{
    drawing_dimensions_follow::{block, front_view},
    host_caller::call,
    mass_rollup_host::create_document,
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::{MemoryDocumentFiles, PackageFileReader};
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;
use std::path::Path;

type Files = Workspace<MemoryDocumentFiles>;

/// A block 40 x 30 x 20 mm, and a drawing with its front view in `sheet.odd`.
fn drawing_of_block(workspace: &mut Files, guids: &mut SeqGuids) -> DocumentId {
    let host = WorkspaceHost::new(workspace, guids, "test");
    block(&host);
    front_view(&host);
    let name = json!({ "newFullDocumentName": "sheet.odd" });
    call(&host, METHOD_DOCUMENTS_SAVE_AS, name);
    workspace.active_document_id().unwrap()
}

/// A plate 10 x 10 mm in `plate.opd`.
fn plate(host: &dyn Caller) {
    create_document(host, "part", "Plate");
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let sketch = &sketch["sketchIndex"];
    let size = json!({"sketchIndex": sketch, "width": "10 mm", "height": "10 mm"});
    call(host, METHOD_SKETCH_RECTANGLE, size);
    let extrude = json!({"sketchIndex": sketch, "distance": "10 mm"});
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": extrude}),
    );
    let name = json!({ "newFullDocumentName": "plate.opd" });
    call(host, METHOD_DOCUMENTS_SAVE_AS, name);
}

fn width_of_view(workspace: &mut Files, view: &str) -> f64 {
    let drawing = workspace.active_document_id().unwrap();
    let scene = workspace.drawing_sheet_scene(drawing).unwrap();
    let shown = scene.views.iter().find(|(name, _)| name == view);
    let shown = shown.unwrap_or_else(|| panic!("no view {view:?}: {:?}", scene.defects));
    let (_, [low, high]) = shown;
    high[0] - low[0]
}

#[test]
fn a_second_base_view_shows_a_different_model() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let drawing = drawing_of_block(&mut workspace, &mut guids);
    let block_width = width_of_view(&mut workspace, "Front");
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    plate(&host);
    workspace.set_active_document(drawing).unwrap();

    let started = workspace.start_command_in_repl("Drawing.BaseView", ToolLaunchMode::Create);
    assert!(started.is_ok(), "{started:?}");
    for (field, value) in [("model", "plate.opd"), ("name", "Plate")] {
        let reply = workspace.edit_active_tool_field(field, PanelValue::Text(value.into()));
        assert!(reply.error.is_empty(), "{field}: {reply:?}");
    }
    workspace.commit_active_tool(false).unwrap();

    let plate_width = width_of_view(&mut workspace, "Plate");
    let kept = width_of_view(&mut workspace, "Front");
    assert!((kept - block_width).abs() < 1.0e-9, "{kept}"); // tol:weld
    assert!(
        (block_width - plate_width - 30.0).abs() < 1.0e-6,
        "{plate_width}"
    ); // tol:weld
}

/// The files of a workspace in a new workspace, as after a restart of the application.
fn restarted(workspace: &mut Files, without: &[&str]) -> Files {
    let mut files = MemoryDocumentFiles::default();
    for name in ["block.opd", "sheet.odd"] {
        if without.contains(&name) {
            continue;
        }
        let bytes = workspace.files_mut().read(Path::new(name)).unwrap();
        files.insert(name, bytes).unwrap();
    }
    Workspace::new(files)
}

#[test]
fn a_drawing_opens_its_model_behind_it() {
    let mut first = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    drawing_of_block(&mut first, &mut guids);
    let width = width_of_view(&mut first, "Front");

    let mut second = restarted(&mut first, &[]);
    let drawing = second.open_document("sheet.odd".as_ref(), "test", &mut guids);
    assert_eq!(second.active_document_id(), Some(drawing.unwrap()));
    let shown = width_of_view(&mut second, "Front");
    assert!((shown - width).abs() < 1.0e-9, "{shown}"); // tol:weld
}

#[test]
fn a_view_without_its_model_is_named_on_the_sheet_and_in_the_reply_of_a_save() {
    let mut first = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    drawing_of_block(&mut first, &mut guids);

    let mut second = restarted(&mut first, &["block.opd"]);
    let drawing = second
        .open_document("sheet.odd".as_ref(), "test", &mut guids)
        .unwrap();
    let scene = second.drawing_sheet_scene(drawing).unwrap();
    let told = format!("{:?}", scene.defects);
    assert!(
        told.contains("Front") && told.contains("block.opd"),
        "{told}"
    );

    let warnings = second.save_document(drawing, "test", &mut guids).unwrap();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].detail.contains("block.opd"), "{warnings:?}");
}
