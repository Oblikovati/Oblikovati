// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part E (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then(
    "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds"
)]
fn quiet_tiles_contract_expandable_captions_and_split_chevrons(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "quiet_tiles_contract_expandable_captions_and_split_chevrons",
    );
}

#[then(
    "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge"
)]
fn quiet_tiles_contract_trailing_display_controls_clamped(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "quiet_tiles_contract_trailing_display_controls_clamped",
    );
}

#[when("the user switches to the Sketch tab at wide desktop width")]
fn quiet_tiles_contract_switch_to_sketch_wide(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "quiet_tiles_contract_switch_to_sketch_wide",
    );
}

#[then(
    "ribbon panels remain expanded whenever sufficient width exists and do not prematurely collapse trailing groups while more than 120px of empty ribbon remains"
)]
fn quiet_tiles_contract_sketch_panels_stay_expanded(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "quiet_tiles_contract_sketch_panels_stay_expanded",
    );
}

#[given("a part with an editable sketch is active in the MCAD Software")]
fn sketch_exit_editable_sketch_active(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_editable_sketch_active",
    );
}

#[given("the full Sketch command groups are visible")]
fn sketch_exit_prepare_full_sketch_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_prepare_full_sketch_ribbon",
    );
}

#[then("the full Sketch command groups are visible")]
fn sketch_exit_full_sketch_ribbon(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "sketch_exit_full_sketch_ribbon");
}

#[then("the command groups disappear and the ribbon tabs remain visible")]
fn sketch_exit_sketch_tabs_without_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "sketch_exit_sketch_tabs_without_commands",
    );
}

#[given("a part containing an existing extrusion and sketch is active in the MCAD Software")]
fn sketch_exit_part_with_existing_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_part_with_existing_sketch",
    );
}

#[given("the ribbon is minimized to tabs with Tools selected")]
fn sketch_exit_minimized_tools_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_minimized_tools_ribbon",
    );
}

#[when("the user expands the extrusion in the model browser")]
fn sketch_exit_expand_existing_extrusion(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_expand_existing_extrusion",
    );
}

#[when("the user double-clicks its sketch")]
fn sketch_exit_edit_existing_sketch_by_double_click(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_edit_existing_sketch_by_double_click",
    );
}

#[then("the Sketch tab is selected while the ribbon remains minimized to tabs")]
fn sketch_exit_sketch_selected_without_commands(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "sketch_exit_sketch_selected_without_commands",
    );
}

#[then("temporary Tools command groups appear beneath the tabs")]
fn sketch_exit_temporary_tools_with_sketch(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "sketch_exit_temporary_tools_with_sketch",
    );
}

#[then("Finish is available in an Exit group")]
fn sketch_exit_finish_in_exit_group(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "sketch_exit_finish_in_exit_group");
}

#[then("the ribbon remains minimized to tabs with Tools selected")]
fn sketch_exit_minimized_tools_selected(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "sketch_exit_minimized_tools_selected",
    );
}

#[given("an existing sketch is being edited in the MCAD Software")]
fn sketch_exit_existing_sketch_under_edit(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_existing_sketch_under_edit",
    );
}

#[given("the Sketch ribbon is minimized to tabs")]
fn sketch_exit_minimized_sketch_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "sketch_exit_minimized_sketch_ribbon",
    );
}

#[when("the user clicks the Sketch tab")]
fn sketch_exit_open_sketch_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "sketch_exit_open_sketch_tab");
}

#[then("the Sketch command groups appear temporarily beneath the tabs")]
fn sketch_exit_temporary_sketch_groups(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "sketch_exit_temporary_sketch_groups",
    );
}

#[then("the temporary ribbon includes the Finish action")]
fn sketch_exit_temporary_finish(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "sketch_exit_temporary_finish");
}

#[when("the user selects Finish")]
fn sketch_exit_finish_from_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "sketch_exit_finish_from_ribbon");
}

#[then("sketch editing ends and the part model is displayed")]
fn sketch_exit_finished_model_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_display",
        "sketch_exit_finished_model_visible",
    );
}

#[given("the ribbon display control is configured to cycle through all modes")]
#[given("the ribbon display control is set to cycle through all modes")]
fn cycling(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "cycling");
}

#[then("the full View command groups remain visible")]
fn view_groups_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "view_groups_remain");
}

#[given("the View ribbon is expanded")]
fn view_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "view_expanded");
}

#[given("the View ribbon tab displays its full groups of commands")]
#[given("the full View ribbon is visible")]
fn view_expanded_with_panel_buttons_policy(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_display",
        "view_expanded_with_panel_buttons_policy",
    );
}

#[when("I activate the ribbon display control")]
#[when("the user activates the ribbon display control")]
#[when("I activate the ribbon display control once")]
#[when("the user activates the ribbon display control once")]
#[when("I activate the ribbon display control again")]
#[when("the user activates the ribbon display control again")]
fn activate(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "activate");
}

#[then("the View groups are shown as compact buttons")]
#[then("the View ribbon displays compact group buttons")]
#[then("the ribbon displays compact group buttons")]
#[then("the View ribbon shows compact buttons for Visibility, Appearance, Windows and Navigate")]
fn compact_buttons(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "compact_buttons");
}

#[then("the viewport has more vertical space")]
fn more_space(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "more_space");
}

#[when("I select the Windows group button")]
#[when("the user selects the Windows group button")]
#[when("I select the Windows group title")]
#[when("the user selects the Windows group title")]
fn open_windows_group(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "open_windows_group");
}

#[then("a temporary panel displays that group's commands")]
#[then("a temporary panel displays the Windows commands")]
fn windows_panel(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "windows_panel");
}

#[given("the View ribbon displays compact group buttons")]
fn compact_state(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "compact_state");
}

#[then("the View group titles appear in a narrow strip")]
#[then("the View ribbon displays group titles in a narrow strip")]
fn title_strip(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "title_strip");
}
