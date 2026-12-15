// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part A (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with the full ribbon displayed")]
fn command_geometry_full_ribbon_on_part(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "command_geometry_full_ribbon_on_part",
    );
}

#[when("the user inspects the 3D Model, Sketch, Tools, Manage, View, and Annotate ribbons")]
fn command_geometry_inspect_full_ribbons(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "command_geometry_inspect_full_ribbons",
    );
}

#[then(
    "every split-button dropdown marker stays strictly inside its own command bounds without overlapping adjacent command icons"
)]
fn command_geometry_split_markers_fit(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "command_geometry_split_markers_fit",
    );
}

#[then(
    "single-command groups use full-height large buttons rather than leaving vertical empty space below a single row"
)]
fn command_geometry_single_commands_use_large_icons(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "command_geometry_single_commands_use_large_icons",
    );
}

#[then(
    "labeled ribbon combo boxes on Tools and View consistently place each label to the left of its selector"
)]
fn command_geometry_combo_labels_are_leading(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "command_geometry_combo_labels_are_leading",
    );
}

#[then(
    "the trailing ribbon display control menu opens clamped within the application window bounds"
)]
fn command_geometry_display_menu_is_clamped(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "command_geometry_display_menu_is_clamped",
    );
}

#[given("the Tools ribbon is minimized to panel buttons")]
#[given("the Tools ribbon displays compact panel buttons")]
fn compact_options_compact_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "compact_options_compact_tools");
}

#[when("the user clicks the Options panel button")]
#[when("the user clicks the Options panel button again")]
fn compact_options_click_options(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "compact_options_click_options");
}

#[then("the temporary Options command panel appears below the button strip")]
#[then("the temporary Options command panel remains visible")]
#[then("a temporary Options panel opens below the ribbon")]
#[then("the Options commands appear in a temporary panel below the buttons")]
#[then("the temporary Options panel remains visible")]
fn compact_options_options_panel_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_options_panel_visible",
    );
}

#[then("the Options panel button is highlighted")]
#[then("the Options panel button remains highlighted")]
fn compact_options_options_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_options_highlighted",
    );
}

#[when("the user opens the ribbon display-mode menu")]
fn compact_options_open_display_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "compact_options_open_display_menu");
}

#[then(expr = "the menu shows {string} as selected")]
fn compact_options_display_mode_checked(world: &mut BddWorld, label: String) {
    set_kv(world, "ribbon_display.label", label);
    step_check(
        world,
        "ribbon_display",
        "compact_options_display_mode_checked",
    );
}

#[when(expr = "the user selects {string}")]
fn compact_options_select_display_mode(world: &mut BddWorld, label: String) {
    set_kv(world, "ribbon_display.label", label);
    step_op(
        world,
        "ribbon_display",
        "compact_options_select_display_mode",
    );
}

#[then("the temporary Options command panel closes")]
#[then("the temporary Options panel closes")]
fn compact_options_options_panel_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_options_panel_closed",
    );
}

#[then("the ribbon displays tabs without a permanent panel-button strip")]
fn compact_options_tabs_without_panels(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_tabs_without_panels",
    );
}

#[when("the user clicks the selected Tools tab")]
fn compact_options_click_selected_tools(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "compact_options_click_selected_tools",
    );
}

#[when("the user clicks the Options title at the bottom of that panel")]
fn compact_options_click_options_panel_title(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "compact_options_click_options_panel_title",
    );
}

#[then("the Tools panel buttons remain visible")]
#[then("the compact Tools panel buttons remain visible")]
#[then("the compact panel buttons remain visible")]
fn compact_options_tools_buttons_remain(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_tools_buttons_remain",
    );
}

#[then("it shows Application Options, Document Settings and Customize")]
fn compact_options_options_main_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_options_main_commands",
    );
}

#[then("it also shows Reset UI Layout and iLogic Configuration")]
fn compact_options_options_additional_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "compact_options_options_additional_commands",
    );
}

#[then("it also shows Reset UI Layout")]
fn compact_options_reset_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "compact_options_reset_is_visible");
}

#[when("the user clicks a face of the part outside the panel")]
fn compact_options_click_face_outside_panel(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "compact_options_click_face_outside_panel",
    );
}

#[given(
    "the display control is configured to toggle between the full ribbon and compact group buttons"
)]
fn context_control_compact_policy_with_full_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "context_control_compact_policy_with_full_ribbon",
    );
}

#[then("the panel context menu opens")]
fn context_control_context_menu_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "context_control_context_menu_visible",
    );
}

#[when("the user clicks the ribbon display control to restore the full ribbon")]
#[when("the user clicks the ribbon display control")]
#[when("the user clicks the ribbon display control again")]
fn context_control_native_display_click(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "context_control_native_display_click",
    );
}

#[then("the context menu remains closed")]
fn context_control_context_menu_closed(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "context_control_context_menu_closed",
    );
}

#[then("the 3D Model ribbon shows compact group buttons")]
fn context_control_model_compact(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "context_control_model_compact");
}

#[then("the full 3D Model ribbon returns")]
fn context_control_model_full(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "context_control_model_full");
}

#[given("a part is active in the MCAD Software with the full Tools ribbon displayed")]
fn document_settings_part_with_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "document_settings_part_with_tools");
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full Tools ribbon displayed in the MCAD Software"
)]
fn document_settings_named_part_with_tools(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "document_settings_named_part_with_tools",
    );
}

#[given("the narrow window shows Options as a compact panel button")]
fn document_settings_narrow_options(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "document_settings_narrow_options");
}

#[when("the user opens the Options panel")]
fn document_settings_open_options(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "document_settings_open_options");
}

#[when("the user selects Document Settings")]
fn document_settings_open_document_settings(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "document_settings_open_document_settings",
    );
}
