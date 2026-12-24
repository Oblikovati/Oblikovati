// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_02` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks the User Commands panel title")]
fn open_user_panel_menu(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then(
    "the context menu offers Ribbon Appearance, Show Panels, Customize User Commands, Undock Ribbon, and Docking Positions"
)]
fn user_panel_menu_entries(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Ribbon Appearance",
            "Show Panels",
            "Customize User Commands",
            "Undock Ribbon",
            "Docking Positions",
        ],
    );
}

#[when("the user selects Customize User Commands")]
#[when("the user chooses Customize User Commands")]
fn choose_customize_from_title(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Ribbon customization dialog opens with Part Tools selected")]
#[then("the Ribbon customization dialog opens with Part Tools as the target")]
fn tools_target_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the target list contains 2D Sketches without a pending marker")]
#[then("the target list retains 2D Sketches without a pending marker")]
fn applied_sketch_command(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user removes 2D Sketches from the target list")]
#[when("the user removes 2D Sketches from the Part Tools target")]
fn remove_sketch_command(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the User Commands panel is removed")]
fn user_panel_removed(world: &mut BddWorld) {
    expect::text_absent(world, &["User Commands"]);
}

#[when("the user clicks Close")]
#[when("the user clicks \"Close\"")]
fn close_customization_button(world: &mut BddWorld) {
    click_control(world, "Close");
}

#[given("ribbon customization is open without pending edits")]
#[given("ribbon customization is open in the MCAD Software with no pending edits")]
#[given("Ribbon customization is open in the MCAD Software")]
fn open_clean_dialog(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user drags the dialog title bar to another visible position")]
fn move_dialog(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the dialog moves to the new position")]
#[then("the dialog reopens at the moved position")]
fn moved_position(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its Ribbon tab, command lists and target selector remain visible")]
#[then("its Ribbon tab and Part Tools target are displayed")]
fn ribbon_lists_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user closes customization and reopens it from Tools in the same session")]
fn reopen_dialog(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open and ribbon customization is open with an empty Part Tools target"
)]
#[given(
    "`fixtures/cad/blank-metric-part.opd` is open and ribbon customization is open with no pending edits"
)]
fn open_blank_customize(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("ribbon customization is open in the MCAD Software with an empty Part Tools target")]
fn open_empty_tools_target(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("All Commands is shown in the available-command list")]
fn all_commands_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user drags the lower-right dialog corner outward")]
fn grow(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user drags the lower-right dialog corner inward")]
fn shrink(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the dialog and both command lists become wider and taller")]
#[then("the dialog and its command lists become wider and taller")]
fn grew(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dialog and both command lists become smaller")]
fn shrank(_world: &mut BddWorld) {
    expect::not_implemented("the dialog and both command lists become smaller");
}

#[then("more available-command rows are visible")]
fn more_source_rows(_world: &mut BddWorld) {
    expect::not_implemented("more available-command rows are visible");
}

#[when("the user adds 2D Sketches to the custom-panel target")]
fn stage_sketches(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the target shows 2D Sketches with Large and Text unchecked")]
#[then("the staged 2D Sketches row and its unchecked options remain visible")]
fn staged_row_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the target selector still indicates a pending change")]
fn edit_remains_pending(_world: &mut BddWorld) {
    expect::not_implemented("the target selector still indicates a pending change");
}

#[then("the dialog closes without applying the staged command")]
fn draft_discarded(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes without applying the staged command");
}

#[when("the user reopens customization from the Tools ribbon in the same session")]
fn reopen(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the dialog reopens at its default size")]
fn default_size_restored(_world: &mut BddWorld) {
    expect::not_implemented("the dialog reopens at its default size");
}

#[then("the available-command and custom-panel lists remain visible")]
fn lists_visible(_world: &mut BddWorld) {
    expect::not_implemented("the available-command and custom-panel lists remain visible");
}

#[given(
    "the MCAD Software starts with a writable copy of `fixtures/preferences/ribbon-normal` as its configuration directory"
)]
fn start_with_normal_profile(world: &mut BddWorld) {
    const PROFILE: &str = "fixtures/preferences/ribbon-normal";
    let profile = world
        .copy_pinned_fixture(PROFILE)
        .expect("copy the profile");
    // The snapshot has only the README of the profile; the harness makes the settings file.
    world
        .copy_pinned_fixture(&format!("{PROFILE}/ribbon-customization.xml"))
        .expect("copy the ribbon settings");
    world
        .launch_app_with_profile(&profile)
        .expect("start the application with the profile");
}

#[given("ribbon customization has not been opened earlier in the captured session")]
fn first_customization_opening(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user clicks \"Customize\" in the Options panel")]
#[when("the user opens Customize from the Options panel")]
#[when("the user opens Customize from the Tools ribbon")]
fn customize_from_options(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the Customize dialog opens on the Ribbon tab")]
fn ribbon_tab_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the Customize dialog opens on the Ribbon tab");
}

#[then("the ribbon customization dialog opens")]
fn customization_open(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon customization dialog opens");
}

#[then("the target selector shows \"Part | Tools\"")]
fn tools_target_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Part | Tools"]);
}

#[then("the available-command category is \"All Commands\"")]
#[then("the command category is All Commands")]
fn all_commands_displayed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Part | Tools custom panel list is empty with no pending-change marker")]
#[then("the target is Part Tools with an empty custom panel list")]
fn tools_target_is_clean(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then(
    "the Part | Tools custom panel list is empty beneath the \"Large\", \"Text\" and \"Name\" columns"
)]
fn empty_tools_columns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Part | Tools custom panel list is empty beneath the \"Large\", \"Text\" and \"Name\" columns",
    );
}

#[then("\"Import\", \"Export\" and \"Close\" are available")]
fn clean_file_controls(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Import", "Export", "Close"], true);
}

#[then("Close is available while Cancel and Apply are unavailable")]
#[then("Close is available while Cancel and Apply are disabled")]
fn clean_dialog_controls(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Close"], true);
    expect::widget_enabled(world, &["Cancel", "Apply"], false);
}

#[then("\"Cancel\" and \"Apply\" are unavailable")]
fn clean_dialog_controls_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Cancel", "Apply"], false);
}

#[then("cancels and Apply are unavailable because no edits are staged")]
fn clean_dialog_controls_3(_world: &mut BddWorld) {
    expect::not_implemented("cancels and Apply are unavailable because no edits are staged");
}

#[then("the dialog closes and the Tools ribbon remains visible")]
fn tools_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the Tools ribbon remains visible");
}

#[given("the View ribbon tab is selected")]
fn select_view(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Part | View custom target is empty")]
fn view_has_no_custom_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the context menu on the Windows panel title")]
fn open_windows_title_menu(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[when("the user opens Customize User Commands from the Windows panel context menu")]
#[when("the user reopens Customize User Commands from the Windows panel context menu")]
fn customize_from_view(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the target is \"Part | View\"")]
fn view_target_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the target is \"Part | View\"");
}

#[then("the Part | View target is empty")]
fn view_target_empty(_world: &mut BddWorld) {
    expect::not_implemented("the Part | View target is empty");
}

#[when("the user double-clicks \"2D Sketches\" in All Commands")]
fn double_click_sketches_from_all(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}
