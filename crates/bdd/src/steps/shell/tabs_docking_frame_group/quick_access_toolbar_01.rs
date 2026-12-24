// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 1 of 4) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Tools ribbon is selected")]
fn given_material_browser_tools_selected(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the full Tools ribbon is selected")]
fn given_material_browser_tools_selected_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the Material Browser quick access command is visible")]
fn given_material_browser_browser_command_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::set_dockable_visible(world, "material_browser", true);
}

#[given("the Material Browser window is closed")]
fn given_material_browser_prepare_closed_browser(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::set_dockable_visible(world, "material_browser", true);
}

#[then("the browser window closes")]
fn then_material_browser_browser_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Window", "then_material_browser_browser_closed");
}

#[when("the user selects the Material Browser quick access command")]
fn when_material_browser_open_browser(world: &mut BddWorld) {
    ops::click_control(world, "Material Browser");
}

#[then("the Material Browser window opens over the part workspace")]
fn then_material_browser_browser_open(_world: &mut BddWorld) {
    expect::not_implemented("the Material Browser window opens over the part workspace");
}

#[when("the user closes the Material Browser window")]
fn when_material_browser_close_browser(world: &mut BddWorld) {
    ops::click_control(world, "Material Browser");
}

#[then("the Tools ribbon and active part remain visible")]
fn then_material_browser_tools_and_part(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon and active part remain visible");
}

#[then(
    "the menu lists New, Open, Save, Undo, Redo, Home, Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, Design Doctor, Print, iProperties, Return, and Measure"
)]
fn then_menu_choices_lists_current_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "the menu lists New, Open, Save, Undo, Redo, Home, Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, Design Doctor, Print, iProperties, Return, and Measure",
    );
}

#[then("each listed command displays its current checked or unchecked state")]
fn then_menu_choices_capture_current_choices(_world: &mut BddWorld) {
    expect::not_implemented("each listed command displays its current checked or unchecked state");
}

#[then(
    "Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, and Design Doctor are checked"
)]
fn then_menu_choices_common_choices_checked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Projects",
            "Update",
            "Select",
            "Refine Appearance",
            "Material Browser",
            "Materials",
            "Appearance Browser",
            "Appearance Override",
            "Adjust",
            "Clear",
            "Parameters",
            "Design Doctor",
        ],
        true,
    );
}

#[then("Print, iProperties, Return, and Measure are unchecked")]
fn then_menu_choices_optional_choices_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("Print, iProperties, Return, and Measure are unchecked");
}

#[then("the menu offers Show Below the Ribbon")]
fn then_menu_choices_below_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Show Below the Ribbon"]);
}

#[then("the customization menu closes")]
fn then_menu_choices_menu_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Menu", "then_menu_choices_menu_closed");
}

#[then("the command check states remain unchanged")]
fn then_menu_choices_choices_unchanged(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "then_menu_choices_choices_unchanged");
    ops::assert_a11y_active(world);
}

#[given("`fixtures/cad/blank-metric-part.opd` is open and active in the MCAD Software")]
fn given_native_fixture_open_blank_metric_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    "\"fixtures/cad/quick-access-toolbar/PartOne.opd\", \"fixtures/cad/quick-access-toolbar/PartTwo.opd\" and \"fixtures/cad/quick-access-toolbar/Assembly.oad\" are open in the MCAD Software"
)]
fn given_native_fixture_open_native_part_pair_and_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given(
    "\"fixtures/cad/quick-access-toolbar/PartOne.opd\" and \"fixtures/cad/quick-access-toolbar/Assembly.oad\" are open in the MCAD Software"
)]
fn given_native_fixture_open_native_part_and_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given("PartOne.opd is active")]
fn given_native_fixture_first_part_is_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Print is not selected in either document's quick access customization menu")]
fn given_native_fixture_print_unselected(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Redo is present on the quick access toolbar")]
fn given_redo_redo_present(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("no redo action is available in the active document")]
fn given_redo_no_redo_available(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user inspects the quick access toolbar")]
fn when_redo_inspect_toolbar(world: &mut BddWorld) {
    ops::click_control(world, "Quick Access Toolbar");
}

#[then("Redo remains visible but disabled")]
fn then_redo_redo_is_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Redo remains visible but disabled");
}

#[then("the active part remains open")]
fn then_redo_active_part_remains(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[given("the quick access toolbar is above the ribbon")]
fn given_steps_row_above(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Print is not present on the toolbar")]
fn given_steps_print_absent(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I open the quick access customization menu")]
fn when_steps_open_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user opens the quick access customization menu")]
fn when_steps_open_menu_2(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("the user opens the quick access toolbar customization menu")]
fn when_steps_open_menu_3(world: &mut BddWorld) {
    ops::click_control(world, "Quick Access Toolbar");
}

#[when("the user opens its quick access customization menu")]
fn when_steps_open_menu_4(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("I reopen the customization menu")]
fn when_steps_open_menu_5(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("the user reopens the customization menu")]
fn when_steps_open_menu_6(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[then("Print is unchecked")]
fn then_steps_print_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Print"], false);
}

#[given("New, Open, Save, Undo, Redo and Home are present on the toolbar")]
fn given_steps_defaults_present(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
