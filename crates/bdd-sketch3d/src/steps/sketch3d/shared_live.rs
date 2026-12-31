// SPDX-License-Identifier: GPL-2.0-only
//! Canonical shared live 3D Sketch steps and black-box helpers (`oblikovati-api` + AccessKit +
//! cross-platform OS input) (#4303).

use crate::{
    a11y::find_widget_by_name,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddSketch3DConstraintArgs, AddSketch3DEntityArgs, AddSketch3DEntityResult, CreateSketch3DArgs,
    SearchCommandsArgs, Sketch3DArgs, Sketch3DInfo,
};
pub(crate) use oblikovati_bdd_core::steps::sketch3d::shared_live::{
    CHANGE_TIME, accessible_text, active_sketch3d_index, assert_accessible_contains,
    assert_command_idle, assert_widget_disabled, click_viewport_offset, edit_sketch3d_by_index,
    list_sketches3d, right_click_viewport_offset, sketch3d_entities, status_text, viewport_offset,
};

const MENU_TIME: std::time::Duration = std::time::Duration::from_secs(3);

pub(crate) fn ensure_active_sketch3d(world: &mut BddWorld, name: Option<&str>) -> i64 {
    let sketches = list_sketches3d(world);
    if let Some(found) = find_matching_sketch(&sketches, name) {
        if !found.editing {
            edit_sketch3d_by_index(world, found.index);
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
        None => sketches
            .iter()
            .find(|s| s.editing)
            .or_else(|| sketches.last()),
    }
}

pub(crate) fn create_and_edit_sketch3d(world: &mut BddWorld, name: &str) -> i64 {
    let created = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .create(&CreateSketch3DArgs { name: name.into() })
        .expect("sketch3d.create");
    edit_sketch3d_by_index(world, created.sketch_index);
    world.sketch.active_sketch3d_id = Some(created.sketch_index);
    created.sketch_index
}

pub(crate) fn add_entity_3d(
    world: &BddWorld,
    sketch_index: i64,
    kind: &str,
    points: Option<Vec<Option<Vec<f64>>>>,
    construction: bool,
) -> AddSketch3DEntityResult {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index,
            kind: kind.to_owned(),
            points,
            construction,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch3d.addEntity({kind}): {e}"))
}

pub(crate) fn add_line_3d(
    world: &BddWorld,
    sketch_index: i64,
    p0: [f64; 3],
    p1: [f64; 3],
    construction: bool,
) -> u64 {
    let pts = Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]);
    add_entity_3d(world, sketch_index, "line", pts, construction).entity_id
}

pub(crate) fn add_constraint_3d_live(world: &BddWorld, sid: i64, kind: &str, entities: Vec<u64>) {
    let args = AddSketch3DConstraintArgs {
        sketch_index: sid,
        kind: kind.into(),
        entities: Some(entities),
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&args)
        .unwrap_or_else(|e| panic!("sketch3d.addConstraint({kind}): {e}"));
}

pub(crate) fn assert_status_contains_or_a11y(world: &BddWorld, needle: &str) {
    let matched = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (status_text(world).contains(needle) || accessible_text(world).contains(needle))
            .then_some(())
    });
    assert!(
        matched.is_some(),
        "expected status or AccessKit UI containing {needle:?}, got status={:?}",
        status_text(world)
    );
}

pub(crate) fn assert_widget_visible(world: &BddWorld, query: &str) {
    world
        .find_widget(query)
        .unwrap_or_else(|e| panic!("expected accessible widget {query:?}: {e}"));
}

pub(crate) fn assert_widget_enabled(world: &BddWorld, query: &str) {
    let matched = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        world
            .find_widget(query)
            .ok()
            .filter(|n| n.enabled)
            .map(|_| ())
    });
    if matched.is_none() {
        let node = world
            .find_widget(query)
            .unwrap_or_else(|e| panic!("expected accessible widget {query:?}: {e}"));
        assert!(
            node.enabled,
            "expected widget {query:?} enabled, got {node:?}"
        );
    }
}

fn find_checkable_widget(world: &BddWorld, query: &str) -> crate::a11y::A11yNode {
    if let Ok(nodes) = world.query_widgets()
        && let Some(cb) = nodes.into_iter().find(|n| {
            matches!(n.role.as_str(), "check box" | "list item")
                && n.name.eq_ignore_ascii_case(query)
        })
    {
        return cb;
    }
    world
        .find_widget(query)
        .unwrap_or_else(|e| panic!("expected accessible widget {query:?}: {e}"))
}

