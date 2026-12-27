// SPDX-License-Identifier: GPL-2.0-only
//! Domain-specific black-box wire and AccessKit verification helpers for `steps/shell/` (#4429).

use crate::{
    a11y::collect_accessible_text,
    steps::{expect, shell::live_controls::await_control},
    world::BddWorld,
};
use oblikovati_api::{json::EmptyObject, types::ProjectionTypeEnum, wire::DocumentInfo};

/// Assert the ribbon tab `tab_name` is selected in the live AccessKit tree.
pub(crate) fn ribbon_tab_selected(world: &BddWorld, tab_name: &str) {
    let tab = await_control(world, "tab", tab_name);
    assert!(
        tab.checked,
        "ribbon tab {tab_name:?}: expected selected/checked, got {tab:?}"
    );
}

/// Assert the live wire ribbon exposes every panel name in `panels`.
pub(crate) fn ribbon_has_panels(world: &BddWorld, panels: &[&str]) {
    let tabs = world
        .client()
        .expect("wire client")
        .ribbon()
        .list()
        .expect("ribbon.list")
        .tabs
        .unwrap_or_default();
    let names: Vec<String> = tabs
        .into_iter()
        .flat_map(|t| t.panels.unwrap_or_default())
        .map(|p| p.name.to_ascii_lowercase())
        .collect();
    for panel in panels {
        assert!(
            names.iter().any(|n| n.contains(&panel.to_ascii_lowercase())),
            "expected ribbon panel {panel:?} in {names:?}"
        );
    }
}

/// Assert the wire selection count equals `expected`.
pub(crate) fn selection_count(world: &BddWorld, expected: i64) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert_eq!(
        sel.count, expected,
        "model.selection: expected {expected} selected item(s), got {sel:?}"
    );
}

/// Assert at least `min` items are selected in the live model.
pub(crate) fn selection_at_least(world: &BddWorld, min: i64) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(
        sel.count >= min,
        "model.selection: expected >= {min} selected item(s), got {sel:?}"
    );
}

/// Assert the active document's model tree root name contains `needle`.
pub(crate) fn model_tree_root_contains(world: &BddWorld, needle: &str) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(
        tree.document
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "model.tree: expected root to contain {needle:?}, got {:?}",
        tree.document
    );
}

/// Assert the model tree has at least `sketches` sketches and `bodies` bodies.
pub(crate) fn model_tree_counts(world: &BddWorld, min_sketches: i64, min_bodies: i64) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(
        tree.sketches >= min_sketches && tree.bodies >= min_bodies,
        "model.tree: expected >= {min_sketches} sketches and >= {min_bodies} bodies, got {tree:?}"
    );
}

/// Assert the active wire interaction has no active command or tool running.
pub(crate) fn interaction_idle(world: &BddWorld) {
    let state = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .expect("interaction.state");
    assert!(
        state.active_command.is_empty() && state.active_tool.is_empty(),
        "interaction.state: expected idle, got {state:?}"
    );
}

/// Assert the active wire interaction command or tool contains `needle`.
pub(crate) fn active_tool_contains(world: &BddWorld, needle: &str) {
    let state = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .expect("interaction.state");
    let lower = needle.to_ascii_lowercase();
    let matched = state.active_command.to_ascii_lowercase().contains(&lower)
        || state.active_tool.to_ascii_lowercase().contains(&lower);
    assert!(
        matched,
        "interaction.state: expected active tool/command {needle:?}, got {state:?}"
    );
}

/// Assert the active document matches `predicate` on its `DocumentInfo`.
pub(crate) fn active_doc(world: &BddWorld) -> DocumentInfo {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    docs.into_iter()
        .find(|d| d.active)
        .expect("expected an active document in documents.list")
}

/// Assert the active document's dirty flag equals `expected`.
pub(crate) fn active_doc_dirty(world: &BddWorld, expected: bool) {
    let doc = active_doc(world);
    assert_eq!(
        doc.dirty, expected,
        "active document {:?}: expected dirty={expected}, got {}",
        doc.name, doc.dirty
    );
}

/// Assert the active document's name contains `needle` (case-insensitive).
pub(crate) fn active_doc_name_contains(world: &BddWorld, needle: &str) {
    let doc = active_doc(world);
    assert!(
        doc.name
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "active document: expected name containing {needle:?}, got {:?}",
        doc.name
    );
}

/// Assert the number of open documents equals `expected`.
pub(crate) fn open_document_count(world: &BddWorld, expected: usize) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert_eq!(
        docs.len(),
        expected,
        "documents.list: expected {expected} open doc(s), got {docs:?}"
    );
}

/// Assert the number of open document tabs equals `expected`.
pub(crate) fn tab_count(world: &BddWorld, expected: usize) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs")
        .tabs
        .unwrap_or_default();
    assert_eq!(
        tabs.len(),
        expected,
        "windows.tabs: expected {expected} tab(s), got {tabs:?}"
    );
}

