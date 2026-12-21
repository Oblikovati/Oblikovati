// SPDX-License-Identifier: GPL-2.0-only
//! Tabs, docking, home/recent, QAT, and frame helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::shared::{
    assert_a11y_active, assert_checkbox_unchecked, assert_no_duplicate_tabs,
    assert_no_modal_prompt, assert_ui_absent, assert_ui_contains_any, assert_zero_open_documents,
    click_control, double_click_control, ensure_open_document, list_documents,
    open_fixture_doc as open_fixture, open_recent_profile, press_live_combo, right_click_control,
    tap_key,
};
use crate::world::BddWorld;
use oblikovati_api::wire::{
    ActivateViewTabArgs, CloseViewTabArgs, SetDockableWindowVisibleArgs, ViewTabInfo,
};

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

pub(super) fn close_active_tab(world: &mut BddWorld, force: bool) {
    let tabs = list_tabs(world);
    let target = tabs
        .iter()
        .find(|t| t.active)
        .or_else(|| tabs.first())
        .expect("expected an active document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .close_tab(&CloseViewTabArgs {
            document: target.document,
            force,
        })
        .expect("windows.closeTab should succeed");
}

pub(super) fn set_dockable_visible(world: &mut BddWorld, id: &str, visible: bool) {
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

pub(super) fn assert_tab_count_at_least(world: &BddWorld, min: usize, context: &str) {
    let tabs = list_tabs(world);
    assert!(
        tabs.len() >= min,
        "{context}: expected at least {min} tab(s), got {}",
        tabs.len()
    );
}

pub(super) fn assert_frame_count_at_least(world: &BddWorld, min: usize, context: &str) {
    let frames = world
        .client()
        .expect("wire client")
        .windows()
        .frames()
        .expect("windows.frames should succeed")
        .frames
        .unwrap_or_default();
    assert!(
        frames.len() >= min,
        "{context}: expected at least {min} view frame(s), got {}",
        frames.len()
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
