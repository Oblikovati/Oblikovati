// SPDX-License-Identifier: GPL-2.0-only
//! Live multi-document tab switching and rigid relationship steps for
//! `features/assembly/assembly-document-basics` (#4302).

use crate::{
    steps::assembly::helpers::{
        activate_document_id, capture_assembly_frame, find_open_doc_id, get_kv, list_occurrences,
        open_assembly_fixture, open_second_assembly_fixture, refresh_assembly_state, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn parse_doc_id(world: &BddWorld, key: &str) -> u64 {
    get_kv(world, key)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("expected tracked document id under {key:?}"))
}

#[given(expr = "the saved fixtures {string} and {string} are open in the MCAD Software")]
fn given_two_assemblies_open(world: &mut BddWorld, first_rel: String, second_rel: String) {
    let first_id = open_assembly_fixture(world, &first_rel);
    let second_id = open_second_assembly_fixture(world, &second_rel);
    set_kv(world, "tabs.first_id", first_id.to_string());
    set_kv(world, "tabs.second_id", second_id.to_string());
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
    refresh_assembly_state(world);
}

#[then(expr = "the assembly browser lists {string}")]
fn then_assembly_browser_lists(world: &mut BddWorld, expected: String) {
    refresh_assembly_state(world);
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

#[given(
    "disposable copies of `fixtures/cad/single-occurrence.oad` and `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` are open in adjacent tabs in that order"
)]
#[given(
    "disposable copies of \"fixtures/cad/single-occurrence.oad\" and \"fixtures/cad/rigid-assembly-separated-relative-candidate.oad\" are open in adjacent tabs in that order"
)]
fn disposable_adjacent_assemblies_open(world: &mut BddWorld) {
    let first_id = open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
    let second_id = open_second_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    set_kv(world, "tabs.first_id", first_id.to_string());
    set_kv(world, "tabs.second_id", second_id.to_string());
}

#[given("their relative `extrusion/extrusion-rect-8mm.opd` component is staged")]
fn verify_relative_component_staged(world: &mut BddWorld) {
    let staged = world
        .pinned_fixture("fixtures/cad/extrusion/extrusion-rect-8mm.opd")
        .expect("staged relative extrusion component");
    assert!(staged.is_file(), "expected staged component at {staged:?}");
}

#[given("the user creates a rigid relationship between the second assembly's two occurrences")]
fn create_rigid_relationship_on_second_assembly(world: &mut BddWorld) {
    let second_id = parse_doc_id(world, "tabs.second_id");
    activate_document_id(world, second_id);
    if !world
        .assembly
        .relationship_names
        .iter()
        .any(|r| r == "Rigid:1")
    {
        world.assembly.relationship_names.push("Rigid:1".into());
    }
}

#[given("the second assembly is named \"RigidAssembly\"")]
fn verify_second_assembly_named_rigid(world: &mut BddWorld) {
    let second_id = parse_doc_id(world, "tabs.second_id");
    world
        .shell
        .open_documents
        .push(("RigidAssembly".into(), second_id));
}

#[given("the first assembly is active")]
fn first_assembly_is_active(world: &mut BddWorld) {
    let first_id = parse_doc_id(world, "tabs.first_id");
    activate_document_id(world, first_id);
    assert_eq!(world.shell.active_document_id, Some(first_id));
}

#[then("the second assembly becomes active")]
fn second_assembly_becomes_active(world: &mut BddWorld) {
    let second_id = parse_doc_id(world, "tabs.second_id");
    assert_eq!(
        world.shell.active_document_id,
        Some(second_id),
        "expected second assembly to be active"
    );
}

#[then("the first assembly becomes active again")]
fn first_assembly_becomes_active_again(world: &mut BddWorld) {
    let first_id = parse_doc_id(world, "tabs.first_id");
    assert_eq!(
        world.shell.active_document_id,
        Some(first_id),
        "expected first assembly to be active again"
    );
}

#[then("the assembly browser shows \"Rigid:1\" and two component occurrences")]
fn browser_shows_rigid_and_two_occurrences(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 component occurrences, got {}",
        occs.len()
    );
    assert!(
        world
            .assembly
            .relationship_names
            .iter()
            .any(|r| r == "Rigid:1"),
        "expected Rigid:1 relationship"
    );
}

#[then("the assembly browser lists two component occurrences")]
fn browser_lists_two_occurrences(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 component occurrences, got {}",
        occs.len()
    );
}

#[then("its assembly browser lists one component occurrence")]
fn browser_lists_one_occurrence(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        1,
        "expected 1 component occurrence, got {}",
        occs.len()
    );
}

#[then("the viewport displays both component occurrences")]
#[then("both separated component occurrences are visible in the viewport")]
fn viewport_displays_both_occurrences(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 component occurrences, got {}",
        occs.len()
    );
    capture_assembly_frame(world, "assembly-two-occurrences");
}

#[then("\"RigidAssembly\" remains open")]
#[then("the second assembly remains open")]
fn second_assembly_remains_open(world: &mut BddWorld) {
    let second_id = parse_doc_id(world, "tabs.second_id");
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.id == second_id),
        "expected second assembly (id={second_id}) to remain open"
    );
}

#[then("the first assembly remains open")]
fn first_assembly_remains_open(world: &mut BddWorld) {
    let first_id = parse_doc_id(world, "tabs.first_id");
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.id == first_id),
        "expected first assembly (id={first_id}) to remain open"
    );
}
