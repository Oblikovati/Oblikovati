// SPDX-License-Identifier: GPL-2.0-only
//! A drawing of an assembly shows its views and its parts list, on the display and in the DXF
//! file (#4399).

use crate::{
    host_caller::call,
    mass_rollup_host::{at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

/// Two blocks in a saved assembly, and a drawing with a front view and a parts list.
fn drawing_of_two_blocks(host: &dyn Caller) -> [u64; 3] {
    let block = create_block_part(host, "Block", None);
    let saved = |name: &str| json!({ "newFullDocumentName": name });
    call(host, METHOD_DOCUMENTS_SAVE_AS, saved("block.opd"));
    let pair = create_document(host, "assembly", "Pair");
    place(host, block, "Block:1", at_x(0.0));
    let second = place(host, block, "Block:2", at_x(5.0));
    call(host, METHOD_DOCUMENTS_SAVE_AS, saved("pair.oba"));
    let drawing = create_document(host, "drawing", "PairDrawing");
    let model = json!({"fullDocumentName": "pair.oba"});
    call(host, METHOD_DRAWING_SET_MODEL_REFERENCE, model);
    let view = json!({"name": "Front", "orientation": "front", "scale": 1.0,
        "centerXmm": 100.0, "centerYmm": 100.0});
    call(host, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    let list = json!({"name": "Parts", "xmm": 50.0, "ymm": 250.0});
    call(host, METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST, list);
    [drawing, pair, second]
}

#[test]
fn a_drawing_of_an_assembly_shows_its_parts_list_and_its_views() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let [drawing, ..] = drawing_of_two_blocks(&host);
    let name = format!("oblikovati_pair_{}.dxf", std::process::id());
    let path = std::env::temp_dir().join(name);
    let export = json!({ "path": path.to_string_lossy() });
    call(&host, METHOD_DRAWING_EXPORT_DXF, export);

    let drawing = DocumentId::new(drawing).unwrap();
    let scene = workspace.drawing_sheet_scene(drawing).unwrap();
    assert_eq!(scene.defects, []);
    let [low, high] = scene.views[0].1;
    // tol:test
    assert!((high[0] - low[0] - 70.0).abs() < 1e-6, "{low:?} {high:?}");
    let texts: Vec<_> = scene.texts.iter().map(|it| it.text.as_str()).collect();
    let file = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    for text in ["PART NUMBER", "block", "2", "Front  SCALE 1:1"] {
        assert!(texts.contains(&text), "{text}: {texts:?}");
        assert!(file.contains(&format!("\n1\n{text}\n")), "{text}: {file}");
    }
    assert!(file.contains("\n8\nVISIBLE\n"), "the views are in the file");
}

#[test]
fn a_dimension_of_an_assembly_follows_its_components_and_the_drawing_can_be_saved() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let [drawing, pair, second] = drawing_of_two_blocks(&host);
    let scene = workspace.drawing_sheet_scene(DocumentId::new(drawing).unwrap());
    let [low, high] = scene.unwrap().views[0].1;
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    // The width goes from a corner of the first block to a corner of the second one.
    let width = json!({"viewName": "Front", "type": "horizontal",
        "x1": low[0], "y1": low[1], "x2": high[0], "y2": low[1]});
    call(&host, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, width);
    assert_eq!(shown_width(&host), 70.0);

    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": pair}));
    let moved = json!({"id": second, "transform": at_x(6.0)});
    call(&host, METHOD_ASSEMBLY_TRANSFORM, moved);
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": drawing}));
    assert_eq!(shown_width(&host), 80.0);

    let name = json!({ "newFullDocumentName": "pair_sheet.odd" });
    let saved = call(&host, METHOD_DOCUMENTS_SAVE_AS, name);
    assert!(
        saved["warnings"].as_array().is_none_or(Vec::is_empty),
        "{saved}"
    );
}

#[test]
fn a_view_of_an_assembly_does_not_show_a_hidden_component() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let [drawing, pair, second] = drawing_of_two_blocks(&host);
    call(&host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": pair}));
    let hidden = json!({"id": second, "visible": false});
    call(&host, METHOD_ASSEMBLY_SET_VISIBLE, hidden);
    let scene = workspace.drawing_sheet_scene(DocumentId::new(drawing).unwrap());
    let [low, high] = scene.unwrap().views[0].1;
    // tol:test
    assert!((high[0] - low[0] - 20.0).abs() < 1e-6, "{low:?} {high:?}");
}

fn shown_width(host: &dyn Caller) -> f64 {
    let list = call(host, METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    let value = list["dimensions"][0]["valueMm"].as_f64().unwrap();
    (value * 1e6).round() / 1e6
}
