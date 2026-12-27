// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-browser-tree` (#4302).

use crate::{
    steps::assembly::helpers::{
        activate_document_id, assert_assembly_viewport_unchanged, assert_widget_absent,
        capture_assembly_frame, ensure_assembly_document, list_occurrences, open_assembly_fixture,
        open_second_assembly_fixture, record_assembly_viewport_baseline, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then};

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const BLANK_METRIC_ASSEMBLY_SRC: &str = "fixtures/cad/blank-metric-assembly.oad";

#[given("saved fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software")]
fn saved_single_occurrence_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        1,
        "expected 1 occurrence in single-occurrence.oad, got {}",
        occs.len()
    );
}

#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab"
)]
fn blank_metric_assembly_open_in_another_tab(world: &mut BddWorld) {
    let active_id = world
        .shell
        .active_document_id
        .expect("expected active assembly document");
    open_second_assembly_fixture(world, BLANK_METRIC_ASSEMBLY_SRC);
    activate_document_id(world, active_id);
}

#[given(regex = r"^the ([^\s]+:\d+) browser branch is collapsed$")]
fn occurrence_browser_branch_is_collapsed(world: &mut BddWorld, branch: String) {
    ensure_assembly_document(world);
    wait_for_widget(world, &branch);
    assert_widget_absent(world, "Model State: [Primary]");
    record_assembly_viewport_baseline(world);
    capture_assembly_frame(world, "occurrence-browser-tree-baseline");
}

#[then("the browser shows the occurrence's Representations branch")]
fn browser_shows_occurrence_representations_branch(world: &mut BddWorld) {
    wait_for_widget(world, "Representations");
}

#[then("the Representations branch shows Model State: [Primary]")]
fn representations_branch_shows_model_state_primary(world: &mut BddWorld) {
    wait_for_widget(world, "Model State: [Primary]");
}

#[then("the browser shows the occurrence's Origin branch")]
fn browser_shows_occurrence_origin_branch(world: &mut BddWorld) {
    wait_for_widget(world, "Origin");
}

#[then("the occurrence child rows are no longer shown")]
fn occurrence_child_rows_are_no_longer_shown(world: &mut BddWorld) {
    assert_widget_absent(world, "Model State: [Primary]");
}

#[then("the component remains unchanged in the viewport")]
fn component_remains_unchanged_in_viewport(world: &mut BddWorld) {
    assert_assembly_viewport_unchanged(world);
    let occs = list_occurrences(world);
    assert!(
        occs.iter().all(|o| o.visible),
        "expected component occurrence to remain visible, got {occs:?}"
    );
    capture_assembly_frame(world, "occurrence-browser-tree-unchanged");
}

#[then("no save prompt is shown")]
fn no_save_prompt_is_shown(world: &mut BddWorld) {
    assert_widget_absent(world, "Save changes");
}

#[then("another open document becomes active")]
fn another_open_document_becomes_active(world: &mut BddWorld) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    let active = docs
        .into_iter()
        .find(|d| d.active)
        .expect("expected another open document to become active");
    world.shell.active_document_id = Some(active.id);
}
