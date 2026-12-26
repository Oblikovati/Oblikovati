// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests proving `Assembly.Replace` slice commit receives `"occurrence"` and
//! `Assembly.Place` relinks cross-document references.

use crate::{
    host_caller::{call, call_err, kept_path},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::{METHOD_ASSEMBLY_PLACE, METHOD_ASSEMBLY_REPLACE};
use oblikovati_command_core::{PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;
use std::{collections::BTreeMap, path::Path};

fn setup_two_parts_and_assembly() -> (
    Workspace<MemoryDocumentFiles>,
    DocumentId,
    DocumentId,
    DocumentId,
) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let part1 = ws
        .create_document(DocumentKind::Part, "PartA", "0.170.0", &mut guids)
        .unwrap();
    let part2 = ws
        .create_document(DocumentKind::Part, "PartB", "0.170.0", &mut guids)
        .unwrap();
    let asm = ws
        .create_document(DocumentKind::Assembly, "TopAsm", "0.170.0", &mut guids)
        .unwrap();
    (ws, part1, part2, asm)
}

fn place_values(part: DocumentId, grounded: bool) -> BTreeMap<String, PanelValue> {
    BTreeMap::from([
        (
            "component_path".into(),
            PanelValue::Text(part.raw().to_string()),
        ),
        ("grounded".into(), PanelValue::Toggle(grounded)),
    ])
}

fn pick_and_replace(
    ws: &mut Workspace<MemoryDocumentFiles>,
    occ_id: u64,
    part2: DocumentId,
) -> String {
    ws.start_command_in_repl("Assembly.Replace", ToolLaunchMode::Create)
        .unwrap();
    let pick = ToolPick::Entity {
        id: occ_id.to_string(),
        role: "occ".into(),
    };
    let tool = ws.repl_mut().active_tool_mut().unwrap();
    let _ = tool.on_viewport_pick(pick);
    let rep = PanelValue::Text(part2.raw().to_string());
    let _ = ws.edit_active_tool_field("replacement_path", rep);
    ws.commit_active_tool(false).unwrap()
}

fn first_occ_id(ws: &Workspace<MemoryDocumentFiles>, asm: DocumentId) -> u64 {
    ws.document(asm)
        .unwrap()
        .as_assembly()
        .unwrap()
        .document()
        .occurrences()[0]
        .session_id
}

fn has_dep(ws: &Workspace<MemoryDocumentFiles>, source: DocumentId, consumer: DocumentId) -> bool {
    ws.dependencies()
        .edges()
        .iter()
        .any(|e| e.source == source && e.consumer == consumer)
}

#[test]
fn assembly_replace_slice_commit_receives_occurrence_selector_and_succeeds() {
    let (mut ws, part1, part2, asm) = setup_two_parts_and_assembly();
    ws.commit_assembly_panel_values("Assembly.Place", &place_values(part1, true))
        .unwrap();
    let occ_id = first_occ_id(&ws, asm);
    let msg = pick_and_replace(&mut ws, occ_id, part2);
    assert!(msg.contains("Replaced"), "unexpected message: {msg}");
    let doc = ws.document(asm).unwrap().as_assembly().unwrap().document();
    assert_eq!(
        doc.occurrences()[0].component,
        format!("doc:{}", part2.raw())
    );
    assert!(has_dep(&ws, part2, asm));
}

#[test]
fn assembly_place_panel_commit_relinks_document_references() {
    let (mut ws, part1, _, asm) = setup_two_parts_and_assembly();
    ws.commit_assembly_panel_values("Assembly.Place", &place_values(part1, true))
        .unwrap();
    assert!(
        has_dep(&ws, part1, asm),
        "expected dependency edge part1 -> asm after Assembly.Place"
    );
    let doc = ws.document(asm).unwrap().as_assembly().unwrap().document();
    assert!(doc.occurrences()[0].grounded);
}

fn ws_with_guids() -> (Workspace<MemoryDocumentFiles>, SeqGuids) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    ws.set_guid_source(SeqGuids::default());
    (ws, SeqGuids::default())
}

fn save_doc(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut SeqGuids,
    kind: DocumentKind,
    path: &str,
    close: bool,
) -> DocumentId {
    let name = Path::new(path).file_stem().unwrap().to_str().unwrap();
    let id = ws.create_document(kind, name, "0.170.0", guids).unwrap();
    ws.save_document_as(id, Path::new(path), "0.170.0", guids)
        .unwrap();
    if close {
        ws.close_document(id, false).unwrap();
    }
    id
}

