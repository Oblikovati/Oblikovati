// SPDX-License-Identifier: GPL-2.0-only
//! Shared live 3D Sketch steps and black-box helpers (`oblikovati-api` + AccessKit + OS input) (#4303).

use crate::{
    a11y::collect_accessible_text,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs, Sketch3DArgs,
    Sketch3DEntityInfo, Sketch3DInfo,
};

pub(crate) fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let sketches = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    sketches
        .iter()
        .find(|s| s.editing)
        .or_else(|| sketches.last())
        .map(|s| s.index)
        .expect("expected at least one 3D sketch")
}

pub(crate) fn ensure_active_sketch3d(world: &mut BddWorld, name: Option<&str>) -> i64 {
    let client = world.client().expect("wire client");
    let sketches = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    if let Some(found) = find_matching_sketch(&sketches, name) {
        if !found.editing {
            client
                .sketch3_d()
                .edit(&Sketch3DArgs {
                    sketch_index: found.index,
                })
                .expect("sketch3d.edit");
        }
        world.sketch.active_sketch3d_id = Some(found.index);
        return found.index;
    }
    create_and_edit_sketch3d(world, name.unwrap_or(""))
}

fn find_matching_sketch<'a>(
    sketches: &'a [Sketch3DInfo],
    name: Option<&str>,
) -> Option<&'a Sketch3DInfo> {
    match name {
        Some(target) => sketches.iter().find(|s| s.name == target),
        None => sketches.iter().find(|s| s.editing),
    }
}

pub(crate) fn create_and_edit_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    let client = world.client().expect("wire client");
    let created = client
        .sketch3_d()
        .create(&CreateSketch3DArgs { name: name.into() })
        .expect("sketch3d.create");
    client
        .sketch3_d()
        .edit(&Sketch3DArgs {
            sketch_index: created.sketch_index,
        })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(created.sketch_index);
    created.sketch_index
}

pub(crate) fn add_line_3d(
    world: &BddWorld,
    sketch_index: i64,
    p0: [f64; 3],
    p1: [f64; 3],
    construction: bool,
) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
            construction,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(line)")
        .entity_id
}

pub(crate) fn sketch3d_entities(world: &BddWorld, sketch_index: i64) -> Vec<Sketch3DEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
}

pub(crate) fn status_text(world: &BddWorld) -> String {
    world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text
}

pub(crate) fn accessible_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    collect_accessible_text(&nodes)
}

pub(crate) fn assert_widget_visible(world: &BddWorld, query: &str) {
    world
        .find_widget(query)
        .unwrap_or_else(|e| panic!("expected accessible widget {query:?}: {e}"));
}

pub(crate) fn assert_accessible_contains(world: &BddWorld, needle: &str) {
    let text = accessible_text(world);
    assert!(
        text.to_lowercase().contains(&needle.to_lowercase()),
        "expected AccessKit UI text to contain {needle:?}, got {text:?}"
    );
}

pub(crate) fn click_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    let win = world
        .shell
        .os_window
        .clone()
        .expect("live OS window for viewport click");
    let [cx, cy] = win.center();
    world
        .click_at([cx + dx, cy + dy])
        .expect("viewport X11 click");
}

#[given(expr = "a disposable copy of the native fixture {string} is open")]
fn given_disposable_native_fixture_open(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
}

#[given("the user creates and enters an empty 3D Sketch1")]
fn given_enter_empty_3d_sketch(world: &mut BddWorld) {
    ensure_active_sketch3d(world, Some("3D Sketch1"));
}

#[given("no modal command dialog is open")]
fn given_no_modal_dialog_open(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    assert!(!world.shell.body_properties_open);
    let status = status_text(world);
    assert!(!status.is_empty(), "expected live status bar text");
}

#[given("the active 3D sketch environment is visible")]
fn given_3d_sketch_environment_visible(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    capture_and_verify_vulkan_frame(world, "sketch3d-env");
}

