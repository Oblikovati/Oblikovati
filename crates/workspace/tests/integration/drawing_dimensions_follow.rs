// SPDX-License-Identifier: GPL-2.0-only
//! A dimension on a drawing follows the part document, and one undo removes it (#4399).

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentId, SheetInk, SheetScene};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn values(host: &dyn Caller) -> Vec<f64> {
    let list = call(host, METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    let rows = list["dimensions"].as_array().cloned().unwrap_or_default();
    let value = |row: &Value| (row["valueMm"].as_f64().unwrap() * 1e6).round() / 1e6;
    rows.iter().map(value).collect()
}

/// A block 40 x 30 x 20 mm in a saved part.
pub(crate) fn block(host: &dyn Caller) -> [u64; 2] {
    let part = create_document(host, "part", "Block");
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"].clone();
    let size = json!({"sketchIndex": sketch, "width": "40 mm", "height": "30 mm"});
    call(host, METHOD_SKETCH_RECTANGLE, size);
    let extrude = json!({"sketchIndex": sketch, "distance": "20 mm"});
    let extrude = json!({"kind": "extrude", "args": extrude});
    let feature = call(host, METHOD_FEATURES_ADD, extrude);
    let name = json!({"newFullDocumentName": "block.opd"});
    call(host, METHOD_DOCUMENTS_SAVE_AS, name);
    [part, feature["id"].as_u64().unwrap()]
}

pub(crate) fn front_view(host: &dyn Caller) -> u64 {
    let drawing = create_document(host, "drawing", "BlockDrawing");
    let model = json!({"fullDocumentName": "block.opd"});
    call(host, METHOD_DRAWING_SET_MODEL_REFERENCE, model);
    let view = json!({
        "name": "Front", "orientation": "front", "scale": 1.0,
        "centerXmm": 100.0, "centerYmm": 100.0
    });
    call(host, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    drawing
}

#[test]
fn a_dimension_follows_the_part_document_and_one_undo_removes_it() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let [part, feature] = block(&host);
    let drawing = front_view(&host);
    let height = json!({
        "viewName": "Front", "type": "vertical", "x1": 120.0, "y1": 90.0, "x2": 120.0, "y2": 110.0
    });
    call(&host, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height);
    assert_eq!(values(&host), [20.0]);

    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    let taller = json!({"id": feature, "scalars": [{"index": 0, "value": "3.5"}]});
    call(&host, METHOD_FEATURES_EDIT, taller);
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": drawing}));
    assert_eq!(values(&host), [35.0]);

    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(values(&host).is_empty());
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(values(&host), [35.0]);
}

fn shown_sheet(workspace: &mut Workspace<MemoryDocumentFiles>, drawing: u64) -> SheetScene {
    let drawing = DocumentId::new(drawing).unwrap();
    workspace.drawing_sheet_scene(drawing).unwrap()
}

/// The sheet that the user sees now, with the length of its only dimension.
fn shown_length(workspace: &mut Workspace<MemoryDocumentFiles>, drawing: u64) -> Option<String> {
    let scene = shown_sheet(workspace, drawing);
    assert_eq!(scene.defects, []);
    let ink = SheetInk::Dimension;
    let mut texts = scene.texts.into_iter();
    texts.find_map(|text| (text.ink == ink).then_some(text.text))
}

#[test]
fn the_active_sheet_shows_the_views_and_the_dimensions_as_the_model_is_now() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let [part, feature] = block(&host);
    let drawing = front_view(&host);
    let height = json!({
        "viewName": "Front", "type": "vertical", "x1": 120.0, "y1": 90.0, "x2": 120.0, "y2": 110.0
    });
    call(&host, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height);
    assert_eq!(
        shown_length(&mut workspace, drawing).as_deref(),
        Some("20.00")
    );
    let scene = shown_sheet(&mut workspace, drawing);
    let corners = scene.views[0].1.map(|corner| corner.map(f64::round));
    assert_eq!(corners, [[80.0, 90.0], [120.0, 110.0]]);
    assert!(scene.curves.iter().all(|(view, _)| *view == 0));
    assert!(!scene.curves.is_empty());

    let id = DocumentId::new(drawing).unwrap();
    let before = workspace.drawing_sheet_revision(id);
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    let taller = json!({"id": feature, "scalars": [{"index": 0, "value": "3.5"}]});
    call(&host, METHOD_FEATURES_EDIT, taller);
    // The drawing is behind the part, and a window of its own can still show it.
    assert_ne!(workspace.drawing_sheet_revision(id), before);
    assert!(
        workspace
            .drawing_sheet_scene(DocumentId::new(part).unwrap())
            .is_err()
    );
    assert_eq!(
        shown_length(&mut workspace, drawing).as_deref(),
        Some("35.00")
    );
}
