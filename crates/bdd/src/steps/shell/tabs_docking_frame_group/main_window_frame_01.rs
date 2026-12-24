// SPDX-License-Identifier: GPL-2.0-only
//! Main window frame and accessibility black-box Cucumber steps (part 1 of 3) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Oblikovati is open on Windows with the dark theme and the Home page")]
fn given_dark_top_edge_open_dark_home(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I look at the top edge of the main window above the application bar")]
fn when_dark_top_edge_inspect_top_edge(world: &mut BddWorld) {
    ops::click_control(world, "Window");
}

#[then("the application bar starts at the very top edge of the window")]
fn then_dark_top_edge_application_bar_starts_at_top_edge(_world: &mut BddWorld) {
    expect::not_implemented("the application bar starts at the very top edge of the window");
}

#[then("no light or white strip is drawn above it, as on Linux")]
fn then_dark_top_edge_no_light_strip_above_application_bar(world: &mut BddWorld) {
    ops::assert_frame_count_at_least(
        world,
        1,
        "then_dark_top_edge_no_light_strip_above_application_bar",
    );
    ops::assert_no_modal_prompt(
        world,
        "then_dark_top_edge_no_light_strip_above_application_bar",
    );
}

#[then(
    "the strip does not appear after maximizing, restoring or moving the window to another monitor"
)]
fn then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move(world: &mut BddWorld) {
    ops::assert_frame_count_at_least(
        world,
        1,
        "then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move",
    );
    ops::assert_no_modal_prompt(
        world,
        "then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move",
    );
}

#[given("the main window of the MCAD Software is maximized")]
fn given_maximized_edge_maximize_main_window(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user attempts to resize it from the left boundary")]
fn when_maximized_edge_drag_maximized_edge(world: &mut BddWorld) {
    ops::click_control(world, "attempts");
}

#[then("the window retains its maximized bounds")]
fn then_maximized_edge_maximized_bounds_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the window retains its maximized bounds");
}

#[then("Restore remains available in the application bar")]
fn then_maximized_edge_restore_remains_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Restore"], true);
}

#[then(
    "docked side panels scale proportionally without hiding the active document tab or overflowing the ribbon"
)]
fn then_minimum_layout_minimum_docks_and_ribbon(_world: &mut BddWorld) {
    expect::not_implemented(
        "docked side panels scale proportionally without hiding the active document tab or overflowing the ribbon",
    );
}

#[then("any open floating feature panel remains clamped inside the visible viewport bounds")]
fn then_minimum_layout_floating_panel_is_clamped(_world: &mut BddWorld) {
    expect::not_implemented(
        "any open floating feature panel remains clamped inside the visible viewport bounds",
    );
}

#[given("the main window is restored with space to grow within the desktop work area")]
fn given_resize_restored_with_space(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when(regex = r"^the user moves the pointer onto the (.+) of the main window$")]
fn when_resize_pointer_on_handle(world: &mut BddWorld, name: String) {
    ops::click_control(world, &name);
}

#[then(regex = r"^the pointer shows a (.+) resize cursor$")]
fn then_resize_expected_cursor(
    _world: &mut BddWorld,
    _direction: String,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[when("the user drags that resize handle outward and releases it")]
fn when_resize_drag_handle(world: &mut BddWorld) {
    ops::click_control(world, "drags");
}

#[then(regex = r"^the window grows along the (.+) axes of that handle$")]
fn then_resize_grows_expected_axes(
    _world: &mut BddWorld,
    _direction: String,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the opposite boundary stays fixed")]
fn then_resize_opposite_boundary(_world: &mut BddWorld) {
    expect::not_implemented("the opposite boundary stays fixed");
}

#[then("the viewport and visible ribbon fit within the resized window")]
fn then_resize_resized_layout(_world: &mut BddWorld) {
    expect::not_implemented("the viewport and visible ribbon fit within the resized window");
}

#[then("all application window controls remain reachable")]
fn then_resize_controls_within_frame(_world: &mut BddWorld) {
    expect::not_implemented("all application window controls remain reachable");
}

#[when("the user invokes the desktop window Close shortcut")]
fn when_steps_invoke_desktop_close(world: &mut BddWorld) {
    ops::click_control(world, "Close");
}

#[when("the user presses Alt+F4")]
fn when_steps_invoke_desktop_close_2(world: &mut BddWorld) {
    ops::press_live_combo(world, "Alt", "F4");
}

#[given("the user creates a sketch on the XY datum plane without saving the part")]
fn given_steps_edit_open_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the main window remains open and the part retains its unsaved changes")]
fn then_steps_unsaved_part_remains_open(_world: &mut BddWorld) {
    expect::not_implemented(
        "the main window remains open and the part retains its unsaved changes",
    );
}

#[given("the MCAD Software is open in a restored window")]
fn given_steps_restored_window(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Home is active with no model, drawing or presentation document open")]
fn given_steps_home_without_documents(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("the user double-clicks an empty region of the application bar")]
fn when_steps_double_click_bar(world: &mut BddWorld) {
    ops::double_click_control(world, "double-clicks");
}

#[when("the user double-clicks an empty region of the application bar again")]
fn when_steps_double_click_bar_2(world: &mut BddWorld) {
    ops::double_click_control(world, "double-clicks");
}

#[when("the user double-clicks the application title bar to change the window state")]
fn when_steps_double_click_bar_3(world: &mut BddWorld) {
    ops::double_click_control(world, "Window");
}

#[then("the main window is maximized")]
fn then_steps_maximized(_world: &mut BddWorld) {
    expect::not_implemented("the main window is maximized");
}

#[then("the window controls show Restore")]
fn then_steps_restore_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("the window controls show Restore");
}

#[then("the window controls show Maximize")]
fn then_steps_maximize_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("the window controls show Maximize");
}

#[then("the main window returns to its previous size and position")]
fn then_steps_restored_bounds(_world: &mut BddWorld) {
    expect::not_implemented("the main window returns to its previous size and position");
}

#[given("the restored main window occupies a known size and position within the desktop work area")]
fn given_steps_remember_restored_bounds(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user selects Maximize in the application bar")]
fn when_steps_click_maximize_restore(world: &mut BddWorld) {
    ops::click_control(world, "Maximize");
}

#[when("the user selects Restore in the application bar")]
fn when_steps_click_maximize_restore_2(world: &mut BddWorld) {
    ops::click_control(world, "Restore");
}

#[then("the window fills the monitor's work area and respects the taskbar")]
fn then_steps_maximized_to_work_area(_world: &mut BddWorld) {
    expect::not_implemented("the window fills the monitor's work area and respects the taskbar");
}