fn new_asm(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut SeqGuids) -> DocumentId {
    ws.create_document(DocumentKind::Assembly, "TopAsm", "0.170.0", guids)
        .unwrap()
}

fn path_values(key: &str, path: &str) -> BTreeMap<String, PanelValue> {
    BTreeMap::from([(key.into(), PanelValue::Text(path.into()))])
}

fn place_path(ws: &mut Workspace<MemoryDocumentFiles>, path: &str) {
    let vals = path_values("component_path", path);
    ws.commit_assembly_panel_values("Assembly.Place", &vals)
        .unwrap();
}

fn replace_occ_path(ws: &mut Workspace<MemoryDocumentFiles>, asm: DocumentId, path: &str) {
    let mut rep = path_values("replacement_path", path);
    let occ = first_occ_id(ws, asm).to_string();
    rep.insert("occurrence".into(), PanelValue::Selection(vec![occ]));
    ws.commit_assembly_panel_values("Assembly.Replace", &rep)
        .unwrap();
}

fn first_component(ws: &Workspace<MemoryDocumentFiles>, asm: DocumentId) -> String {
    let doc = ws.document(asm).unwrap().as_assembly().unwrap().document();
    doc.occurrences()[0].component.clone()
}

#[test]
fn assembly_place_opens_evaluates_and_persists_durable_part_path() {
    let (mut ws, mut guids) = ws_with_guids();
    save_doc(&mut ws, &mut guids, DocumentKind::Part, "/mem/a.opd", true);
    let asm = new_asm(&mut ws, &mut guids);
    place_path(&mut ws, "/mem/a.opd");
    assert_eq!(ws.active_document_id(), Some(asm));
    assert_eq!(first_component(&ws, asm), kept_path("/mem/a.opd"));
    assert_eq!(ws.evaluate_assembly(asm).unwrap().occurrences().len(), 1);
}

#[test]
fn assembly_replace_resolves_open_component_file_path_and_relinks() {
    let (mut ws, mut guids) = ws_with_guids();
    save_doc(&mut ws, &mut guids, DocumentKind::Part, "/mem/a.opd", true);
    let open_b = save_doc(&mut ws, &mut guids, DocumentKind::Part, "/mem/b.opd", false);
    let asm = new_asm(&mut ws, &mut guids);
    place_path(&mut ws, "/mem/a.opd");
    replace_occ_path(&mut ws, asm, "/mem/b.opd");
    assert_eq!(first_component(&ws, asm), kept_path("/mem/b.opd"));
    assert!(has_dep(&ws, open_b, asm));
    assert_eq!(ws.evaluate_assembly(asm).unwrap().occurrences().len(), 1);
}

#[test]
fn assembly_place_evaluates_unloaded_sub_assembly_and_resolves_relative_path() {
    let (mut ws, mut guids) = ws_with_guids();
    save_doc(
        &mut ws,
        &mut guids,
        DocumentKind::Part,
        "/proj/leaf.opd",
        true,
    );
    let sub = save_asm(&mut ws, &mut guids, "/proj/sub.oad");
    place_path(&mut ws, "leaf.opd");
    ws.save_document(sub, "0.170.0", &mut guids).unwrap();
    ws.close_document(sub, false).unwrap();
    let top = save_asm(&mut ws, &mut guids, "/proj/top.oad");
    place_path(&mut ws, "sub.oad");
    assert_eq!(ws.evaluate_assembly(top).unwrap().occurrences().len(), 1);
}

fn assert_place_err(ws: &mut Workspace<MemoryDocumentFiles>, bad: &str) {
    let vals = path_values("component_path", bad);
    assert!(
        ws.commit_assembly_panel_values("Assembly.Place", &vals)
            .is_err(),
        "expected err for {bad:?}"
    );
}

#[test]
fn assembly_place_rejects_empty_zero_missing_drawing_and_self_cycle() {
    let (mut ws, mut guids) = ws_with_guids();
    save_doc(
        &mut ws,
        &mut guids,
        DocumentKind::Drawing,
        "/mem/s.odw",
        true,
    );
    let asm = save_asm(&mut ws, &mut guids, "/mem/t.oad");
    for bad in ["", "0", "/mem/missing.opd", "/mem/s.odw", "/mem/t.oad"] {
        assert_place_err(&mut ws, bad);
    }
    assert_place_err(&mut ws, &asm.raw().to_string());
    assert_eq!(ws.active_document_id(), Some(asm));
}

fn save_asm(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut SeqGuids,
    path: &str,
) -> DocumentId {
    save_doc(ws, guids, DocumentKind::Assembly, path, false)
}

