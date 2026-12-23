// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 port of `#4298` Wave 2 `in_place_return.rs` (#4302):
//! nested assembly (`TopAssembly` -> `SubAssembly:1` -> `LeafPart:1`), 2-level in-place edit
//! via live Model Browser double-clicks, `Return Targets` flyout `Return to Parent` /
//! `Return to Top` enabled/disabled transitions, `3D Model` ribbon switching, and native
//! `Ctrl+Z` / `Ctrl+Y` undo/redo over the live desktop window + OS accessibility tree.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    types::Matrix,
    wire::{ActivateDocumentArgs, CreateDocumentArgs, PlaceOccurrenceArgs, SaveDocumentAsArgs},
};
use oblikovati_bdd::{A11yNode, BddWorld, KEYSYM_CONTROL_L, WireCaller, pump_until};
use std::{path::Path, time::Duration};
use tempfile::TempDir;

const UI_POLL: Duration = Duration::from_millis(50);
const UI_FRAMES: usize = 200;

#[test]
fn black_box_nested_in_place_return_transitions_and_undo_redo() {
    let dir = TempDir::new().expect("tempdir for nested assembly docs");
    let mut world = BddWorld::new();
    world
        .launch_app(&[])
        .expect("launch live oblikovati desktop");
    build_nested_hierarchy(&mut world, dir.path());

    open_component_branch(&mut world, "SubAssembly:1");
    let _ = wait_widget(&world, "LeafPart:1");
    assert_widget_absent(&world, "Return");

    enter_depth_one_and_check_targets(&mut world);
    enter_depth_two_and_return_to_parent(&mut world);
    reenter_depth_two_and_return_to_top(&mut world);
    verify_undo_redo_return_to_top(&mut world);

    world.shutdown_app();
}

fn enter_depth_one_and_check_targets(world: &mut BddWorld) {
    double_click_until(world, "SubAssembly:1", "Return");
    open_return_targets_menu(world);
    assert_enabled_state(world, "Return to Parent", true);
    assert_enabled_state(world, "Return to Top", false);
    close_return_targets_menu(world);
}

fn enter_depth_two_and_return_to_parent(world: &mut BddWorld) {
    double_click_until(world, "LeafPart:1", "3D Model");
    open_return_targets_menu(world);
    assert_enabled_state(world, "Return to Parent", true);
    assert_enabled_state(world, "Return to Top", true);
    let _ = world
        .click_widget("Return to Parent")
        .expect("click Return to Parent");
    assert_widget_absent(world, "3D Model");
    let _ = wait_widget(world, "Return");
    open_return_targets_menu(world);
    assert_enabled_state(world, "Return to Parent", true);
    assert_enabled_state(world, "Return to Top", false);
    close_return_targets_menu(world);
}

fn reenter_depth_two_and_return_to_top(world: &mut BddWorld) {
    double_click_until(world, "LeafPart:1", "3D Model");
    open_return_targets_menu(world);
    assert_enabled_state(world, "Return to Top", true);
    let _ = world
        .click_widget("Return to Top")
        .expect("click Return to Top");
    assert_widget_absent(world, "3D Model");
    assert_widget_absent(world, "Return");
}

fn verify_undo_redo_return_to_top(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'z'))
        .expect("press Ctrl+Z undo");
    let _ = wait_widget(world, "3D Model");
    let _ = wait_widget(world, "Return");
    open_return_targets_menu(world);
    assert_enabled_state(world, "Return to Parent", true);
    assert_enabled_state(world, "Return to Top", true);
    close_return_targets_menu(world);

    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'y'))
        .expect("press Ctrl+Y redo");
    assert_widget_absent(world, "3D Model");
    assert_widget_absent(world, "Return");
}

/// The branch of a component is closed at first; its arrow is at the start of the row (#4436).
fn open_component_branch(world: &mut BddWorld, component: &str) {
    let row = wait_widget(world, component);
    let [x, y, _, height] = row
        .bounds
        .unwrap_or_else(|| panic!("row {component:?}: expected bounds"));
    world
        .click_at([x.saturating_add(4), y.saturating_add(height / 2)])
        .unwrap_or_else(|e| panic!("open the branch of {component:?}: {e}"));
}

