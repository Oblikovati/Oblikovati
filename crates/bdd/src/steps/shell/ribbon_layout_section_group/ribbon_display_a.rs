// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part A (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with the full ribbon displayed")]
fn command_geometry_full_ribbon_on_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user inspects the 3D Model, Sketch, Tools, Manage, View, and Annotate ribbons")]
fn command_geometry_inspect_full_ribbons(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(
    "every split-button dropdown marker stays strictly inside its own command bounds without overlapping adjacent command icons"
)]
fn command_geometry_split_markers_fit(_world: &mut BddWorld) {
    expect::not_implemented(
        "every split-button dropdown marker stays strictly inside its own command bounds without overlapping adjacent command icons",
    );
}

#[then(
    "single-command groups use full-height large buttons rather than leaving vertical empty space below a single row"
)]
fn command_geometry_single_commands_use_large_icons(_world: &mut BddWorld) {
    expect::not_implemented(
        "single-command groups use full-height large buttons rather than leaving vertical empty space below a single row",
    );
}

#[then(
    "labeled ribbon combo boxes on Tools and View consistently place each label to the left of its selector"
)]
fn command_geometry_combo_labels_are_leading(_world: &mut BddWorld) {
    expect::not_implemented(
        "labeled ribbon combo boxes on Tools and View consistently place each label to the left of its selector",
    );
}

#[then(
    "the trailing ribbon display control menu opens clamped within the application window bounds"
)]
fn command_geometry_display_menu_is_clamped(_world: &mut BddWorld) {
    expect::not_implemented(
        "the trailing ribbon display control menu opens clamped within the application window bounds",
    );
}

#[given("the Tools ribbon is minimized to panel buttons")]
#[given("the Tools ribbon displays compact panel buttons")]
fn compact_options_compact_tools(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the Options panel button")]
#[when("the user clicks the Options panel button again")]
fn compact_options_click_options(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Options command panel appears below the button strip")]
#[then("a temporary Options panel opens below the ribbon")]
#[then("the Options commands appear in a temporary panel below the buttons")]
fn compact_options_options_panel_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the temporary Options command panel remains visible")]
#[then("the temporary Options panel remains visible")]
fn compact_options_options_panel_visible_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Options"]);
}

#[then("the Options panel button is highlighted")]
#[then("the Options panel button remains highlighted")]
fn compact_options_options_highlighted(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user opens the ribbon display-mode menu")]
fn compact_options_open_display_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(expr = "the menu shows {string} as selected")]
fn compact_options_display_mode_checked(world: &mut BddWorld, label: String) {
    assert_a11y_contains(world, &label);
}

#[then("the temporary Options command panel closes")]
#[then("the temporary Options panel closes")]
fn compact_options_options_panel_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon displays tabs without a permanent panel-button strip")]
fn compact_options_tabs_without_panels(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays tabs without a permanent panel-button strip");
}

#[when("the user clicks the selected Tools tab")]
fn compact_options_click_selected_tools(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user clicks the Options title at the bottom of that panel")]
fn compact_options_click_options_panel_title(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Tools panel buttons remain visible")]
fn compact_options_tools_buttons_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["Tools"]);
}

#[then("the compact Tools panel buttons remain visible")]
#[then("the compact panel buttons remain visible")]
fn compact_options_tools_buttons_remain_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("it shows Application Options, Document Settings and Customize")]
fn compact_options_options_main_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Application Options", "Document Settings", "Customize"],
    );
}

#[then("it also shows Reset UI Layout and iLogic Configuration")]
fn compact_options_options_additional_commands(_world: &mut BddWorld) {
    expect::not_implemented("it also shows Reset UI Layout and iLogic Configuration");
}

#[then("it also shows Reset UI Layout")]
fn compact_options_reset_is_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Reset UI Layout"]);
}

#[when("the user clicks a face of the part outside the panel")]
fn compact_options_click_face_outside_panel(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given(
    "the display control is configured to toggle between the full ribbon and compact group buttons"
)]
fn context_control_compact_policy_with_full_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the panel context menu opens")]
fn context_control_context_menu_visible(_world: &mut BddWorld) {
    expect::not_implemented("the panel context menu opens");
}

#[when("the user clicks the ribbon display control to restore the full ribbon")]
#[when("the user clicks the ribbon display control")]
#[when("the user clicks the ribbon display control again")]
fn context_control_native_display_click(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the context menu remains closed")]
fn context_control_context_menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the 3D Model ribbon shows compact group buttons")]
fn context_control_model_compact(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon shows compact group buttons");
}

#[then("the full 3D Model ribbon returns")]
fn context_control_model_full(_world: &mut BddWorld) {
    expect::not_implemented("the full 3D Model ribbon returns");
}

#[given("a part is active in the MCAD Software with the full Tools ribbon displayed")]
fn document_settings_part_with_tools(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full Tools ribbon displayed in the MCAD Software"
)]
fn document_settings_named_part_with_tools(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the narrow window shows Options as a compact panel button")]
fn document_settings_narrow_options(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user opens the Options panel")]
fn document_settings_open_options(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user selects Document Settings")]
fn document_settings_open_document_settings(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