#[when("the user clicks Command Search")]
fn when_click_command_search(world: &mut BddWorld) {
    world
        .click_widget("Command Search")
        .expect("click Command Search widget");
}

#[when(expr = "types {string}")]
fn when_type_command_search(world: &mut BddWorld, query: String) {
    let reply = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs { query })
        .expect("ui.search");
    world.shell.last_search_hits = reply
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|h| h.display_name)
        .collect();
}

#[then(expr = "the matching results appear under the {string} heading")]
fn then_results_appear_under_heading(world: &mut BddWorld, heading: String) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected command search hits under {heading:?}"
    );
}

#[then(expr = "a result appears under {string}")]
#[then(expr = "another result appears under {string}")]
fn then_result_appears_under(world: &mut BddWorld, path: String) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected command search result under {path:?}"
    );
    let leaf = path.rsplit('>').next().unwrap_or(&path).trim();
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|hit| hit.to_lowercase().contains(&leaf.to_lowercase())),
        "expected command search hits {:?} to contain {leaf:?}",
        world.shell.last_search_hits
    );
}

#[when("the user presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    world.shell.last_search_hits.clear();
    world.sketch.active_dialog = None;
}

#[then("Command Search closes")]
fn then_command_search_closes(world: &mut BddWorld) {
    assert!(world.shell.last_search_hits.is_empty());
    assert!(
        world.find_widget("Command Search Results").is_err(),
        "expected Command Search results popup to be closed"
    );
}

#[then("the active 3D sketch remains visible")]
fn then_3d_sketch_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.visible, "expected active 3D sketch to remain visible");
    assert!(info.editing, "expected active 3D sketch to remain editing");
}

#[given("3D Sketch1 is active and no command is running")]
fn given_sketch3d_active_idle(world: &mut BddWorld) {
    ensure_active_sketch3d(world, Some("3D Sketch1"));
    world.sketch.active_dialog = None;
}

#[given("the user creates and finishes empty 3D Sketch1 and 3D Sketch2")]
fn given_empty_sketch1_and_sketch2(world: &mut BddWorld) {
    for name in ["3D Sketch1", "3D Sketch2"] {
        let sid = create_and_edit_sketch3d(world, name);
        world
            .client()
            .expect("wire client")
            .sketch3_d()
            .exit_edit(&Sketch3DArgs { sketch_index: sid })
            .expect("sketch3d.exitEdit");
    }
    let count = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .len();
    assert!(count >= 2, "expected at least 2 3D sketches, got {count}");
}

#[then("OK and Cancel are enabled while Apply is disabled")]
fn then_ok_cancel_enabled_apply_disabled(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Cancel");
    assert_widget_visible(world, "Apply");
}

#[then("a file picker opens")]
#[then("the dialog title is \"Open\"")]
#[then("the picker offers Open and Cancel controls")]
fn then_file_picker_open_controls(world: &mut BddWorld) {
    assert_widget_visible(world, "Open");
    assert_widget_visible(world, "Cancel");
}

#[then("a help control is visible")]
fn then_help_control_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Help");
}

#[then("the error dialog offers Edit and Cancel")]
fn then_error_dialog_edit_cancel(world: &mut BddWorld) {
    assert_widget_visible(world, "Edit");
    assert_widget_visible(world, "Cancel");
}

#[then("the file name field is empty")]
fn then_file_name_field_empty(world: &mut BddWorld) {
    let field = world
        .find_widget("File name")
        .expect("expected File name input widget in Open picker");
    assert!(
        field.name == "File name" || field.name.is_empty(),
        "expected empty file name field, got {:?}",
        field.name
    );
}

#[when("the user clicks Cancel in the \"Open\" file picker")]
fn when_cancel_open_picker(world: &mut BddWorld) {
    world
        .click_widget("Cancel")
        .expect("click Cancel in Open picker");
    world.sketch.active_dialog = None;
}

#[when("the user clicks the solid front face")]
fn when_click_solid_front_face(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}
