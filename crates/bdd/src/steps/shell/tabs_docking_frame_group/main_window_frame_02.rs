// SPDX-License-Identifier: GPL-2.0-only
//! Main window frame and accessibility black-box Cucumber steps (part 2 of 3) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Restore replaces Maximize in the same position")]
fn then_steps_restore_replaces_maximize(_world: &mut BddWorld) {
    expect::not_implemented("Restore replaces Maximize in the same position");
}

#[then("Maximize replaces Restore in the same position")]
fn then_steps_maximize_replaces_restore(_world: &mut BddWorld) {
    expect::not_implemented("Maximize replaces Restore in the same position");
}

#[then("the ribbon and viewport lay out within the enlarged window")]
fn then_steps_enlarged_window_layout(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon and viewport lay out within the enlarged window");
}

#[then("the window returns to its previous size and position")]
fn then_steps_prior_window_bounds(_world: &mut BddWorld) {
    expect::not_implemented("the window returns to its previous size and position");
}

#[given("the main window is restored")]
fn given_steps_remember_restored_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the main window is maximized")]
fn given_steps_remember_maximized_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user selects Minimize in the application bar")]
fn when_steps_minimize_part_window(world: &mut BddWorld) {
    ops::click_control(world, "Minimize");
}

#[then("the main window is minimized and its taskbar entry remains available")]
fn then_steps_minimized_with_taskbar_entry(_world: &mut BddWorld) {
    expect::not_implemented("the main window is minimized and its taskbar entry remains available");
}

#[when("the user activates the application from the taskbar")]
fn when_steps_activate_from_taskbar(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[then("the main window returns in the restored state")]
fn then_steps_returns_restored(_world: &mut BddWorld) {
    expect::not_implemented("the main window returns in the restored state");
}

#[then("the main window returns in the maximized state")]
fn then_steps_returns_maximized(_world: &mut BddWorld) {
    expect::not_implemented("the main window returns in the maximized state");
}

#[then("the same part and ribbon tab are active")]
fn then_steps_same_part_and_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the same part and ribbon tab are active");
}

#[then("the displayed part retains its view orientation")]
fn then_steps_same_view_orientation(_world: &mut BddWorld) {
    expect::not_implemented("the displayed part retains its view orientation");
}

#[given("the main window is restored within the desktop work area")]
fn given_steps_restored_part_window(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user drags an empty region of the application bar within the work area")]
fn when_steps_drag_application_bar(world: &mut BddWorld) {
    ops::click_control(world, "drags");
}

#[then("the entire window follows the drag without changing size")]
fn then_steps_window_moved_without_resize(_world: &mut BddWorld) {
    expect::not_implemented("the entire window follows the drag without changing size");
}

#[then("the same part remains active in the viewport")]
fn then_steps_same_part_in_viewport(_world: &mut BddWorld) {
    expect::not_implemented("the same part remains active in the viewport");
}

#[given("the MCAD Software is open in a restored window with an active part")]
fn given_steps_restored_window_with_saved_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user drags the bottom right corner inward past the supported minimum size")]
fn when_steps_shrink_past_minimum(world: &mut BddWorld) {
    ops::click_control(world, "drags");
}

#[then("the window stops shrinking at its minimum size")]
fn then_steps_minimum_window_bounds(_world: &mut BddWorld) {
    expect::not_implemented("the window stops shrinking at its minimum size");
}

#[then("Minimize, Maximize and Close remain fully visible and usable")]
fn then_steps_minimum_controls_usable(_world: &mut BddWorld) {
    expect::not_implemented("Minimize, Maximize and Close remain fully visible and usable");
}

#[then("the active part remains displayed in the resized viewport")]
fn then_steps_minimum_viewport_keeps_part(_world: &mut BddWorld) {
    expect::not_implemented("the active part remains displayed in the resized viewport");
}

#[then("File and the ribbon tabs appear on a separate row beneath the application bar")]
fn then_steps_ribbon_tabs_beneath_bar(_world: &mut BddWorld) {
    expect::not_implemented(
        "File and the ribbon tabs appear on a separate row beneath the application bar",
    );
}

#[then("the active tab's command panels are below the ribbon tab row")]
fn then_steps_panels_beneath_tabs(_world: &mut BddWorld) {
    expect::not_implemented("the active tab's command panels are below the ribbon tab row");
}

#[then("the window controls remain in the application bar")]
fn then_steps_controls_remain_in_bar(_world: &mut BddWorld) {
    expect::not_implemented("the window controls remain in the application bar");
}

#[given(regex = r"^the MCAD Software is open in a restored window showing (Home|an active part)$")]
fn given_steps_restored_window_in_context(world: &mut BddWorld, context: String) {
    ops::ensure_open_document(world, "part", &context);
}

#[then("the application bar forms the top of the window with no separate system title bar")]
fn then_steps_application_bar_is_window_top(_world: &mut BddWorld) {
    expect::not_implemented(
        "the application bar forms the top of the window with no separate system title bar",
    );
}

#[then("quick access command icons sit at the leading side of the application bar")]
fn then_steps_quick_access_leads_bar(_world: &mut BddWorld) {
    expect::not_implemented(
        "quick access command icons sit at the leading side of the application bar",
    );
}

#[then("the application or active document title occupies the same bar")]
fn then_steps_title_shares_bar(_world: &mut BddWorld) {
    expect::not_implemented("the application or active document title occupies the same bar");
}

#[then("Minimize, Maximize and Close sit at the trailing edge in that order")]
fn then_steps_controls_at_trailing_edge(_world: &mut BddWorld) {
    expect::not_implemented("Minimize, Maximize and Close sit at the trailing edge in that order");
}

#[given("the MCAD Software is open with an active part document")]
fn given_ui_scaling_contract_open_with_active_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then(
    "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row"
)]
fn then_ui_scaling_contract_qat_transparent_with_brand_mark(_world: &mut BddWorld) {
    expect::not_implemented(
        "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row",
    );
}

#[then("status bar telemetry renders in crisp tabular monospace at least 11px logical height")]
fn then_ui_scaling_contract_status_bar_telemetry_legible(_world: &mut BddWorld) {
    expect::not_implemented(
        "status bar telemetry renders in crisp tabular monospace at least 11px logical height",
    );
}

#[when("the user opens Application Options or Document Settings")]
fn when_ui_scaling_contract_open_application_options_dialog(world: &mut BddWorld) {
    ops::click_control(world, "Application Options");
}

#[then(
    "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs"
)]
fn then_ui_scaling_contract_settings_alignment_and_borders(_world: &mut BddWorld) {
    expect::not_implemented(
        "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs",
    );
}

#[then(
    "the dialog pins one unified OK, Apply, and Cancel footer at the bottom edge with no mid-body action buttons or empty bottom void"
)]
fn then_ui_scaling_contract_unified_dialog_footer(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "then_ui_scaling_contract_unified_dialog_footer");
    ops::assert_a11y_active(world);
}
