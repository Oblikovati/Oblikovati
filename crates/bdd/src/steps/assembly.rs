// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly Cucumber steps exercising multi-document tab switching and real assembly
//! occurrence queries over the public `oblikovati-api` wire client against pinned `.oad` fixtures.

use crate::{
    input::InputChannelProvenance,
    steps::shell::{
        capture_and_verify_vulkan_frame, open_document_wire, open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, wire::ActivateDocumentArgs};

#[given(expr = "the saved fixtures {string} and {string} are open in the MCAD Software")]
fn given_two_assemblies_open(world: &mut BddWorld, first_rel: String, second_rel: String) {
    let first_id = open_pinned_in_live_window(world, &first_rel);
    let second_path = world
        .copy_pinned_fixture(&second_rel)
        .expect("copy pinned second assembly");
    open_document_wire(world, &second_path);
    activate_document_id(world, first_id);
}

#[given(expr = "{string} is active")]
fn given_named_document_active(world: &mut BddWorld, name: String) {
    let id = find_open_doc_id(world, &name);
    activate_document_id(world, id);
    assert_eq!(world.shell.active_document_id, Some(id));
}

#[when(expr = "the user selects the {string} document tab")]
fn when_select_document_tab(world: &mut BddWorld, name: String) {
    let id = find_open_doc_id(world, &name);
    activate_document_id(world, id);
}

#[then(expr = "{string} becomes active")]
fn then_named_document_active(world: &mut BddWorld, name: String) {
    let expected_id = find_open_doc_id(world, &name);
    let list = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list");
    let active = list
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("active document");
    assert_eq!(active.id, expected_id, "expected {name} to be active");
}

#[then("the viewport displays one component occurrence")]
fn then_viewport_displays_one_occurrence(world: &mut BddWorld) {
    let occs = world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences")
        .occurrences
        .unwrap_or_default();
    world.assembly.occurrence_names = occs.iter().map(|o| o.name.clone()).collect();
    assert_eq!(
        occs.len(),
        1,
        "expected 1 component occurrence, got {}",
        occs.len()
    );
    capture_and_verify_vulkan_frame(world, "assembly-occurrence");
}

#[then(expr = "the assembly browser lists {string}")]
fn then_assembly_browser_lists(world: &mut BddWorld, expected: String) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == &expected),
        "expected assembly browser to list {expected:?}, got {:?}",
        world.assembly.occurrence_names
    );
}

#[then("the viewport contains no model geometry")]
fn then_viewport_contains_no_model_geometry(world: &mut BddWorld) {
    let occs = world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences")
        .occurrences
        .unwrap_or_default();
    assert!(
        occs.is_empty(),
        "expected 0 occurrences in blank assembly, got {}",
        occs.len()
    );
    capture_and_verify_vulkan_frame(world, "assembly-empty");
}

#[then(expr = "the {string} document remains open")]
fn then_document_remains_open(world: &mut BddWorld, name: String) {
    let expected_id = find_open_doc_id(world, &name);
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.id == expected_id),
        "expected document {name:?} (id={expected_id}) to remain open"
    );
}

fn find_open_doc_id(world: &BddWorld, name: &str) -> u64 {
    world
        .shell
        .open_documents
        .iter()
        .find(|(n, _)| n == name || n.ends_with(name))
        .map(|(_, id)| *id)
        .unwrap_or_else(|| panic!("open document {name:?} not found"))
}

fn activate_document_id(world: &mut BddWorld, id: u64) {
    world
        .record_input(
            format!("documents.activate({id})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let reply = world
        .client()
        .expect("wire client")
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect("documents.activate");
    assert!(reply.ok, "documents.activate({id}) should return ok");
    world.shell.active_document_id = Some(id);
}