/// Assert the active document tab title contains `needle`.
pub(crate) fn active_tab_title_contains(world: &BddWorld, needle: &str) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs")
        .tabs
        .unwrap_or_default();
    let active = tabs
        .iter()
        .find(|t| t.active)
        .expect("expected an active document tab");
    assert!(
        active
            .title
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "active tab: expected title containing {needle:?}, got {:?}",
        active.title
    );
}

/// Assert the live viewport has `expected` active section clipping plane(s).
pub(crate) fn clipping_plane_count(world: &BddWorld, expected: usize) {
    let planes = world
        .client()
        .expect("wire client")
        .view()
        .clipping_planes()
        .expect("view.clippingPlanes")
        .planes
        .unwrap_or_default();
    assert_eq!(
        planes.len(),
        expected,
        "view.clippingPlanes: expected {expected} plane(s), got {planes:?}"
    );
}

/// Assert the live camera projection matches `expected`.
pub(crate) fn camera_projection(world: &BddWorld, expected: ProjectionTypeEnum) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    assert_eq!(
        cam.projection, expected,
        "view.getCamera: expected projection {expected:?}, got {:?}",
        cam.projection
    );
}

/// Assert the live camera eye-to-target distance is finite and positive.
pub(crate) fn camera_distance_valid(world: &BddWorld) -> f64 {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let dx = cam.eye.x - cam.target.x;
    let dy = cam.eye.y - cam.target.y;
    let dz = cam.eye.z - cam.target.z;
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    assert!(
        dist.is_finite() && dist > 1e-6,
        "view.getCamera: expected finite positive distance, got {dist} ({cam:?})"
    );
    dist
}

/// Assert the active model state name contains `needle`.
pub(crate) fn active_model_state_contains(world: &BddWorld, needle: &str) {
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list")
        .model_states
        .unwrap_or_default();
    let active = states
        .iter()
        .find(|s| s.active)
        .expect("expected an active model state");
    assert!(
        active
            .name
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "modelStates.list: expected active state containing {needle:?}, got {active:?}"
    );
}

/// Assert a model state matching `needle` is present or absent.
pub(crate) fn model_state_present(world: &BddWorld, needle: &str, present: bool) {
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list")
        .model_states
        .unwrap_or_default();
    let found = states
        .iter()
        .any(|s| s.name.to_ascii_lowercase().contains(&needle.to_ascii_lowercase()));
    assert_eq!(
        found, present,
        "modelStates.list: expected {needle:?} present={present}, got {states:?}"
    );
}

/// Assert undo/redo availability matches `can_undo` / `can_redo`.
pub(crate) fn undo_state(world: &BddWorld, can_undo: bool, can_redo: bool) {
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    assert_eq!(
        (state.can_undo, state.can_redo),
        (can_undo, can_redo),
        "transactions.state: expected (undo={can_undo}, redo={can_redo}), got {state:?}"
    );
}

/// Assert every command name in `commands` is enabled or disabled in AccessKit.
pub(crate) fn commands_enabled(world: &BddWorld, commands: &[&str], enabled: bool) {
    expect::widget_enabled(world, commands, enabled);
}

/// Assert the accessible UI tree contains `needle` (case-insensitive).
pub(crate) fn accessible_contains(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    assert!(
        text.contains(&needle.to_ascii_lowercase()),
        "accessible UI: expected {needle:?}, got {text:?}"
    );
}

/// Assert the accessible UI tree omits `needle` (case-insensitive).
pub(crate) fn accessible_omits(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    assert!(
        !text.contains(&needle.to_ascii_lowercase()),
        "accessible UI: expected {needle:?} to be absent"
    );
}

/// Assert the live viewport display mode name contains `needle`.
pub(crate) fn display_mode_contains(world: &BddWorld, needle: &str) {
    let mode = world
        .client()
        .expect("wire client")
        .view()
        .display_mode()
        .expect("view.getDisplayMode");
    let rendered = format!("{:?}", mode.mode).to_ascii_lowercase();
    assert!(
        rendered.contains(&needle.to_ascii_lowercase()),
        "view.getDisplayMode: expected mode containing {needle:?}, got {:?}",
        mode.mode
    );
}

/// Assert the left widget sits strictly to the left of the right widget on screen.
pub(crate) fn ordered_left_to_right(world: &BddWorld, left: &str, right: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let x_of = |label: &str| {
        nodes
            .iter()
            .find(|n| n.name.eq_ignore_ascii_case(label) && n.bounds.is_some())
            .and_then(|n| n.bounds.map(|b| b[0]))
            .unwrap_or_else(|| panic!("expected visible widget {label:?} with bounds"))
    };
    let (lx, rx) = (x_of(left), x_of(right));
    assert!(
        lx < rx,
        "expected {left:?} (x={lx}) to appear left of {right:?} (x={rx})"
    );
}
