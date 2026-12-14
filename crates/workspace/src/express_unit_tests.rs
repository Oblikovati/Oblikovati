// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Express assembly producer-digest validation and `documents.loadFull` (#3964, #3966).

use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use oblikovati_api::{
    client::Caller,
    wire::{
        DocumentInfo, LoadFullDocumentArgs, METHOD_DOCUMENTS_LOAD_FULL, METHOD_DOCUMENTS_OPEN,
        OpenDocumentArgs,
    },
};
use oblikovati_assembly::{
    AssemblyLoadMode, AssemblyOccurrenceRecipe, SavedAssemblyTriangle, SavedAssemblyView,
};
use oblikovati_foundation::{DocumentGuid, DocumentKind, GuidSource, IdentityTransitionError};
use std::path::Path;

struct SeqGuids(u64);
impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        format!("4f424c4b-5654-4000-8000-{:012x}", self.0)
            .parse()
            .map_err(|e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            })
    }
}

fn sample_express_view(
    producer_digest: String,
    occ: AssemblyOccurrenceRecipe,
) -> SavedAssemblyView {
    SavedAssemblyView {
        version: SavedAssemblyView::VERSION,
        occurrences: vec![occ],
        sources: Vec::new(),
        catalog_digest: "b".repeat(64),
        producer_digest,
        chord_error: 0.05,
        angular_error: 0.25,
        triangles: vec![SavedAssemblyTriangle {
            positions: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            color: [0.6, 0.7, 0.8, 1.0],
            face_index: Some(0),
        }],
    }
}

fn stage_express_assembly_with_part(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut SeqGuids,
    producer_digest: String,
) -> String {
    let part_id = ws
        .create_document(DocumentKind::Part, "Bracket", "0.170.0", guids)
        .unwrap();
    ws.save_document_as(part_id, Path::new("/mem/bracket.opd"), "0.170.0", guids)
        .unwrap();
    ws.close_document(part_id, true).unwrap();

    let asm_id = ws
        .create_document(DocumentKind::Assembly, "TopAsm", "0.170.0", guids)
        .unwrap();
    let identity = vec![
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    ws.edit_assembly(asm_id, "Place and stage Express view", |asm| {
        asm.place_occurrence("Bracket:1", "bracket.opd", identity)?;
        let occ = asm.occurrences()[0].clone();
        let view = sample_express_view(producer_digest, occ);
        asm.set_express_view(Some(view))
    })
    .unwrap();
    ws.save_document_as(asm_id, Path::new("/mem/top.oad"), "0.170.0", guids)
        .unwrap();
    ws.close_document(asm_id, true).unwrap();
    "/mem/top.oad".into()
}

#[test]
fn express_open_rejects_mismatched_producer_before_registering_document() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(1);
    let path = stage_express_assembly_with_part(&mut ws, &mut guids, "a".repeat(64));

    ws.set_producer_digest_provider(|| Ok("f".repeat(64)));
    let err = ws
        .open_document_with_options(Path::new(&path), true, "0.170.0", &mut guids)
        .unwrap_err();
    assert!(err.to_string().contains("producerDigest"), "{err}");
    assert!(
        ws.documents().is_empty(),
        "rejected Express open must not register document"
    );
}

#[test]
fn express_open_and_load_full_wire_roundtrip_upgrades_to_full_mode() {
    let digest = "c".repeat(64);
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(10);
    let path = stage_express_assembly_with_part(&mut ws, &mut guids, digest.clone());
    ws.set_producer_digest_provider(move || Ok(digest.clone()));

    let open_bytes = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
        let req = serde_json::to_vec(&OpenDocumentArgs {
            full_document_name: path,
            visible: true,
            express: true,
            ..Default::default()
        })
        .unwrap();
        host.call(METHOD_DOCUMENTS_OPEN, &req).unwrap()
    };
    let opened: DocumentInfo = serde_json::from_slice(&open_bytes).unwrap();
    assert!(opened.express, "Express open must report express=true");
    assert_eq!(
        ws.documents().len(),
        1,
        "Express open must not load child documents"
    );
    let asm_id = oblikovati_foundation::DocumentId::new(opened.id).unwrap();
    assert_eq!(
        ws.dependencies()
            .assembly_snapshot(asm_id)
            .unwrap()
            .load_mode(),
        AssemblyLoadMode::Express
    );

    let full_bytes = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
        let req = serde_json::to_vec(&LoadFullDocumentArgs { id: opened.id }).unwrap();
        host.call(METHOD_DOCUMENTS_LOAD_FULL, &req).unwrap()
    };
    let loaded: DocumentInfo = serde_json::from_slice(&full_bytes).unwrap();
    assert!(
        !loaded.express,
        "documents.loadFull must clear express mode"
    );
    assert!(!ws.is_express_document(asm_id));
    assert_eq!(
        ws.documents().len(),
        2,
        "loadFull must load referenced child part"
    );
    assert_eq!(
        ws.dependencies()
            .assembly_snapshot(asm_id)
            .unwrap()
            .load_mode(),
        AssemblyLoadMode::Full
    );
}