fn open_return_targets_menu(world: &mut BddWorld) {
    if world.find_widget("Return Targets").is_err() {
        let _ = wait_widget(world, "Return");
        let _ = world.click_widget("Return").expect("open Return flyout");
        let _ = wait_widget(world, "Return Targets");
    }
    let _ = world
        .click_widget("Return Targets")
        .expect("click Return Targets arrow");
    let _ = wait_widget(world, "Return to Parent");
    let _ = wait_widget(world, "Return to Top");
}

fn close_return_targets_menu(world: &mut BddWorld) {
    world.tap_key("Escape").expect("close Return Targets popup");
    assert_widget_absent(world, "Return to Parent");
}

fn double_click_until(world: &mut BddWorld, target: &str, expected_after: &str) {
    let _ = wait_widget(world, target);
    for _ in 0..4 {
        world
            .double_click_widget(target)
            .unwrap_or_else(|e| panic!("double-click {target:?}: {e}"));
        if pump_until(
            expected_after,
            24,
            UI_POLL,
            |_| Ok(()),
            || Ok(world.find_widget(expected_after).is_ok()),
        )
        .is_ok()
        {
            return;
        }
    }
    panic!("double-clicking {target:?} did not surface {expected_after:?}");
}

fn wait_widget(world: &BddWorld, label: &str) -> A11yNode {
    let _ = pump_until(
        label,
        UI_FRAMES,
        UI_POLL,
        |_| Ok(()),
        || Ok(world.find_widget(label).is_ok()),
    )
    .unwrap_or_else(|e| {
        let nodes = world.query_widgets().unwrap_or_default();
        let shown: Vec<_> = nodes.into_iter().map(|node| node.name).collect();
        panic!("timed out waiting for {label:?}: {e}; the window shows {shown:?}")
    });
    world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("missing {label:?} after wait: {e}"))
}

fn assert_widget_absent(world: &BddWorld, label: &str) {
    let _ = pump_until(
        label,
        UI_FRAMES,
        UI_POLL,
        |_| Ok(()),
        || Ok(world.find_widget(label).is_err()),
    )
    .unwrap_or_else(|e| panic!("expected {label:?} to disappear: {e}"));
}

fn assert_enabled_state(world: &BddWorld, label: &str, expected: bool) {
    let _ = pump_until(
        label,
        UI_FRAMES,
        UI_POLL,
        |_| Ok(()),
        || {
            Ok(world
                .find_widget(label)
                .is_ok_and(|n| n.enabled == expected))
        },
    )
    .unwrap_or_else(|e| panic!("expected {label:?} enabled={expected}: {e}"));
}

fn build_nested_hierarchy(world: &mut BddWorld, dir: &Path) {
    let client = world.client().expect("wire client");
    let leaf_doc = create_and_save(&client, dir, "part", "LeafPart");
    let sub_doc = create_and_save(&client, dir, "assembly", "SubAssembly");
    let top_doc = create_and_save(&client, dir, "assembly", "TopAssembly");

    activate_doc(&client, sub_doc);
    place_at_origin(&client, leaf_doc, "LeafPart:1");
    save_doc(&client, sub_doc, dir, "SubAssembly.oad");

    activate_doc(&client, top_doc);
    place_at_origin(&client, sub_doc, "SubAssembly:1");
    save_doc(&client, top_doc, dir, "TopAssembly.oad");
}

fn create_and_save(client: &Client<&WireCaller>, dir: &Path, kind: &str, name: &str) -> u64 {
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: kind.into(),
            name: name.into(),
            ..Default::default()
        })
        .expect("documents.create")
        .id;
    let ext = if kind == "assembly" { "oad" } else { "opd" };
    save_doc(client, doc, dir, &format!("{name}.{ext}"));
    doc
}

fn save_doc(client: &Client<&WireCaller>, document: u64, dir: &Path, file: &str) {
    let path = dir.join(file).to_string_lossy().into_owned();
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document,
            new_full_document_name: path,
        })
        .expect("documents.saveAs");
}

fn activate_doc(client: &Client<&WireCaller>, id: u64) {
    client
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect("documents.activate");
}

fn place_at_origin(client: &Client<&WireCaller>, document: u64, name: &str) {
    client
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document,
            name: name.into(),
            transform: Matrix {
                cells: [
                    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
                ],
            },
        })
        .expect("assembly.place");
}
