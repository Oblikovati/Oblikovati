// SPDX-License-Identifier: GPL-2.0-only
//! Canonical shared live 3D Sketch steps and black-box helpers (`oblikovati-api` + AccessKit +
//! cross-platform OS input) (#4303).

use crate::wait::wait_until_or_last;
use crate::world::BddWorld;
use oblikovati_api::wire::{Sketch3DArgs, Sketch3DEntityInfo, Sketch3DInfo};
use std::time::Duration;

/// A loaded computer needs more than one frame to show the result of an action.
pub const CHANGE_TIME: Duration = Duration::from_secs(3);

pub fn list_sketches3d(world: &BddWorld) -> Vec<Sketch3DInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
}

pub fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let sketches = list_sketches3d(world);
    sketches
        .iter()
        .find(|s| s.editing)
        .or_else(|| sketches.last())
        .map(|s| s.index)
        .expect("expected at least one 3D sketch")
}

pub fn edit_sketch3d_by_index(world: &BddWorld, sketch_index: i64) {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index })
        .expect("sketch3d.edit");
}

pub fn sketch3d_entities(world: &BddWorld, sketch_index: i64) -> Vec<Sketch3DEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
}

pub fn status_text(world: &BddWorld) -> String {
    world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text
}

pub fn accessible_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let mut parts = Vec::with_capacity(nodes.len() * 2);
    for n in &nodes {
        let name = n.name.trim();
        if !name.is_empty() {
            parts.push(name);
        }
        let val = n.value.trim();
        if !val.is_empty() && val != name {
            parts.push(val);
        }
    }
    parts.join("\n")
}

pub fn assert_widget_disabled(world: &BddWorld, query: &str) {
    let matched = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        world
            .find_widget(query)
            .ok()
            .filter(|n| !n.enabled)
            .map(|_| ())
    });
    if matched.is_none() {
        let node = world
            .find_widget(query)
            .unwrap_or_else(|e| panic!("expected accessible widget {query:?}: {e}"));
        assert!(
            !node.enabled,
            "expected widget {query:?} disabled, got {node:?}"
        );
    }
}

pub fn assert_accessible_contains(world: &BddWorld, needle: &str) {
    let lower = needle.to_lowercase();
    let has_needle = |text: &String| text.to_lowercase().contains(&lower);
    let text = wait_until_or_last(CHANGE_TIME, || accessible_text(world), has_needle);
    assert!(
        has_needle(&text),
        "expected AccessKit UI text to contain {needle:?}, got {text:?}"
    );
}

pub fn assert_command_idle(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let state = client.interaction().state().expect("interaction.state");
    let running = (state.active_command.as_str(), state.active_tool.as_str());
    assert_eq!(running, ("", ""), "expected no active command");
    let status = status_text(world);
    assert!(
        is_idle_text(&status),
        "expected the status of no active command, got {status:?}"
    );
}

/// The status bar without a command is "Ready", the number of selected items, or a transient
/// post-action confirmation when `interaction.state` reports no active command or tool.
pub fn is_idle_text(status: &str) -> bool {
    status.contains("Ready")
        || (status.ends_with(" selected") && !status.contains(':'))
        || status == "Undid last edit"
        || status == "Redid last edit"
        || status.starts_with("Constraint marks are ")
        || status.starts_with("Dynamic Dimension ")
}

pub fn viewport_offset(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window for viewport input")
        .bounds;
    // The scene fills the window, thus the camera target is in the middle of the window.
    let [cx, cy] = [wx.saturating_add(ww / 2), wy.saturating_add(wh / 2)];
    [cx.saturating_add(dx), cy.saturating_add(dy)]
}

pub fn click_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.click_at(pos).expect("viewport click");
}

pub fn right_click_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.right_click_at(pos).expect("viewport right-click");
}
