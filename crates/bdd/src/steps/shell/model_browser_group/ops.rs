// SPDX-License-Identifier: GPL-2.0-only
//! Model browser step helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::shared::{
    assert_checkbox_unchecked, assert_no_modal_prompt, assert_ui_absent, assert_ui_contains_any,
    click_control, double_click_control, ensure_app_running, list_documents,
    open_fixture_doc as open_fixture, right_click_control, tap_key, type_live_text as type_text,
};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    wire::{CreateModelStateArgs, ModelTreeResult, SearchCommandsArgs},
};

const BLOCK_FIXTURE: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

pub(super) fn ensure_part_with_browser(world: &mut BddWorld) {
    ensure_app_running(world);
    if list_documents(world).is_empty() {
        open_fixture(world, BLOCK_FIXTURE);
    }
    let tree = model_tree(world);
    assert!(!tree.document.is_empty(), "expected active model tree");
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

/// The body can come back some frames after the click that shows it.
pub(super) fn assert_solid_visible(world: &BddWorld, context: &str) {
    crate::steps::shell::live_controls::eventually(context, || {
        let client = world.client()?;
        let listed = client.body().list(&EmptyObject::default());
        let bodies = listed.map_err(|cause| cause.to_string())?.bodies;
        let bodies = bodies.unwrap_or_default();
        let message = || format!("expected at least one visible solid body, got {bodies:?}");
        let is_shown = bodies.iter().any(|it| it.visible);
        is_shown.then_some(()).ok_or_else(message)
    });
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
