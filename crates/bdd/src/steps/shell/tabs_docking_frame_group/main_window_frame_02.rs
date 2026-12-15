// SPDX-License-Identifier: GPL-2.0-only
//! Main window frame and accessibility black-box Cucumber steps (part 2 of 3) (#4307).

use crate::steps::shell::helpers::{set_flag, set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Restore replaces Maximize in the same position")]
fn then_steps_restore_replaces_maximize(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_restore_replaces_maximize",
    );
}

#[then("Maximize replaces Restore in the same position")]
fn then_steps_maximize_replaces_restore(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_maximize_replaces_restore",
    );
}

#[then("the ribbon and viewport lay out within the enlarged window")]
fn then_steps_enlarged_window_layout(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_enlarged_window_layout",
    );
}

#[then("the window returns to its previous size and position")]
fn then_steps_prior_window_bounds(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_prior_window_bounds");
}

#[given("the main window is restored")]
fn given_steps_remember_restored_part(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_steps_remember_restored_part",
        true,
    );
}

#[given("the main window is maximized")]
fn given_steps_remember_maximized_part(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_steps_remember_maximized_part",
        true,
    );
}

#[when("the user selects Minimize in the application bar")]
fn when_steps_minimize_part_window(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_minimize_part_window",
    );
}

#[then("the main window is minimized and its taskbar entry remains available")]
fn then_steps_minimized_with_taskbar_entry(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_minimized_with_taskbar_entry",
    );
}

#[when("the user activates the application from the taskbar")]
fn when_steps_activate_from_taskbar(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_activate_from_taskbar",
    );
}

#[then("the main window returns in the restored state")]
fn then_steps_returns_restored(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_returns_restored");
}

#[then("the main window returns in the maximized state")]
fn then_steps_returns_maximized(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_returns_maximized");
}

#[then("the same part and ribbon tab are active")]
fn then_steps_same_part_and_ribbon(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_same_part_and_ribbon",
    );
}

#[then("the displayed part retains its view orientation")]
fn then_steps_same_view_orientation(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_same_view_orientation",
    );
}

#[given("the main window is restored within the desktop work area")]
fn given_steps_restored_part_window(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_steps_restored_part_window",
        true,
    );
}

#[when("the user drags an empty region of the application bar within the work area")]
fn when_steps_drag_application_bar(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_steps_drag_application_bar",
    );
}

#[then("the entire window follows the drag without changing size")]
fn then_steps_window_moved_without_resize(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_window_moved_without_resize",
    );
}

#[then("the same part remains active in the viewport")]
fn then_steps_same_part_in_viewport(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_same_part_in_viewport",
    );
}

#[given("the MCAD Software is open in a restored window with an active part")]
fn given_steps_restored_window_with_saved_part(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_steps_restored_window_with_saved_part",
        true,
    );
}

#[when("the user drags the bottom right corner inward past the supported minimum size")]
fn when_steps_shrink_past_minimum(world: &mut BddWorld) {
    step_op(world, "main_window_frame", "when_steps_shrink_past_minimum");
}

#[then("the window stops shrinking at its minimum size")]
fn then_steps_minimum_window_bounds(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_minimum_window_bounds",
    );
}

#[then("Minimize, Maximize and Close remain fully visible and usable")]
fn then_steps_minimum_controls_usable(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_minimum_controls_usable",
    );
}

#[then("the active part remains displayed in the resized viewport")]
fn then_steps_minimum_viewport_keeps_part(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_minimum_viewport_keeps_part",
    );
}

#[then("File and the ribbon tabs appear on a separate row beneath the application bar")]
fn then_steps_ribbon_tabs_beneath_bar(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_ribbon_tabs_beneath_bar",
    );
}

#[then("the active tab's command panels are below the ribbon tab row")]
fn then_steps_panels_beneath_tabs(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_panels_beneath_tabs");
}

#[then("the window controls remain in the application bar")]
fn then_steps_controls_remain_in_bar(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_controls_remain_in_bar",
    );
}

#[given(regex = r"^the MCAD Software is open in a restored window showing (Home|an active part)$")]
fn given_steps_restored_window_in_context(world: &mut BddWorld, context: String) {
    set_kv(
        world,
        "main_window_frame.given_steps_restored_window_in_context",
        context,
    );
}

#[then("the application bar forms the top of the window with no separate system title bar")]
fn then_steps_application_bar_is_window_top(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_application_bar_is_window_top",
    );
}

#[then("quick access command icons sit at the leading side of the application bar")]
fn then_steps_quick_access_leads_bar(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_quick_access_leads_bar",
    );
}

#[then("the application or active document title occupies the same bar")]
fn then_steps_title_shares_bar(world: &mut BddWorld) {
    step_check(world, "main_window_frame", "then_steps_title_shares_bar");
}

#[then("Minimize, Maximize and Close sit at the trailing edge in that order")]
fn then_steps_controls_at_trailing_edge(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_steps_controls_at_trailing_edge",
    );
}

#[given("the MCAD Software is open with an active part document")]
fn given_ui_scaling_contract_open_with_active_part(world: &mut BddWorld) {
    set_flag(
        world,
        "main_window_frame.given_ui_scaling_contract_open_with_active_part",
        true,
    );
}

#[then(
    "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row"
)]
fn then_ui_scaling_contract_qat_transparent_with_brand_mark(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_ui_scaling_contract_qat_transparent_with_brand_mark",
    );
}

#[then("status bar telemetry renders in crisp tabular monospace at least 11px logical height")]
fn then_ui_scaling_contract_status_bar_telemetry_legible(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_ui_scaling_contract_status_bar_telemetry_legible",
    );
}

#[when("the user opens Application Options or Document Settings")]
fn when_ui_scaling_contract_open_application_options_dialog(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_ui_scaling_contract_open_application_options_dialog",
    );
}

#[then(
    "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs"
)]
fn then_ui_scaling_contract_settings_alignment_and_borders(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_ui_scaling_contract_settings_alignment_and_borders",
    );
}

#[then(
    "the dialog pins one unified OK, Apply, and Cancel footer at the bottom edge with no mid-body action buttons or empty bottom void"
)]
fn then_ui_scaling_contract_unified_dialog_footer(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_ui_scaling_contract_unified_dialog_footer",
    );
}
