// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC, AccessKit, and native OS input helpers for model browser steps.

use crate::{a11y::collect_accessible_text, world::BddWorld};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CreateModelStateArgs, ModelTreeResult, OpenDocumentArgs, SearchCommandsArgs},
};

const BLOCK_FIXTURE: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

pub(super) fn ensure_app_running(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
    let version = world
        .client()
        .expect("wire client")
        .application()
        .api_version()
        .expect("application.apiVersion should succeed");
    assert!(
        !version.version.is_empty(),
        "expected non-empty API version"
    );
}

pub(super) fn ensure_part_with_browser(world: &mut BddWorld) {
    ensure_app_running(world);
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    if docs.is_empty() {
        open_fixture(world, BLOCK_FIXTURE);
    }
    let tree = model_tree(world);
    assert!(!tree.document.is_empty(), "expected active model tree");
}

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    ensure_app_running(world);
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: staged.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("documents.open should succeed");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
    info.id
}

pub(super) fn model_tree(world: &BddWorld) -> ModelTreeResult {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree should succeed")
}

pub(super) fn create_model_state(world: &mut BddWorld, name: &str) {
    world
        .client()
        .expect("wire client")
        .model_states()
        .create(&CreateModelStateArgs {
            name: name.to_owned(),
            ..Default::default()
        })
        .expect("modelStates.create should succeed");
}

pub(super) fn search_commands(world: &mut BddWorld, query: &str) {
    let res = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.to_owned(),
        })
        .expect("ui.search should succeed");
    world.shell.last_search_hits = res
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|entry| entry.display_name)
        .collect();
}

pub(super) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|err| panic!("click control {label:?}: {err}"));
}

pub(super) fn right_click_control(world: &mut BddWorld, label: &str) {
    world
        .right_click_widget(label)
        .unwrap_or_else(|err| panic!("right-click control {label:?}: {err}"));
}

pub(super) fn double_click_control(world: &mut BddWorld, label: &str) {
    world
        .double_click_widget(label)
        .unwrap_or_else(|err| panic!("double-click control {label:?}: {err}"));
}

pub(super) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|err| panic!("tap key {key:?}: {err}"));
}

pub(super) fn type_text(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|err| panic!("type text {text:?}: {err}"));
}

pub(super) fn assert_solid_visible(world: &BddWorld, context: &str) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.iter().any(|b| b.visible),
        "{context}: expected at least one visible solid body"
    );
}

pub(super) fn assert_model_states_at_least(world: &BddWorld, min: usize, context: &str) {
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list should succeed")
        .model_states
        .unwrap_or_default();
    assert!(
        states.len() >= min,
        "{context}: expected at least {min} model state(s), got {}",
        states.len()
    );
}

pub(super) fn assert_design_views_at_least(world: &BddWorld, min: usize, context: &str) {
    let views = world
        .client()
        .expect("wire client")
        .part_design_views()
        .list(&EmptyObject::default())
        .expect("partDesignViews.list should succeed")
        .views
        .unwrap_or_default();
    assert!(
        views.len() >= min,
        "{context}: expected at least {min} design view(s), got {}",
        views.len()
    );
}

pub(super) fn assert_ui_contains_any(world: &BddWorld, terms: &[&str], context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_lowercase();
    let matched = terms.iter().any(|term| text.contains(&term.to_lowercase()));
    assert!(
        matched,
        "{context}: expected one of {terms:?} in accessible UI tree, got {text:?}"
    );
}

pub(super) fn assert_ui_absent(world: &BddWorld, term: &str, context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_lowercase();
    assert!(
        !text.contains(&term.to_lowercase()),
        "{context}: expected {term:?} to be absent from accessible UI tree"
    );
}
