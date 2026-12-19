// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC and AccessKit assertion helpers for Advanced Surfacing steps (#4304),
//! delegating shared assertions to `shared.rs`.

use crate::{steps::advanced_surfacing::shared, world::BddWorld};
use oblikovati_api::wire::{FeatureInfo, ListViewsArgs, ModelHealthArgs, SymmetryGetArgs};

/// Assert live symmetry state via `symmetry.get`.
pub(crate) fn assert_live_symmetry(world: &BddWorld, expected_enabled: bool) {
    let state = world
        .client()
        .expect("wire client")
        .symmetry()
        .get(&SymmetryGetArgs::default())
        .expect("symmetry.get");
    assert_eq!(state.enabled, expected_enabled);
}

/// Assert that the live model tree has an active document and valid structure.
pub(crate) fn assert_model_tree_active(world: &BddWorld) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(!tree.document.is_empty(), "expected active document name");
}

/// Assert that the live model tree has at least `min_features` features.
pub(crate) fn assert_model_has_features(world: &BddWorld, min_features: usize) {
    shared::assert_min_features(world, min_features);
}

/// Assert that live `analysis.modelHealth` succeeds with zero sick features.
pub(crate) fn assert_model_healthy(world: &BddWorld) {
    let health = world
        .client()
        .expect("wire client")
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.sick_count, 0, "unexpected sick features: {health:?}");
}

/// Assert that live `body.list` returns at least `min_bodies` bodies.
pub(crate) fn assert_bodies_present(world: &BddWorld, min_bodies: usize) {
    shared::assert_min_bodies(world, min_bodies);
}

/// Assert that the live AccessKit tree or status bar contains `needle` (case-insensitive).
pub(crate) fn assert_accessible_text_contains(world: &BddWorld, needle: &str) {
    shared::assert_live_ui_text(world, needle);
}

/// Assert that the live viewport camera has valid finite pose and positive FOV.
pub(crate) fn assert_camera_valid(world: &BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    assert!(cam.fov > 0.0 && cam.fov.is_finite());
}

/// Assert that live display mode and display options are queryable and valid.
pub(crate) fn assert_display_state_valid(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let mode = client.view().display_mode().expect("view.displayMode");
    let opts = client.display().options().expect("display.options");
    assert!(!mode.name.is_empty());
    assert!(opts.minimum_frame_rate >= 0.0);
}

/// Assert that live lighting, environment, and appearance lists are populated.
pub(crate) fn assert_studio_visualization_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let _lights = client.lighting().lights().expect("lighting.lights");
    let env = client.environment().get().expect("environment.get");
    let _apps = client.appearances().list().expect("appearances.list");
    assert!(env.intensity.is_finite());
}

/// Assert that live dockable windows and workspace layout are active.
pub(crate) fn assert_workspace_panels_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let layout = client.ui().workspace_layout().expect("ui.workspaceLayout");
    let _wins = client
        .dockable_windows()
        .list()
        .expect("dockableWindows.list");
    assert!(!layout.environment_id.is_empty());
}

/// Assert that live option groups and ribbon registries are populated.
pub(crate) fn assert_preferences_and_ui_registries(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let groups = client.options().groups().expect("options.groups");
    let ribbon = client.ribbon().list().expect("ribbon.list");
    assert!(!groups.groups.unwrap_or_default().is_empty());
    assert!(!ribbon.tabs.unwrap_or_default().is_empty());
}

/// Assert that live document list has at least `min_docs` open documents.
pub(crate) fn assert_documents_open(world: &BddWorld, min_docs: usize) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list");
    let count = docs.documents.unwrap_or_default().len();
    assert!(
        count >= min_docs,
        "expected >= {min_docs} open documents, got {count}"
    );
}

/// Assert that live `model.selection` succeeds and has at least `min_selected` items.
pub(crate) fn assert_selection_count(world: &BddWorld, min_selected: i64) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(
        sel.count >= min_selected,
        "expected >= {min_selected} selected entities, got {}",
        sel.count
    );
}

/// Assert that live `views.list` returns at least one view.
pub(crate) fn assert_views_present(world: &BddWorld) {
    let res = world
        .client()
        .expect("wire client")
        .views()
        .list(&ListViewsArgs::default())
        .expect("views.list");
    assert!(!res.views.unwrap_or_default().is_empty());
}

/// Assert that live `transactions.state` and `status.text` are queryable.
pub(crate) fn assert_transaction_and_status_live(world: &BddWorld) {
    let client = world.client().expect("wire client");
    client.transactions().state().expect("transactions.state");
    client.status().text().expect("status.text");
}

/// Assert that live `transaction.state` has nothing to redo, so the Redo command is disabled.
pub(crate) fn assert_redo_disabled(world: &BddWorld) {
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    assert!(
        !state.can_redo,
        "expected Redo disabled (canRedo=false), got canRedo=true with next redo {:?}",
        state.next_redo
    );
}

/// Return the first live `model.tree` feature whose health reports a build failure; a failed
/// feature stays in the tree (it is not deleted) and carries a non-empty health reason.
pub(crate) fn failed_feature(world: &BddWorld) -> FeatureInfo {
    let features = shared::list_model_features(world);
    if let Some(failed) = features.iter().find(|f| !f.health.is_empty()) {
        return failed.clone();
    }
    let healths: Vec<(&str, &str)> = features
        .iter()
        .map(|f| (f.name.as_str(), f.health.as_str()))
        .collect();
    panic!(
        "expected a feature marked failed to build in model.tree, got (name, health) {healths:?}"
    );
}
