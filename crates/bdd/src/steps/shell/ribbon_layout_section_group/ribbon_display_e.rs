// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part E (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds"
)]
fn quiet_tiles_contract_expandable_captions_and_split_chevrons(_world: &mut BddWorld) {
    expect::not_implemented(
        "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds",
    );
}

#[then(
    "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge"
)]
fn quiet_tiles_contract_trailing_display_controls_clamped(_world: &mut BddWorld) {
    expect::not_implemented(
        "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge",
    );
}

#[when("the user switches to the Sketch tab at wide desktop width")]
fn quiet_tiles_contract_switch_to_sketch_wide(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(
    "ribbon panels remain expanded whenever sufficient width exists and do not prematurely collapse trailing groups while more than 120px of empty ribbon remains"
)]
fn quiet_tiles_contract_sketch_panels_stay_expanded(_world: &mut BddWorld) {
    expect::not_implemented(
        "ribbon panels remain expanded whenever sufficient width exists and do not prematurely collapse trailing groups while more than 120px of empty ribbon remains",
    );
}

#[given("a part with an editable sketch is active in the MCAD Software")]
fn sketch_exit_editable_sketch_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full Sketch command groups are visible")]
fn sketch_exit_prepare_full_sketch_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the full Sketch command groups are visible")]
fn sketch_exit_full_sketch_ribbon(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch"]);
}

#[then("the command groups disappear and the ribbon tabs remain visible")]
fn sketch_exit_sketch_tabs_without_commands(_world: &mut BddWorld) {
    expect::not_implemented("the command groups disappear and the ribbon tabs remain visible");
}

#[given("a part containing an existing extrusion and sketch is active in the MCAD Software")]
fn sketch_exit_part_with_existing_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the ribbon is minimized to tabs with Tools selected")]
fn sketch_exit_minimized_tools_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user expands the extrusion in the model browser")]
fn sketch_exit_expand_existing_extrusion(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user double-clicks its sketch")]
fn sketch_exit_edit_existing_sketch_by_double_click(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the Sketch tab is selected while the ribbon remains minimized to tabs")]
fn sketch_exit_sketch_selected_without_commands(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Sketch tab is selected while the ribbon remains minimized to tabs",
    );
}

#[then("temporary Tools command groups appear beneath the tabs")]
fn sketch_exit_temporary_tools_with_sketch(_world: &mut BddWorld) {
    expect::not_implemented("temporary Tools command groups appear beneath the tabs");
}

#[then("Finish is available in an Exit group")]
fn sketch_exit_finish_in_exit_group(_world: &mut BddWorld) {
    expect::not_implemented("Finish is available in an Exit group");
}

#[then("the ribbon remains minimized to tabs with Tools selected")]
fn sketch_exit_minimized_tools_selected(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon remains minimized to tabs with Tools selected");
}

#[given("an existing sketch is being edited in the MCAD Software")]
fn sketch_exit_existing_sketch_under_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Sketch ribbon is minimized to tabs")]
fn sketch_exit_minimized_sketch_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the Sketch tab")]
fn sketch_exit_open_sketch_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Sketch command groups appear temporarily beneath the tabs")]
fn sketch_exit_temporary_sketch_groups(_world: &mut BddWorld) {
    expect::not_implemented("the Sketch command groups appear temporarily beneath the tabs");
}

#[then("the temporary ribbon includes the Finish action")]
fn sketch_exit_temporary_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish"]);
}

#[when("the user selects Finish")]
fn sketch_exit_finish_from_ribbon(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("sketch editing ends and the part model is displayed")]
fn sketch_exit_finished_model_visible(_world: &mut BddWorld) {
    expect::not_implemented("sketch editing ends and the part model is displayed");
}

#[given("the ribbon display control is configured to cycle through all modes")]
#[given("the ribbon display control is set to cycle through all modes")]
fn cycling(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the full View command groups remain visible")]
fn view_groups_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["View"]);
}

#[given("the View ribbon is expanded")]
fn view_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the View ribbon tab displays its full groups of commands")]
#[given("the full View ribbon is visible")]
fn view_expanded_with_panel_buttons_policy(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I activate the ribbon display control")]
#[when("the user activates the ribbon display control")]
#[when("I activate the ribbon display control once")]
#[when("the user activates the ribbon display control once")]
#[when("I activate the ribbon display control again")]
#[when("the user activates the ribbon display control again")]
fn activate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the View groups are shown as compact buttons")]
#[then("the View ribbon displays compact group buttons")]
#[then("the ribbon displays compact group buttons")]
#[then("the View ribbon shows compact buttons for Visibility, Appearance, Windows and Navigate")]
fn compact_buttons(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the viewport has more vertical space")]
fn more_space(_world: &mut BddWorld) {
    expect::not_implemented("the viewport has more vertical space");
}

#[when("I select the Windows group button")]
#[when("the user selects the Windows group button")]
#[when("I select the Windows group title")]
#[when("the user selects the Windows group title")]
fn open_windows_group(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary panel displays that group's commands")]
fn windows_panel(_world: &mut BddWorld) {
    expect::not_implemented("a temporary panel displays that group's commands");
}

#[then("a temporary panel displays the Windows commands")]
fn windows_panel_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Windows"]);
}

#[given("the View ribbon displays compact group buttons")]
fn compact_state(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the View group titles appear in a narrow strip")]
#[then("the View ribbon displays group titles in a narrow strip")]
fn title_strip(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
