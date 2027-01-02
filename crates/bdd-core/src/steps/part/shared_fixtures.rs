// SPDX-License-Identifier: GPL-2.0-only
//! Shared live Part document, fixture, sketch, and primitive solid setup helpers (#4305).

use crate::world::BddWorld;
use oblikovati_api::wire::{ActivateDocumentArgs, CreateDocumentArgs};

/// Ensure a live `oblikovati` process is running with an active Part document.
pub fn ensure_live_part(world: &mut BddWorld) {
    if world.process.is_none() {
        new_part(world);
        return;
    }
    let client = world.client().expect("wire client");
    let open = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    if open
        .iter()
        .any(|doc| doc.active && doc.type_.eq_ignore_ascii_case("part"))
    {
        return;
    }
    if let Some(part) = open
        .iter()
        .find(|doc| doc.type_.eq_ignore_ascii_case("part"))
    {
        client
            .documents()
            .activate(&ActivateDocumentArgs { id: part.id })
            .expect("documents.activate(part)");
        world.shell.active_document_id = Some(part.id);
        world.sketch.active_sketch_index = None;
        return;
    }
    new_part(world);
}

/// Make an empty Part document the active document.
pub fn new_part(world: &mut BddWorld) {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let created = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "BddPart".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    world.shell.active_document_id = Some(created.id);
    world.sketch.active_sketch_index = None;
}
