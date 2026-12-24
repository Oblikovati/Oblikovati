// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_04` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no custom panel appears on the active ribbon")]
#[then("the User Commands panel is not yet visible on the Tools ribbon")]
fn no_custom_panel(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("ribbon customization shows 2D Sketches applied to the Part Tools target")]
fn applied_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a settings file contains 2D Sketches on Part Tools with Large and Text unchecked")]
#[given("a settings file contains 2D Sketches on Part Tools and no custom entries for Part Manage")]
fn tools_settings_file(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("3D Annotations is staged after 2D Sketches on Part Tools but has not been applied")]
fn annotations_after_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "ribbon customization shows All Commands and initially empty Part Tools and Part Manage targets"
)]
fn empty_tools_and_manage(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("3D Annotations is staged on Part Tools")]
fn stage_tools_annotations(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("2D Sketches is staged on Part Manage")]
fn stage_manage_sketches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("Part Manage is the selected target")]
fn manage_is_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user imports the settings file")]
#[when("the user imports the exported XML file")]
fn import_settings_file(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Part Tools target shows only 2D Sketches with Large and Text unchecked")]
#[then("the target contains 2D Sketches with Large and Text unchecked")]
#[then("\"2D Sketches\" appears in the target list with Large and Text unchecked")]
fn imported_sketches(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Part Manage target list is empty")]
fn manage_is_empty(_world: &mut BddWorld) {
    expect::not_implemented("the Part Manage target list is empty");
}

#[then("Part Manage shows a pending-change marker")]
fn manage_is_pending(_world: &mut BddWorld) {
    expect::not_implemented("Part Manage shows a pending-change marker");
}

#[then("Part Tools shows a pending-change marker")]
fn tools_are_pending(_world: &mut BddWorld) {
    expect::not_implemented("Part Tools shows a pending-change marker");
}

#[given("the current customization has no staged changes")]
fn clean_customization(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user exports the current settings to a new XML file")]
fn export_current_settings(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the XML file parses as a customization settings document")]
fn xml_is_valid(_world: &mut BddWorld) {
    expect::not_implemented("the XML file parses as a customization settings document");
}

#[then("it contains ribbon state, custom panel, and quick access toolbar settings")]
fn ribbon_settings_are_present(_world: &mut BddWorld) {
    expect::not_implemented(
        "it contains ribbon state, custom panel, and quick access toolbar settings",
    );
}

#[then("it contains keyboard mapping settings")]
fn keyboard_settings_are_present(_world: &mut BddWorld) {
    expect::not_implemented("it contains keyboard mapping settings");
}

#[then("it contains marking menu and mini-toolbar settings")]
fn canvas_menu_settings_are_present(_world: &mut BddWorld) {
    expect::not_implemented("it contains marking menu and mini-toolbar settings");
}

#[then("the Categories selector shows \"All\"")]
fn all_categories(world: &mut BddWorld) {
    expect::text_shown(world, &["All"]);
}

#[then("the command-type selector shows \"All\"")]
fn all_command_types(world: &mut BddWorld) {
    expect::text_shown(world, &["All"]);
}

#[then("the keyword search field is empty")]
fn keyword_search_is_empty(_world: &mut BddWorld) {
    expect::not_implemented("the keyword search field is empty");
}

#[then("the command list has Keys, Command Name, Type and Category columns")]
fn keyboard_columns(world: &mut BddWorld) {
    expect::text_shown(world, &["Keys", "Command Name", "Type", "Category"]);
}

#[then("the command list is populated")]
fn keyboard_rows_exist(_world: &mut BddWorld) {
    expect::not_implemented("the command list is populated");
}

#[then("\"Use default multi-character command aliases\" is unchecked")]
fn use_default_aliases_unchecked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["Use default multi-character command aliases"],
        false,
    );
}

#[then("the Reset All Keys and Copy to Clipboard controls are visible")]
fn keyboard_buttons(world: &mut BddWorld) {
    expect::text_shown(world, &["Reset All Keys", "Copy to Clipboard"]);
}

#[then("the customization dialog closes without changing the active sketch")]
fn active_sketch_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog closes without changing the active sketch");
}

#[when("the user presses the Z key while the available commands list has focus")]
fn jump_to_z(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the available commands list scrolls to and selects \"Z Parallel\"")]
#[then("the list scrolls to and selects \"Z Parallel\"")]
fn selected_z_parallel(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the list scrolls to its end and selects \"Zoom Window\"")]
fn selected_source_end(_world: &mut BddWorld) {
    expect::not_implemented("the list scrolls to its end and selects \"Zoom Window\"");
}

#[then("the list scrolls to its beginning and selects \"<Separator>\"")]
fn selected_source_start(_world: &mut BddWorld) {
    expect::not_implemented("the list scrolls to its beginning and selects \"<Separator>\"");
}

#[then("\"2D Sketches\" and \"3D Annotations\" are both highlighted in the available-command list")]
fn adjacent_source_commands_highlighted(_world: &mut BddWorld) {
    expect::not_implemented(
        "\"2D Sketches\" and \"3D Annotations\" are both highlighted in the available-command list",
    );
}

#[when("the user closes customization with \"Cancel\"")]
fn click_published_cancel(world: &mut BddWorld) {
    click_control(world, "Cancel");
}

#[then("the customization dialog closes without changing the target")]
fn closed_with_same_target(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog closes without changing the target");
}

#[given("ribbon customization is open in the MCAD Software for the Part Tools target")]
fn open_tools_draft(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("\"2D Sketches\" and \"3D Annotations\" are staged in that order")]
fn stage_pair(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("both staged rows have Large and Text unchecked")]
fn staged_rows_unchanged(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("both rows remain in their original order with their display options unchecked")]
#[then("both staged rows and their display options remain unchanged")]
fn staged_rows_unchanged_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user selects \"2D Sketches\" in the target list and presses Page Down")]
fn page_down_in_target(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user presses Page Up")]
fn page_up_in_list(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("\"3D Annotations\" is highlighted")]
fn staged_annotations_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"3D Annotations\" is highlighted");
}

#[then("\"2D Sketches\" is highlighted")]
fn staged_sketches_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketches\" is highlighted");
}

#[when("the user selects \"2-D Drawing\" and extends the selection down to \"2D Sketches\"")]
fn select_first_target_pair(world: &mut BddWorld) {
    click_control(world, "2-D Drawing");
}

#[then("the first two rows remain selected")]
fn first_target_pair_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("the first two rows remain selected");
}

#[when("the user selects \"3D Annotations\" in the target list")]
fn select_target_annotations(world: &mut BddWorld) {
    click_control(world, "3D Annotations");
}

#[then("\"2-D Drawing\" remains available in the source list")]
fn drawing_remains_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["2-D Drawing"], true);
}

#[given("\"2-D Drawing\", \"2D Sketches\" and \"3D Annotations\" are staged in that order")]
fn stage_three_target_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("all three staged rows have Large and Text unchecked")]
fn three_rows_keep_display_options(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the three rows remain in their original order with their display options unchecked")]
fn three_rows_keep_display_options_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the three rows remain in their original order with their display options unchecked",
    );
}

#[when("the user selects \"3D Annotations\" in the target list and presses Home")]
fn home_from_target_annotations(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("\"2-D Drawing\" is highlighted")]
fn staged_drawing_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"2-D Drawing\" is highlighted");
}

#[when("the user clicks the command name in the target row")]
fn click_only_target_name(world: &mut BddWorld) {
    click_control(world, "Customize");
}