/// A menu needs some frames to open. Before that, only the ribbon has a control with this name.
pub(crate) fn assert_widget_checked(world: &BddWorld, query: &str) {
    let find = || find_checkable_widget(world, query);
    let node = crate::wait::wait_until_or_last(MENU_TIME, find, |node| node.checked);
    assert!(
        node.checked,
        "expected widget {query:?} checked, got {node:?}"
    );
}

pub(crate) fn assert_widget_unchecked(world: &BddWorld, query: &str) {
    let node = find_checkable_widget(world, query);
    assert!(
        !node.checked,
        "expected widget {query:?} unchecked, got {node:?}"
    );
}

pub(crate) fn assert_search_hit_disabled(world: &BddWorld, query: &str, id_prefix: &str) {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.to_owned(),
        })
        .expect("ui.search")
        .commands
        .unwrap_or_default();
    let hit = hits
        .iter()
        .find(|c| c.id.starts_with(id_prefix))
        .unwrap_or_else(|| panic!("expected command search hit {id_prefix:?} in {hits:?}"));
    assert!(
        !hit.enabled,
        "expected 2D command {id_prefix:?} disabled in 3D Sketch, got {hit:?}"
    );
}

pub(crate) fn assert_widget_absent(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query accessible widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected accessible widget {label:?} to be absent"
    );
}

pub(crate) fn assert_accessible_absent(world: &BddWorld, needle: &str) {
    let text = accessible_text(world);
    assert!(
        !text.to_lowercase().contains(&needle.to_lowercase()),
        "expected AccessKit UI text not to contain {needle:?}, got {text:?}"
    );
}

pub(crate) fn hover_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.hover_at(pos).expect("viewport hover");
}

pub(crate) fn double_click_viewport_offset(world: &mut BddWorld, dx: i16, dy: i16) {
    let pos = viewport_offset(world, dx, dy);
    world.double_click_at(pos).expect("viewport double-click");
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
    assert!(!world.shell.body_properties_open);
    assert_command_idle(world);
}

#[given("the active 3D sketch environment is visible")]
fn given_3d_sketch_environment_visible(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    capture_and_verify_vulkan_frame(world, "sketch3d-env");
}

#[when("the user presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    world.shell.last_search_hits.clear();
}

#[then("Command Search closes")]
fn then_command_search_closes(world: &mut BddWorld) {
    world.shell.last_search_hits.clear();
    let is_closed = || world.find_widget("Command Search Results").is_err();
    let closed = wait_for(CHANGE_TIME, || is_closed().then_some(()));
    assert!(
        closed.is_some(),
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
}

#[given("3D Sketch1 is active and no command is running")]
fn given_sketch3d_active_idle(world: &mut BddWorld) {
    ensure_active_sketch3d(world, Some("3D Sketch1"));
    assert_command_idle(world);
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
    let count = list_sketches3d(world).len();
    assert!(count >= 2, "expected at least 2 3D sketches, got {count}");
}

#[then("OK and Cancel are enabled while Apply is disabled")]
fn then_ok_cancel_enabled_apply_disabled(world: &mut BddWorld) {
    let ok = world.find_widget("OK").expect("OK button");
    let cancel = world.find_widget("Cancel").expect("Cancel button");
    let apply = world.find_widget("Apply").expect("Apply button");
    assert!(ok.enabled, "expected OK button enabled");
    assert!(cancel.enabled, "expected Cancel button enabled");
    assert!(!apply.enabled, "expected Apply button disabled");
}

#[then("a file picker opens")]
#[then("the dialog title is \"Open\"")]
fn then_file_picker_has_title(world: &mut BddWorld) {
    // The button of the dialog has the same name, thus only the role tells the title.
    crate::steps::expect::panel_open(world, &["Open"], true);
}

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
    let nodes = world.query_widgets().expect("query Open picker widgets");
    let field = nodes
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case("File name") && n.role == "text")
        .unwrap_or_else(|| panic!("expected File name text input in {nodes:?}"));
    assert!(field.enabled, "expected File name input field enabled");
    // The file type also has the text ".xls", thus only the value of the field tells the name.
    assert_eq!(field.value, "", "File name: expected an empty field");
}

#[when("the user clicks Cancel in the \"Open\" file picker")]
fn when_cancel_open_picker(world: &mut BddWorld) {
    world
        .click_widget("Cancel")
        .expect("click Cancel in Open picker");
}

/// The middle of the usual view is on the top face, thus the camera looks at the front first.
#[when("the user clicks the solid front face")]
fn when_click_solid_front_face(world: &mut BddWorld) {
    let (eye, target) = ([0.0, 0.0, 40.0], [0.0; 3]);
    super::constraint_ops::set_camera_view(world, eye, target, "solid-front-face");
    click_viewport_offset(world, 0, 0);
}
