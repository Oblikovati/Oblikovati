// SPDX-License-Identifier: GPL-2.0-only
//! Model browser step helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::shared::{
    assert_camera_valid, assert_checkbox_unchecked, assert_no_modal_prompt, assert_ui_absent,
    assert_ui_contains_any, click_control, double_click_control, ensure_app_running,
    list_documents, open_fixture_doc as open_fixture, right_click_control, tap_key,
    type_live_text as type_text,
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
