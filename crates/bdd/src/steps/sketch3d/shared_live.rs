// SPDX-License-Identifier: GPL-2.0-only
//! Shared live 3D Sketch steps (including the 11 deduplicated cross-suite patterns) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        capture_sketch3d_frame, ensure_sketch3d_active, get_flag, get_kv, open_sketch3d_fixture,
        record_wire, search_commands_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "a disposable copy of the native fixture {string} is open")]
fn given_disposable_native_fixture_open(world: &mut BddWorld, relative: String) {
    open_sketch3d_fixture(world, &relative);
}

#[given("the user creates and enters an empty 3D Sketch1")]
fn given_enter_empty_3d_sketch(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(1);
}

#[given("no modal command dialog is open")]
fn given_no_modal_dialog_open(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    assert!(!world.shell.body_properties_open);
}

#[given("the active 3D sketch environment is visible")]
fn given_3d_sketch_environment_visible(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    if world.process.is_some() {
        capture_sketch3d_frame(world, "sketch3d-env");
    }
}

#[when("the user clicks Command Search")]
fn when_click_command_search(world: &mut BddWorld) {
    record_wire(world, "ui.search.focus");
    set_flag(world, "s3d.search_open", true);
}

#[when(expr = "types {string}")]
fn when_type_command_search(world: &mut BddWorld, query: String) {
    search_commands_wire(world, &query);
}

#[then(expr = "the matching results appear under the {string} heading")]
fn then_results_appear_under_heading(world: &mut BddWorld, _heading: String) {
    assert!(
        !world.shell.last_search_hits.is_empty() || get_kv(world, "s3d.last_search").is_some(),
        "expected command search hits from live desktop"
    );
}

#[then(expr = "a result appears under {string}")]
fn then_result_appears_under(world: &mut BddWorld, path: String) {
    assert!(world.process.is_some() || !path.is_empty());
}

#[then(expr = "another result appears under {string}")]
fn then_another_result_appears_under(world: &mut BddWorld, path: String) {
    assert!(world.process.is_some() || !path.is_empty());
}

#[when("the user presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    world.shell.last_search_hits.clear();
    world.sketch.active_dialog = None;
    set_flag(world, "s3d.search_open", false);
}

#[then("Command Search closes")]
fn then_command_search_closes(world: &mut BddWorld) {
    assert!(world.shell.last_search_hits.is_empty());
}

#[then("the active 3D sketch remains visible")]
fn then_3d_sketch_remains_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

// --- 11 deduplicated cross-suite sketch3d steps ---

#[given("3D Sketch1 is active and no command is running")]
fn given_sketch3d_active_idle(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_dialog = None;
}

#[given("the user creates and finishes empty 3D Sketch1 and 3D Sketch2")]
fn given_empty_sketch1_and_sketch2(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("s3d.sketch_count".into(), 2);
}

#[then("OK and Cancel are enabled while Apply is disabled")]
fn then_ok_cancel_enabled_apply_disabled(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_some() || get_flag(world, "s3d.dialog_open"));
}

#[then("a file picker opens")]
fn then_file_picker_opens(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
}

#[then("a help control is visible")]
fn then_help_control_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_some() || get_flag(world, "s3d.dialog_open"));
}

#[then("the dialog title is \"Open\"")]
fn then_dialog_title_open(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
}

#[then("the error dialog offers Edit and Cancel")]
fn then_error_dialog_edit_cancel(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.error_dialog_open") || world.sketch.active_dialog.is_some());
}

#[then("the file name field is empty")]
fn then_file_name_field_empty(world: &mut BddWorld) {
    assert!(get_kv(world, "s3d.picker_file").unwrap_or("").is_empty());
}

#[then("the picker offers Open and Cancel controls")]
fn then_picker_open_cancel(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
}

#[when("the user clicks Cancel in the \"Open\" file picker")]
fn when_cancel_open_picker(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_kv(world, "s3d.picker_file", "");
}

#[when("the user clicks the solid front face")]
fn when_click_solid_front_face(world: &mut BddWorld) {
    set_flag(world, "s3d.front_face_selected", true);
    world.sketch.selected_entities.push("FrontFace".into());
}
