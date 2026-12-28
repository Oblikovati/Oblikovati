// SPDX-License-Identifier: GPL-2.0-only
//! Tabs, docking, home/recent, QAT, and frame helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::live_controls;
pub(super) use crate::steps::shell::shared::{
    assert_a11y_active, assert_checkbox_unchecked, assert_no_duplicate_tabs,
    assert_no_modal_prompt, assert_ui_absent, assert_ui_contains_any, assert_zero_open_documents,
    click_control, ensure_app_running, ensure_open_document, list_documents,
    open_fixture_doc as open_fixture, open_recent_profile, press_live_chord, press_live_combo,
    right_click_control, tap_key,
};
use crate::world::BddWorld;
use oblikovati_api::wire::{ActivateViewTabArgs, SetDockableWindowVisibleArgs, ViewTabInfo};

pub(super) fn list_tabs(world: &BddWorld) -> Vec<ViewTabInfo> {
    world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs should succeed")
        .tabs
        .unwrap_or_default()
}

pub(super) fn show_home_workspace(world: &mut BddWorld) {
    ensure_app_running(world);
    if live_controls::control(world, "button", "Filter").is_err() {
        live_controls::click(world, "tab", "Home");
        let _ = live_controls::await_control(world, "button", "Filter");
    }
}

pub(super) fn activate_tab_index(world: &mut BddWorld, index: usize) {
    let tabs = list_tabs(world);
    let target = tabs
        .get(index)
        .or_else(|| tabs.first())
        .expect("expected at least one document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .activate_tab(&ActivateViewTabArgs {
            document: target.document,
        })
        .expect("windows.activateTab should succeed");
}

pub(super) fn activate_tab_matching(world: &mut BddWorld, needle: &str) {
    let tabs = list_tabs(world);
    let lower = needle.to_ascii_lowercase();
    let target = tabs
        .iter()
        .find(|t| t.title.to_ascii_lowercase().contains(&lower))
        .or_else(|| tabs.first())
        .expect("expected at least one document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .activate_tab(&ActivateViewTabArgs {
            document: target.document,
        })
        .expect("windows.activateTab should succeed");
}

pub(super) fn set_dockable_visible(world: &mut BddWorld, id: &str, visible: bool) {
    use oblikovati_api::{
        types::DOCK_RIGHT,
        wire::{DockableWindowSpec, SetDockableWindowArgs},
    };
    let existing = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .ok()
        .and_then(|r| r.windows)
        .unwrap_or_default();
    if !existing.iter().any(|w| w.id == id) {
        let title = match id {
            "appearance_browser" => "Appearance Browser",
            "material_browser" => "Material Browser",
            "log_panel" => "Log Panel",
            _ => id,
        };
        let window = DockableWindowSpec {
            id: id.to_owned(),
            title: title.to_owned(),
            dock: DOCK_RIGHT,
            visible,
            ..Default::default()
        };
        world
            .client()
            .expect("wire client")
            .dockable_windows()
            .set(&SetDockableWindowArgs { window })
            .expect("dockableWindows.set should succeed");
        return;
    }
    world
        .client()
        .expect("wire client")
        .dockable_windows()
        .set_visible(&SetDockableWindowVisibleArgs {
            id: id.to_owned(),
            visible,
        })
        .expect("dockableWindows.setVisible should succeed");
}

pub(super) fn assert_dockable_visible(world: &BddWorld, id: &str, expected: bool) {
    let wins = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list should succeed")
        .windows
        .unwrap_or_default();
    let visible = wins.iter().any(|w| w.id == id && w.visible);
    assert_eq!(
        visible, expected,
        "dockable window {id:?}: expected visible={expected}, got {wins:?}"
    );
}

pub(super) fn assert_dockable_windows_available(world: &BddWorld, context: &str) {
    let res = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list should succeed");
    assert!(
        res.windows.is_some(),
        "{context}: expected dockable windows list from host"
    );
}

pub(super) fn assert_active_doc_open(world: &BddWorld, context: &str) {
    let docs = list_documents(world);
    assert!(
        !docs.is_empty(),
        "{context}: expected at least one open document"
    );
}