#[test]
fn command_repl_place_ground_and_replace_accept_paths_and_commit() {
    let (mut ws, mut guids) = ws_with_guids();
    save_doc(&mut ws, &mut guids, DocumentKind::Part, "/mem/a.opd", true);
    save_doc(&mut ws, &mut guids, DocumentKind::Part, "/mem/b.opd", true);
    let asm = new_asm(&mut ws, &mut guids);
    assert!(
        ws.submit_command_line("PLACE /mem/a.opd GROUND DONE")
            .error
            .is_empty()
    );
    let cmd = format!("REPLACE {} /mem/b.opd DONE", first_occ_id(&ws, asm));
    assert!(ws.submit_command_line(&cmd).error.is_empty());
    assert_eq!(first_component(&ws, asm), kept_path("/mem/b.opd"));
    let doc = ws.document(asm).unwrap().as_assembly().unwrap().document();
    assert!(doc.occurrences()[0].grounded);
}

fn save_asm_with_ref(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut SeqGuids,
    path: &str,
    child_ref: &str,
) {
    let id = save_asm(ws, guids, path);
    let _ = ws
        .edit_assembly(id, "Seed", |doc| {
            doc.place_occurrence("C:1", child_ref, oblikovati_assembly::identity_transform())
        })
        .unwrap();
    ws.save_document(id, "0.170.0", guids).unwrap();
    ws.close_document(id, false).unwrap();
}

#[test]
fn assembly_place_rejects_unloaded_multihop_cycle_without_leaking_docs() {
    let (mut ws, mut guids) = ws_with_guids();
    save_asm_with_ref(&mut ws, &mut guids, "/cyc/sub2.oad", "top.oad");
    save_asm_with_ref(&mut ws, &mut guids, "/cyc/sub1.oad", "sub2.oad");
    let top = save_asm(&mut ws, &mut guids, "/cyc/top.oad");
    let before_count = ws.documents().len();
    assert_place_err(&mut ws, "sub1.oad");
    assert_eq!(ws.documents().len(), before_count);
    assert_eq!(ws.active_document_id(), Some(top));
}

#[test]
fn assembly_place_relinks_before_downstream_refresh_evaluates_consumers() {
    let (mut ws, mut guids) = ws_with_guids();
    save_doc(&mut ws, &mut guids, DocumentKind::Part, "/rel/p.opd", true);
    let sub = save_asm(&mut ws, &mut guids, "/rel/sub.oad");
    let top = save_asm(&mut ws, &mut guids, "/rel/top.oad");
    place_path(&mut ws, "sub.oad");
    ws.set_active_document(sub).unwrap();
    place_path(&mut ws, "p.opd");
    let sub_snap = ws.dependencies().assembly_snapshot(sub).unwrap();
    assert_eq!(sub_snap.occurrences().len(), 1);
    assert!(ws.dependencies().assembly_snapshot(top).is_some());
}

fn eye16() -> [f64; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn wire_place_args(doc: DocumentId, name: &str) -> serde_json::Value {
    json!({"document": doc.raw(), "name": name, "transform": eye16()})
}

#[test]
fn wire_place_and_replace_persist_durable_paths_and_reject_invalid_or_cyclic() {
    let (mut ws, mut guids) = ws_with_guids();
    let p1 = save_doc(&mut ws, &mut guids, DocumentKind::Part, "/w/p1.opd", false);
    let p2 = save_doc(&mut ws, &mut guids, DocumentKind::Part, "/w/p2.opd", false);
    let drw = save_doc(
        &mut ws,
        &mut guids,
        DocumentKind::Drawing,
        "/w/s.odw",
        false,
    );
    let asm = save_asm(&mut ws, &mut guids, "/w/top.oad");
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
        let occ_id = call(&host, METHOD_ASSEMBLY_PLACE, wire_place_args(p1, "P1:1"))["occurrence"]
            ["id"]
            .as_u64()
            .unwrap();
        let _ = call_err(&host, METHOD_ASSEMBLY_PLACE, wire_place_args(asm, "Self"));
        let _ = call_err(&host, METHOD_ASSEMBLY_PLACE, wire_place_args(drw, "Drw"));
        let _ = call(
            &host,
            METHOD_ASSEMBLY_REPLACE,
            json!({"id": occ_id, "document": p2.raw()}),
        );
    }
    assert_eq!(first_component(&ws, asm), kept_path("/w/p2.opd"));
    assert!(ws.dependencies().part_snapshot(p2).is_some());
}
