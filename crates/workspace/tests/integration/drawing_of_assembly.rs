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
fn drawing_of_two_blocks(host: &dyn Caller) -> u64 {
    let block = create_block_part(host, "Block", None);
    let saved = |name: &str| json!({ "newFullDocumentName": name });
    call(host, METHOD_DOCUMENTS_SAVE_AS, saved("block.opd"));
    create_document(host, "assembly", "Pair");
    place(host, block, "Block:1", at_x(0.0));
    place(host, block, "Block:2", at_x(5.0));
    call(host, METHOD_DOCUMENTS_SAVE_AS, saved("pair.oba"));
    let drawing = create_document(host, "drawing", "PairDrawing");
    let model = json!({"fullDocumentName": "pair.oba"});
    call(host, METHOD_DRAWING_SET_MODEL_REFERENCE, model);
    let view = json!({"name": "Front", "orientation": "front", "scale": 1.0,
        "centerXmm": 100.0, "centerYmm": 100.0});
    call(host, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    let list = json!({"name": "Parts", "xmm": 50.0, "ymm": 250.0});
    call(host, METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST, list);
    drawing
}

#[test]
fn a_drawing_of_an_assembly_shows_its_parts_list_and_its_views() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let drawing = drawing_of_two_blocks(&host);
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
