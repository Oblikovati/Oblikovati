// SPDX-License-Identifier: GPL-2.0-only
//! Document & file step helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::shared::{
    assert_assembly_has_zero_occurrences, assert_checkbox_unchecked, assert_no_duplicate_tabs,
    assert_no_modal_prompt, assert_no_modal_prompt_while_closing, assert_part_has_zero_bodies,
    assert_ui_absent, assert_ui_contains_any, assert_zero_open_documents, click_control,
    create_document, double_click_control, ensure_app_running, ensure_open_document,
    list_documents, open_fixture_doc as open_fixture, right_click_control, tap_key,
};
use crate::{KEYSYM_CONTROL_L, world::BddWorld};
use oblikovati_api::wire::{
    CloseDocumentArgs, ExecuteCommandArgs, ListPropertiesArgs, SaveDocumentArgs,
};
use std::path::PathBuf;

pub(super) fn stage_fixture_copy(world: &mut BddWorld, relative: &str, alias: &str) -> PathBuf {
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    let target = staged.parent().expect("staged fixture parent").join(alias);
    std::fs::copy(&staged, &target).expect("copy staged fixture to alias");
    target
}

pub(super) fn active_document_id(world: &BddWorld) -> u64 {
    let docs = list_documents(world);
    docs.iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .map(|d| d.id)
        .or(world.shell.active_document_id)
        .expect("expected an active document")
}

pub(super) fn save_active_document(world: &mut BddWorld) {
    let document = active_document_id(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs { document })
        .expect("documents.save should succeed");
}

pub(super) fn close_active_document(world: &mut BddWorld, force: bool) {
    let id = active_document_id(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force })
        .expect("documents.close should succeed");
}

pub(super) fn press_ctrl(world: &mut BddWorld, key: char) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], key as u32)
        .unwrap_or_else(|err| panic!("press Ctrl+{key}: {err}"));
}

pub(super) fn execute_command(world: &mut BddWorld, id: &str) {
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.to_owned() })
        .unwrap_or_else(|err| panic!("commands.execute({id:?}): {err}"));
}

pub(super) fn assert_active_doc_type(world: &BddWorld, expected: &str, context: &str) {
    let docs = list_documents(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .unwrap_or_else(|| panic!("{context}: expected an active document"));
    assert!(
        active.type_.eq_ignore_ascii_case(expected),
        "{context}: expected active document type {expected:?}, got {:?}",
        active.type_
    );
}

pub(super) fn assert_doc_properties_readable(world: &BddWorld) {
    let document = active_document_id(world);
    let res = world
        .client()
        .expect("wire client")
        .documents()
        .list_properties(&ListPropertiesArgs { document })
        .expect("documents.listProperties should succeed");
    assert!(
        res.properties.is_some(),
        "expected document properties list"
    );
}

pub(super) fn assert_tabs_present(world: &BddWorld, min: usize, context: &str) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs should succeed")
        .tabs
        .unwrap_or_default();
    assert!(
        tabs.len() >= min,
        "{context}: expected at least {min} tab(s), got {}",
        tabs.len()
    );
}

pub(super) fn template_chooser_is_open(world: &BddWorld) -> bool {
    world.query_widgets().ok().is_some_and(|nodes| {
        nodes
            .iter()
            .any(|n| n.role == "dialog" && n.name == "New document")
    })
}

pub(super) fn ensure_template_chooser_open(world: &mut BddWorld) {
    ensure_app_running(world);
    if !template_chooser_is_open(world) {
        crate::steps::shell::live_controls::click(world, "button", "New");
        crate::steps::expect::panel_open(world, &["New document"], true);
    }
}

pub(super) fn select_template_folder(world: &mut BddWorld, folder: &str) {
    ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "list item", folder);
    crate::steps::expect::widget_checked(world, &[folder], true);
}

pub(super) fn find_template_tile(
    world: &BddWorld,
    candidates: &[&str],
) -> crate::a11y::A11yNode {
    crate::steps::shell::live_controls::eventually("template tile", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        candidates
            .iter()
            .find_map(|wanted| {
                nodes
                    .iter()
                    .find(|n| n.role == "check box" && n.name == *wanted)
                    .cloned()
            })
            .ok_or_else(|| {
                let tiles: Vec<_> = nodes
                    .iter()
                    .filter(|n| n.role == "check box")
                    .map(|n| n.name.as_str())
                    .collect();
                format!("template tile {candidates:?}: not found in {tiles:?}")
            })
    })
}

pub(super) fn select_template_tile(world: &mut BddWorld, candidates: &[&str]) {
    ensure_template_chooser_open(world);
    let node = find_template_tile(world, candidates);
    crate::steps::shell::live_controls::click_node(world, &node);
}

pub(super) fn double_click_template_tile(world: &mut BddWorld, candidates: &[&str]) {
    ensure_template_chooser_open(world);
    let node = find_template_tile(world, candidates);
    let pt = crate::steps::shell::live_controls::center(&node);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click template tile {:?}: {e}", node.name));
}

pub(super) fn choose_template_display(world: &mut BddWorld, option: &str) {
    ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Display");
    crate::steps::shell::live_controls::click(world, "list item", option);
}
