// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 1 of 4) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Tools ribbon is selected")]
fn given_material_browser_tools_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_material_browser_tools_selected",
        true,
    );
}

#[given("the full Tools ribbon is selected")]
fn given_material_browser_tools_selected_2(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_material_browser_tools_selected_2",
        true,
    );
}

#[given("the Material Browser quick access command is visible")]
fn given_material_browser_browser_command_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_material_browser_browser_command_visible",
        true,
    );
}

#[given("the Material Browser window is closed")]
fn given_material_browser_prepare_closed_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_material_browser_prepare_closed_browser",
        true,
    );
}

#[then("the browser window closes")]
fn then_material_browser_browser_closed(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_material_browser_browser_closed",
    );
}

#[when("the user selects the Material Browser quick access command")]
fn when_material_browser_open_browser(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_material_browser_open_browser",
    );
}

#[then("the Material Browser window opens over the part workspace")]
fn then_material_browser_browser_open(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_material_browser_browser_open",
    );
}

#[when("the user closes the Material Browser window")]
fn when_material_browser_close_browser(world: &mut BddWorld) {
    step_op(
        world,
        "quick_access_toolbar",
        "when_material_browser_close_browser",
    );
}

#[then("the Tools ribbon and active part remain visible")]
fn then_material_browser_tools_and_part(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_material_browser_tools_and_part",
    );
}

#[then(
    "the menu lists New, Open, Save, Undo, Redo, Home, Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, Design Doctor, Print, iProperties, Return, and Measure"
)]
fn then_menu_choices_lists_current_choices(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_lists_current_choices",
    );
}

#[then("each listed command displays its current checked or unchecked state")]
fn then_menu_choices_capture_current_choices(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_capture_current_choices",
    );
}

#[then(
    "Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, and Design Doctor are checked"
)]
fn then_menu_choices_common_choices_checked(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_common_choices_checked",
    );
}

#[then("Print, iProperties, Return, and Measure are unchecked")]
fn then_menu_choices_optional_choices_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_optional_choices_unchecked",
    );
}

#[then("the menu offers Show Below the Ribbon")]
fn then_menu_choices_below_offered(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_below_offered",
    );
}

#[then("the customization menu closes")]
fn then_menu_choices_menu_closed(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_menu_closed",
    );
}

#[then("the command check states remain unchanged")]
fn then_menu_choices_choices_unchanged(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_menu_choices_choices_unchanged",
    );
}

#[given("`fixtures/cad/blank-metric-part.opd` is open and active in the MCAD Software")]
fn given_native_fixture_open_blank_metric_part(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_native_fixture_open_blank_metric_part",
        true,
    );
}

#[given(
    "\"fixtures/cad/quick-access-toolbar/PartOne.opd\", \"fixtures/cad/quick-access-toolbar/PartTwo.opd\" and \"fixtures/cad/quick-access-toolbar/Assembly.oad\" are open in the MCAD Software"
)]
fn given_native_fixture_open_native_part_pair_and_assembly(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_native_fixture_open_native_part_pair_and_assembly",
        true,
    );
}

#[given(
    "\"fixtures/cad/quick-access-toolbar/PartOne.opd\" and \"fixtures/cad/quick-access-toolbar/Assembly.oad\" are open in the MCAD Software"
)]
fn given_native_fixture_open_native_part_and_assembly(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_native_fixture_open_native_part_and_assembly",
        true,
    );
}

#[given("PartOne.opd is active")]
fn given_native_fixture_first_part_is_active(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_native_fixture_first_part_is_active",
        true,
    );
}

#[given("Print is not selected in either document's quick access customization menu")]
fn given_native_fixture_print_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_native_fixture_print_unselected",
        true,
    );
}

#[given("Redo is present on the quick access toolbar")]
fn given_redo_redo_present(world: &mut BddWorld) {
    set_flag(world, "quick_access_toolbar.given_redo_redo_present", true);
}

#[given("no redo action is available in the active document")]
fn given_redo_no_redo_available(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_redo_no_redo_available",
        true,
    );
}

#[when("the user inspects the quick access toolbar")]
fn when_redo_inspect_toolbar(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_redo_inspect_toolbar");
}

#[then("Redo remains visible but disabled")]
fn then_redo_redo_is_disabled(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_redo_redo_is_disabled");
}

#[then("the active part remains open")]
fn then_redo_active_part_remains(world: &mut BddWorld) {
    step_check(
        world,
        "quick_access_toolbar",
        "then_redo_active_part_remains",
    );
}

#[given("the quick access toolbar is above the ribbon")]
fn given_steps_row_above(world: &mut BddWorld) {
    set_flag(world, "quick_access_toolbar.given_steps_row_above", true);
}

#[given("Print is not present on the toolbar")]
fn given_steps_print_absent(world: &mut BddWorld) {
    set_flag(world, "quick_access_toolbar.given_steps_print_absent", true);
}

#[when("I open the quick access customization menu")]
fn when_steps_open_menu(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_open_menu");
}

#[when("the user opens the quick access customization menu")]
fn when_steps_open_menu_2(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_open_menu_2");
}

#[when("the user opens the quick access toolbar customization menu")]
fn when_steps_open_menu_3(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_open_menu_3");
}

#[when("the user opens its quick access customization menu")]
fn when_steps_open_menu_4(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_open_menu_4");
}

#[when("I reopen the customization menu")]
fn when_steps_open_menu_5(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_open_menu_5");
}

#[when("the user reopens the customization menu")]
fn when_steps_open_menu_6(world: &mut BddWorld) {
    step_op(world, "quick_access_toolbar", "when_steps_open_menu_6");
}

#[then("Print is unchecked")]
fn then_steps_print_unchecked(world: &mut BddWorld) {
    step_check(world, "quick_access_toolbar", "then_steps_print_unchecked");
}

#[given("New, Open, Save, Undo, Redo and Home are present on the toolbar")]
fn given_steps_defaults_present(world: &mut BddWorld) {
    set_flag(
        world,
        "quick_access_toolbar.given_steps_defaults_present",
        true,
    );
}
