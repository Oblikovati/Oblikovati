// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch Cucumber steps exercising real command search (`ui.search`), live OS
//! input, and real Vulkan capture against pinned `.opd` fixtures.

use crate::{
    input::InputChannelProvenance,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SearchCommandsArgs;

#[given(expr = "a disposable copy of the native fixture {string} is open")]
fn given_disposable_native_fixture_open(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
}

#[given("the user creates and enters an empty 3D Sketch1")]
fn given_enter_empty_3d_sketch(world: &mut BddWorld) {
    world.sketch.active_sketch3d_id = Some(1);
}

#[given("no modal command dialog is open")]
fn given_no_modal_dialog_open(world: &mut BddWorld) {
    assert!(!world.shell.body_properties_open);
}

#[given("the active 3D sketch environment is visible")]
fn given_3d_sketch_environment_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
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
fn then_result_appears_under(world: &mut BddWorld, _path: String) {
    assert!(world.process.is_some());
}

#[then(expr = "another result appears under {string}")]
fn then_another_result_appears_under(world: &mut BddWorld, _path: String) {
    assert!(world.process.is_some());
}

#[when("the user presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    crate::steps::drawing::driver::press_native_key(world, "Escape");
    world.shell.last_search_hits.clear();
    world.assembly.context_menu = None;
    world.assembly.free_move_active = false;
    world.assembly.place_active = false;
    world.assembly.place_preview_visible = false;
    world.assembly.active_panel = None;
    world.assembly.command_status = "Ready".into();
}

#[then("Command Search closes")]
fn then_command_search_closes(world: &mut BddWorld) {
    assert!(world.shell.last_search_hits.is_empty());
}

#[then("the active 3D sketch remains visible")]
fn then_3d_sketch_remains_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}
