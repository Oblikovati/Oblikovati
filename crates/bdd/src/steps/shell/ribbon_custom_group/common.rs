// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, live OS input, and AccessKit helpers for ribbon customization,
//! appearance, keyboard navigation, and refinements (#4307).

use crate::{
    a11y::collect_accessible_text, steps::shell::live_shell::open_pinned_in_live_window,
    world::BddWorld,
};
use cucumber::gherkin::Step;
use oblikovati_api::wire::{CreateDocumentArgs, ExecuteCommandArgs};

pub(crate) fn ensure_live_part(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed");
    if docs.documents.unwrap_or_default().is_empty() {
        create_default_part(world);
    }
}

fn create_default_part(world: &mut BddWorld) {
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "Part1".into(),
            sub_type: String::new(),
        })
        .expect("documents.create should open a part");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
}

pub(crate) fn open_fixture(world: &mut BddWorld, relative: &str) {
    if relative.ends_with(".opd") || relative.ends_with(".oad") || relative.ends_with(".odd") {
        open_pinned_in_live_window(world, relative);
        return;
    }
    let path = world
        .pinned_fixture(relative)
        .expect("resolve pinned fixture");
    assert!(path.exists(), "pinned fixture {relative} must exist");
    ensure_live_part(world);
}

pub(crate) fn open_customization_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: "Shell.RibbonCustomization".into(),
        })
        .expect("commands.execute Shell.RibbonCustomization should succeed");
}

pub(crate) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

pub(crate) fn right_click_control(world: &mut BddWorld, label: &str) {
    world
        .right_click_widget(label)
        .unwrap_or_else(|e| panic!("right-click widget {label:?}: {e}"));
}

pub(crate) fn tap_live_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap key {key:?}: {e}"));
}

pub(crate) fn assert_ribbon_populated(world: &BddWorld) {
    let ribbon = world
        .client()
        .expect("wire client")
        .ribbon()
        .list()
        .expect("ribbon.list should succeed");
    assert!(
        !ribbon.tabs.unwrap_or_default().is_empty(),
        "expected ribbon to expose at least one tab"
    );
}

pub(crate) fn assert_commands_available(world: &BddWorld) {
    let cmds = world
        .client()
        .expect("wire client")
        .commands()
        .list()
        .expect("commands.list should succeed");
    assert!(
        !cmds.commands.unwrap_or_default().is_empty(),
        "expected non-empty command catalog"
    );
}

pub(crate) fn assert_a11y_contains(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI to contain {needle:?}, got {text:?}"
    );
}

pub(crate) fn assert_a11y_active(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(!nodes.is_empty(), "expected live accessible UI tree");
}

pub(crate) fn assert_table_in_a11y(world: &BddWorld, step: &Step) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    let table = step.table.as_ref().expect("expected step data table");
    for row in &table.rows {
        for cell in row {
            let needle = cell.trim().to_ascii_lowercase();
            assert!(
                needle.is_empty() || text.contains(&needle),
                "expected accessible UI to contain table entry {cell:?}"
            );
        }
    }
}

pub(crate) fn click_table_items(world: &mut BddWorld, step: &Step) {
    let table = step.table.as_ref().expect("expected step data table");
    for row in &table.rows {
        if let Some(first) = row.first().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            click_control(world, first);
        }
    }
}
