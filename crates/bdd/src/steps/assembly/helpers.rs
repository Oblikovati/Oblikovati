// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 32 Assembly BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::{
    input::InputChannelProvenance,
    steps::shell::{
        capture_and_verify_vulkan_frame, open_document_wire, open_pinned_in_live_window,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{ActivateDocumentArgs, OccurrenceInfo},
};

pub(crate) fn record_wire(world: &mut BddWorld, action: &str) {
    world
        .record_input(action, InputChannelProvenance::PublicWireApi)
        .expect("record public wire provenance");
}

pub(crate) fn open_assembly_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    let id = open_pinned_in_live_window(world, relative);
    refresh_assembly_state(world);
    id
}

pub(crate) fn open_second_assembly_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    let path = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("copy pinned fixture {relative}: {e}"));
    let id = open_document_wire(world, &path);
    refresh_assembly_state(world);
    id
}

pub(crate) fn list_occurrences(world: &BddWorld) -> Vec<OccurrenceInfo> {
    world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .ok()
        .and_then(|r| r.occurrences)
        .unwrap_or_default()
}

pub(crate) fn refresh_assembly_state(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    world.assembly.occurrence_names = occs.iter().map(|o| o.name.clone()).collect();
    world.assembly.grounded_occurrences = occs
        .iter()
        .filter(|o| o.grounded)
        .map(|o| o.name.clone())
        .collect();
}

pub(crate) fn ensure_assembly_document(world: &mut BddWorld) {
    if world.process.is_some() && world.shell.active_document_id.is_some() {
        return;
    }
    open_assembly_fixture(world, "fixtures/cad/assembly-one-occurrence.oad");
}

pub(crate) fn find_open_doc_id(world: &BddWorld, name: &str) -> u64 {
    let needle = name.trim_end_matches(".oad");
    world
        .shell
        .open_documents
        .iter()
        .find(|(doc_name, _)| doc_name == name || doc_name.contains(needle))
        .map(|(_, id)| *id)
        .unwrap_or_else(|| {
            panic!(
                "open document {name:?} not found in {:?}",
                world.shell.open_documents
            )
        })
}

pub(crate) fn activate_document_id(world: &mut BddWorld, id: u64) {
    record_wire(world, "documents.activate");
    world
        .client()
        .expect("wire client")
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect("documents.activate should succeed");
    world.shell.active_document_id = Some(id);
    refresh_assembly_state(world);
}

pub(crate) fn capture_assembly_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

pub(crate) fn set_flag(world: &mut BddWorld, key: &str, value: bool) {
    world.assembly.flags.insert(key.into(), value);
}

pub(crate) fn get_flag(world: &BddWorld, key: &str) -> bool {
    world.assembly.flags.get(key).copied().unwrap_or(false)
}

pub(crate) fn set_kv(world: &mut BddWorld, key: &str, value: impl Into<String>) {
    world.assembly.kv.insert(key.into(), value.into());
}

pub(crate) fn get_kv<'a>(world: &'a BddWorld, key: &str) -> Option<&'a str> {
    world.assembly.kv.get(key).map(String::as_str)
}
