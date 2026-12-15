// SPDX-License-Identifier: GPL-2.0-only
//! Main window frame and accessibility black-box Cucumber steps (part 1 of 3) (#4307).

use crate::steps::shell::helpers::{set_flag, set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Oblikovati is open on Windows with the dark theme and the Home page")]
fn given_dark_top_edge_open_dark_home(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_dark_top_edge_open_dark_home",
        true,
    );
}

#[when("I look at the top edge of the main window above the application bar")]
fn when_dark_top_edge_inspect_top_edge(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_dark_top_edge_inspect_top_edge",
    );
}

#[then("the application bar starts at the very top edge of the window")]
fn then_dark_top_edge_application_bar_starts_at_top_edge(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_dark_top_edge_application_bar_starts_at_top_edge",
    );
}

#[then("no light or white strip is drawn above it, as on Linux")]
fn then_dark_top_edge_no_light_strip_above_application_bar(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_dark_top_edge_no_light_strip_above_application_bar",
    );
}

#[then(
    "the strip does not appear after maximizing, restoring or moving the window to another monitor"
)]
fn then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move",
    );
}

#[given("the main window of the MCAD Software is maximized")]
fn given_maximized_edge_maximize_main_window(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_maximized_edge_maximize_main_window",
        true,
    );
}

#[when("the user attempts to resize it from the left boundary")]
fn when_maximized_edge_drag_maximized_edge(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_maximized_edge_drag_maximized_edge",
    );
}

#[then("the window retains its maximized bounds")]
fn then_maximized_edge_maximized_bounds_unchanged(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_maximized_edge_maximized_bounds_unchanged",
    );
}

#[then("Restore remains available in the application bar")]
fn then_maximized_edge_restore_remains_available(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_maximized_edge_restore_remains_available",
    );
}

#[then(
    "docked side panels scale proportionally without hiding the active document tab or overflowing the ribbon"
)]
fn then_minimum_layout_minimum_docks_and_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_minimum_layout_minimum_docks_and_ribbon",
    );
}

#[then("any open floating feature panel remains clamped inside the visible viewport bounds")]
fn then_minimum_layout_floating_panel_is_clamped(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_minimum_layout_floating_panel_is_clamped",
    );
}

#[given("the main window is restored with space to grow within the desktop work area")]
fn given_resize_restored_with_space(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_resize_restored_with_space",
        true,
    );
}

#[when(regex = r"^the user moves the pointer onto the (.+) of the main window$")]
fn when_resize_pointer_on_handle(world: &mut BddWorld, name: String) {
    set_kv(
        world,
        "main_window_frame.when_resize_pointer_on_handle",
        name,
    );
    step_op(world, "main_window_frame", "when_resize_pointer_on_handle");
}

#[then(regex = r"^the pointer shows a (.+) resize cursor$")]
fn then_resize_expected_cursor(world: &mut BddWorld, direction: String) {
    set_kv(
        world,
        "main_window_frame.then_resize_expected_cursor",
        direction,
    );
    step_check(world, "main_window_frame", "then_resize_expected_cursor");
}

#[when("the user drags that resize handle outward and releases it")]
fn when_resize_drag_handle(world: &mut BddWorld) {
    step_op(world, "main_window_frame", "when_resize_drag_handle");
}

#[then(regex = r"^the window grows along the (.+) axes of that handle$")]
fn then_resize_grows_expected_axes(world: &mut BddWorld, direction: String) {
    set_kv(
        world,
        "main_window_frame.then_resize_grows_expected_axes",
        direction,
    );
    step_check(
        world,
        "main_window_frame",
        "then_resize_grows_expected_axes",
    );
}

#[then("the opposite boundary stays fixed")]
fn then_resize_opposite_boundary(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_resize_opposite_boundary");
}

#[then("the viewport and visible ribbon fit within the resized window")]
fn then_resize_resized_layout(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_resize_resized_layout");
}

#[then("all application window controls remain reachable")]
fn then_resize_controls_within_frame(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_resize_controls_within_frame",
    );
}

#[when("the user invokes the desktop window Close shortcut")]
fn when_steps_invoke_desktop_close(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_invoke_desktop_close",
    );
}

#[when("the user presses Alt+F4")]
fn when_steps_invoke_desktop_close_2(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_invoke_desktop_close_2",
    );
}

#[given("the user creates a sketch on the XY datum plane without saving the part")]
fn given_steps_edit_open_part(world: &mut BddWorld) {
    set_flag(world, "main_window_frame.given_steps_edit_open_part", true);
}

#[then("the main window remains open and the part retains its unsaved changes")]
fn then_steps_unsaved_part_remains_open(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_unsaved_part_remains_open",
    );
}

#[given("the MCAD Software is open in a restored window")]
fn given_steps_restored_window(world: &mut BddWorld) {
    set_flag(world, "main_window_frame.given_steps_restored_window", true);
}

#[given("Home is active with no model, drawing or presentation document open")]
fn given_steps_home_without_documents(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_steps_home_without_documents",
        true,
    );
}

#[when("the user double-clicks an empty region of the application bar")]
fn when_steps_double_click_bar(world: &mut BddWorld) {
    step_op(world, "main_window_frame", "when_steps_double_click_bar");
}

#[when("the user double-clicks an empty region of the application bar again")]
fn when_steps_double_click_bar_2(world: &mut BddWorld) {
    step_op(world, "main_window_frame", "when_steps_double_click_bar_2");
}

#[when("the user double-clicks the application title bar to change the window state")]
fn when_steps_double_click_bar_3(world: &mut BddWorld) {
    step_op(world, "main_window_frame", "when_steps_double_click_bar_3");
}

#[then("the main window is maximized")]
fn then_steps_maximized(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_maximized");
}

#[then("the window controls show Restore")]
fn then_steps_restore_tooltip(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_restore_tooltip");
}

#[then("the window controls show Maximize")]
fn then_steps_maximize_tooltip(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_maximize_tooltip");
}

#[then("the main window returns to its previous size and position")]
fn then_steps_restored_bounds(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_restored_bounds");
}

#[given("the restored main window occupies a known size and position within the desktop work area")]
fn given_steps_remember_restored_bounds(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_steps_remember_restored_bounds",
        true,
    );
}

#[when("the user selects Maximize in the application bar")]
fn when_steps_click_maximize_restore(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_click_maximize_restore",
    );
}

#[when("the user selects Restore in the application bar")]
fn when_steps_click_maximize_restore_2(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_click_maximize_restore_2",
    );
}

#[then("the window fills the monitor's work area and respects the taskbar")]
fn then_steps_maximized_to_work_area(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_maximized_to_work_area",
    );
}
