// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, live OS input, and AccessKit helpers for ribbon assets,
//! properties, commands, and panels (#4307).

use crate::{
    a11y::collect_accessible_text,
    steps::shell::live_shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyPhysicalPropertiesArgs, CreateDocumentArgs, ExecuteCommandArgs},
};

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

pub(crate) fn open_panel(world: &mut BddWorld, command_id: &str) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: command_id.to_owned(),
        })
        .expect("commands.execute should open shell panel");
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

pub(crate) fn type_live_text(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type text {text:?}: {e}"));
}

pub(crate) fn assert_appearances_listed(world: &BddWorld) {
    let result = world
        .client()
        .expect("wire client")
        .appearances()
        .list()
        .expect("appearances.list should succeed");
    assert!(
        !result.appearances.unwrap_or_default().is_empty(),
        "expected non-empty appearance catalog"
    );
}

pub(crate) fn assert_appearance_visible(world: &BddWorld, needle: &str) {
    let result = world
        .client()
        .expect("wire client")
        .appearances()
        .list()
        .expect("appearances.list should succeed");
    let lower = needle.to_ascii_lowercase();
    let in_wire = result
        .appearances
        .unwrap_or_default()
        .iter()
        .any(|a| a.display_name.to_ascii_lowercase().contains(&lower));
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let in_ui = collect_accessible_text(&nodes)
        .to_ascii_lowercase()
        .contains(&lower);
    assert!(
        in_wire || in_ui,
        "expected appearance {needle:?} in wire catalog or accessible UI"
    );
}

pub(crate) fn assert_materials_listed(world: &BddWorld) {
    let result = world
        .client()
        .expect("wire client")
        .materials()
        .list()
        .expect("materials.list should succeed");
    assert!(
        !result.materials.unwrap_or_default().is_empty(),
        "expected non-empty material catalog"
    );
}

pub(crate) fn assert_material_visible(world: &BddWorld, needle: &str) {
    let result = world
        .client()
        .expect("wire client")
        .materials()
        .list()
        .expect("materials.list should succeed");
    let lower = needle.to_ascii_lowercase();
    let in_wire = result
        .materials
        .unwrap_or_default()
        .iter()
        .any(|m| m.display_name.to_ascii_lowercase().contains(&lower));
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let in_ui = collect_accessible_text(&nodes)
        .to_ascii_lowercase()
        .contains(&lower);
    assert!(
        in_wire || in_ui,
        "expected material {needle:?} in wire catalog or accessible UI"
    );
}

pub(crate) fn assert_body_props_valid(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed");
    assert!(
        !bodies.bodies.unwrap_or_default().is_empty(),
        "expected at least one solid body"
    );
    let args = BodyPhysicalPropertiesArgs {
        body_index: 0,
        ..Default::default()
    };
    let props = client
        .body()
        .physical_properties(&args)
        .expect("body.physicalProps should succeed");
    assert!(props.volume_mm3 > 0.0 && props.volume_mm3.is_finite());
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
        "expected active ribbon to expose at least one tab"
    );
}

pub(crate) fn assert_commands_listed(world: &BddWorld) {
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

pub(crate) fn capture_viewport_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}
