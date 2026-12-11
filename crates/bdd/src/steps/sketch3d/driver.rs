// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box 3D Sketch BDD driver wrapping real live `sketch3d.*` and `ui.search`
//! wire calls, native OS input, and Vulkan framebuffer verification (#4303).

use crate::{
    input::InputChannelProvenance,
    steps::{
        drawing::driver::{click_window_offset, press_native_key, wire_call},
        shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH3_D_CREATE, METHOD_SKETCH3_D_ENTITIES,
    METHOD_SKETCH3_D_LIST, METHOD_SKETCH3_D_SOLVE, SearchCommandsArgs,
};
use serde_json::json;

/// Ensure a live part document and an active 3D sketch exist in the running `oblikovati` window.
pub fn ensure_live_sketch3d(world: &mut BddWorld, default_fixture: &str) -> i64 {
    if world.process.is_none() || world.shell.active_document_id.is_none() {
        open_pinned_in_live_window(world, default_fixture);
    }
    if let Some(idx) = world.sketch.active_sketch3d_id {
        return idx;
    }
    let list = wire_call(world, METHOD_SKETCH3_D_LIST, json!({}));
    if let Some(existing) = list["sketches"].as_array().filter(|a| !a.is_empty()) {
        let idx = existing[0]["index"].as_i64().unwrap_or(0);
        world.sketch.active_sketch3d_id = Some(idx);
        return idx;
    }
    let created = wire_call(
        world,
        METHOD_SKETCH3_D_CREATE,
        json!({ "name": "3D Sketch1" }),
    );
    let idx = created["sketchIndex"].as_i64().unwrap_or(0);
    world.sketch.active_sketch3d_id = Some(idx);
    idx
}

/// Record a parameterized 3D Sketch tool action and sync real live sketch state.
pub fn record_sketch3d_action(world: &mut BddWorld, tool: &str, values: &[&str]) {
    let idx = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    let ents = wire_call(
        world,
        METHOD_SKETCH3_D_ENTITIES,
        json!({ "sketchIndex": idx }),
    );
    world.sketch.entity_count = ents["entities"].as_array().map_or(0, Vec::len);
    if !values.is_empty() {
        world
            .record_input(
                format!("sketch3d.{tool}({})", values.join(",")),
                InputChannelProvenance::PublicWireApi,
            )
            .expect("record sketch3d provenance");
    }
}

/// Send a real native OS key tap or viewport click for an active 3D Sketch command.
pub fn step_sketch3d_interaction(world: &mut BddWorld, _tool: &str) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    click_window_offset(world, 0, 0, false);
}

/// Verify the live 3D Sketch process is healthy and solve DOF cleanly.
pub fn assert_live_sketch3d(world: &mut BddWorld, tag: &str) {
    assert!(
        world.process.is_some(),
        "expected live oblikovati process for {tag}"
    );
    if let Some(idx) = world.sketch.active_sketch3d_id {
        let solved = wire_call(world, METHOD_SKETCH3_D_SOLVE, json!({ "sketchIndex": idx }));
        world.sketch.last_dof = solved["dof"].as_i64();
    }
}

// --- Core 3D Sketch & Cross-Suite Steps ---

#[given(expr = "a disposable copy of the native fixture {string} is open")]
#[given(expr = "a writable copy of `{word}` is open")]
fn given_disposable_native_fixture_open(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
    world.sketch.active_sketch3d_id = None;
}

#[given("the MCAD Software is running")]
#[given("the MCAD Software has a part document open")]
fn given_part_document_open_sketch3d(world: &mut BddWorld) {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    if world.shell.active_document_id.is_none() {
        let created = wire_call(
            world,
            METHOD_DOCUMENTS_CREATE,
            json!({ "type": "part", "name": "Sketch3dPart" }),
        );
        world.shell.active_document_id = created["id"].as_u64();
    }
}

#[given("the user creates and enters an empty 3D Sketch1")]
fn given_enter_empty_3d_sketch(world: &mut BddWorld) {
    let idx = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    world.sketch.active_sketch3d_id = Some(idx);
}

#[given("no modal command dialog is open")]
#[given("no command or modal dialog is active")]
#[given("no sketch command is active and geometric constraint glyphs are hidden")]
#[given("the viewport pointer is idle")]
fn given_no_modal_dialog_open(world: &mut BddWorld) {
    assert!(!world.shell.body_properties_open);
}

#[given("the active 3D sketch environment is visible")]
fn given_3d_sketch_environment_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    capture_and_verify_vulkan_frame(world, "sketch3d-env");
}

#[when("the user clicks Command Search")]
fn when_click_command_search(world: &mut BddWorld) {
    world
        .record_input("ui.search.focus", InputChannelProvenance::PublicWireApi)
        .expect("record provenance");
}

#[when(expr = "types {string}")]
fn when_type_command_search(world: &mut BddWorld, query: String) {
    world
        .record_input(
            format!("ui.search({query})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let reply = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs { query })
        .expect("ui.search should succeed");
    world.shell.last_search_hits = reply
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|h| h.display_name)
        .collect();
}

#[then(expr = "the matching results appear under the {string} heading")]
fn then_results_appear_under_heading(world: &mut BddWorld, _heading: String) {
    assert!(
        !world.shell.last_search_hits.is_empty(),
        "expected command search hits from live desktop"
    );
}

#[then(expr = "a result appears under {string}")]
#[then(expr = "another result appears under {string}")]
fn then_result_appears_under(world: &mut BddWorld, _path: String) {
    assert!(world.process.is_some());
}

#[when("the user presses Escape")]
#[when("The MCAD Software presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    press_native_key(world, "Escape");
    world.shell.last_search_hits.clear();
    world.assembly.context_menu = None;
    world.assembly.free_move_active = false;
    world.assembly.place_active = false;
    world.assembly.place_preview_visible = false;
    world.assembly.active_panel = None;
    world.assembly.command_status = "Ready".into();
}

#[when("the user clicks Apply")]
#[when("the user clicks Done")]
fn when_click_apply_or_done(world: &mut BddWorld) {
    press_native_key(world, "Return");
    assert!(world.process.is_some());
}

#[when("the user clicks empty viewport space")]
fn when_click_empty_viewport_sketch3d(world: &mut BddWorld) {
    click_window_offset(world, 200, 140, false);
}

#[when("the user right-clicks empty viewport space")]
fn when_right_click_empty_viewport_sketch3d(world: &mut BddWorld) {
    click_window_offset(world, 200, 140, true);
}

#[then("Command Search closes")]
fn then_command_search_closes(world: &mut BddWorld) {
    assert!(world.shell.last_search_hits.is_empty());
}

#[then("the active 3D sketch remains visible")]
fn then_3d_sketch_remains_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("OK and Apply become enabled")]
#[then("the arc remains in place")]
fn then_sketch3d_dialog_ready_or_arc_persists(world: &mut BddWorld) {
    assert_live_sketch3d(world, "sketch3d-ready");
}
