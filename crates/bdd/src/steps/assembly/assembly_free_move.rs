// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-free-move` (#4302).

use crate::{
    KEYSYM_SHIFT_L,
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, target_name, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::{Duration, Instant};

const FREE_MOVE_PROMPT: &str = "Drag a component to a new location";
const FREE_MOVE_GROUNDED: &str = "Cannot drag ground component";

fn wait_free_move_active(world: &BddWorld) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if world.find_widget(FREE_MOVE_PROMPT).is_ok()
            || world.find_widget(FREE_MOVE_GROUNDED).is_ok()
        {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    wait_for_widget(world, FREE_MOVE_PROMPT);
}

fn first_ungrounded_name(world: &BddWorld) -> String {
    list_occurrences(world)
        .into_iter()
        .find(|o| !o.grounded)
        .map(|o| o.name)
        .unwrap_or_else(|| {
            panic!(
                "expected at least one ungrounded occurrence in {:?}",
                world.assembly.occurrence_names
            )
        })
}

#[given("no assembly geometry is selected and no text field has focus")]
fn no_assembly_geometry_selected(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.selected_occurrence = None;
    world.tap_key("Escape").expect("dismiss active command");
}

#[when("the user presses V")]
fn user_presses_v(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if let Some(win) = world.shell.os_window.as_ref() {
        let [wx, wy, ww, wh] = win.bounds;
        world
            .click_at([wx.saturating_add(ww / 2), wy.saturating_add(wh / 2)])
            .expect("focus viewport before pressing V");
        std::thread::sleep(Duration::from_millis(120));
    }
    world
        .key_combo(&[KEYSYM_SHIFT_L], b'v' as u32)
        .expect("press Shift+V for Free Move");
}

#[when("the user presses Escape twice")]
fn user_presses_escape_twice(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape first time");
    std::thread::sleep(Duration::from_millis(120));
    world.tap_key("Escape").expect("press Escape second time");
}

#[then("the Free Move ribbon command is active")]
fn free_move_ribbon_command_is_active(world: &mut BddWorld) {
    wait_free_move_active(world);
}

#[then("the Free Move ribbon command is inactive")]
fn free_move_ribbon_command_is_inactive(world: &mut BddWorld) {
    assert_widget_absent(world, "Drag a component to a new location");
}

#[given("a disposable native assembly contains an ungrounded occurrence")]
fn disposable_assembly_with_ungrounded_occurrence(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/two-occurrences-ungrounded.oad");
    let ungrounded = first_ungrounded_name(world);
    world.assembly.selected_occurrence = Some(ungrounded);
}

#[given("the occurrence is selected in the browser")]
fn occurrence_is_selected_in_browser(world: &mut BddWorld) {
    let target = world
        .assembly
        .selected_occurrence
        .clone()
        .unwrap_or_else(|| first_ungrounded_name(world));
    click_widget_live(world, &target);
    world.assembly.selected_occurrence = Some(target);
}

#[when("the user chooses Free Move from the Assemble ribbon")]
fn user_chooses_free_move_from_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Free Move");
}

#[then("the command status requests dragging a component to a new location")]
fn command_status_requests_dragging_component(world: &mut BddWorld) {
    wait_for_widget(world, "Drag a component to a new location");
}

#[then("the occurrence browser row remains highlighted")]
fn occurrence_browser_row_remains_highlighted(world: &mut BddWorld) {
    let name = target_name(world);
    wait_for_widget(world, &name);
    assert_eq!(
        world.assembly.selected_occurrence.as_deref(),
        Some(name.as_str()),
        "expected occurrence browser row {name:?} highlighted"
    );
}
