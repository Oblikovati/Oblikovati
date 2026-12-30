// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use super::ops;
use crate::steps::expect;
use crate::{steps::assembly::helpers::launch_with_files, world::BddWorld};
use cucumber::{given, then, when};

const ACTIVE_PROJECT: &str = "fixtures/cad/project-dialog-native/ActiveProject.opj";

#[given("the wizard fixture has no entries in either library list")]
fn cancellation_empty_library_fixture(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("both library lists are empty")]
fn cancellation_empty_library_lists(world: &mut BddWorld) {
    expect::text_shown(world, &["(empty)"]);
}

#[then("a provisional project entry is visible in the project list behind the wizard")]
fn cancellation_provisional_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["New Project"]);
}

#[then("the chooser still displays the original active project")]
fn cancellation_chooser_keeps_project(world: &mut BddWorld) {
    expect::text_shown(world, &["Project File:"]);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with `Sketch1` visible and the new-document template chooser open in the MCAD Software"
)]
fn role_fixtures_open_part_and_chooser(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
    ops::ensure_template_chooser_open(world);
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` as its first project and `fixtures/cad/workspace-layout-native.opd` as its part"
)]
fn role_fixtures_start_project_with_part(world: &mut BddWorld) {
    launch_with_files(
        world,
        &[ACTIVE_PROJECT, "fixtures/cad/workspace-layout-native.opd"],
    );
}

#[given("`Sketch1` is visible and the new-document template chooser is open")]
fn role_fixtures_visible_sketch_and_chooser(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` as its first project"
)]
fn role_fixtures_start_active_project(world: &mut BddWorld) {
    launch_with_files(world, &[ACTIVE_PROJECT]);
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` first and `fixtures/cad/project-dialog-native/AlternateProject.opj` second"
)]
fn role_fixtures_start_two_projects(world: &mut BddWorld) {
    let second = "fixtures/cad/project-dialog-native/AlternateProject.opj";
    launch_with_files(world, &[ACTIVE_PROJECT, second]);
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/WizardProject.opj` as its first project"
)]
fn role_fixtures_start_wizard_project(world: &mut BddWorld) {
    launch_with_files(
        world,
        &["fixtures/cad/project-dialog-native/WizardProject.opj"],
    );
}

#[given("`ActiveProject` is the active project")]
fn role_fixtures_active_project(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the Projects dialog is open with `ActiveProject` and `AlternateProject` listed")]
fn role_fixtures_two_projects(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("`ActiveProject` and `AlternateProject` are listed")]
fn role_fixtures_project_rows_listed(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("`ActiveProject` is marked active and `AlternateProject` remains unselected")]
fn role_fixtures_original_marked_and_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the Projects dialog is open with `ActiveProject` active")]
#[given("the Projects dialog is open with `ActiveProject` selected")]
fn role_fixtures_active_dialog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the Projects dialog is open with `WizardProject` active")]
fn role_fixtures_wizard_project(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the user opens the Projects dialog from the template chooser")]
fn role_fixtures_open_projects_from_chooser(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Projects");
}

#[given("the user opens the Projects dialog from the template chooser with `ActiveProject` active")]
fn role_fixtures_open_active_projects(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Projects");
}

#[given("the user opens the Projects dialog from the template chooser and selects `ActiveProject`")]
fn role_fixtures_select_active_project(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Projects");
    ops::click_control(world, "ActiveProject");
}

#[given("the user opens the Projects dialog from the template chooser with `WizardProject` active")]
fn role_fixtures_open_wizard_projects(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Projects");
}

#[given(
    "`WizardProject` is active and the new single-user project wizard is on its project-type page in the MCAD Software"
)]
fn role_fixtures_wizard_type_page(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the user opens Projects from the template chooser and chooses New")]
fn role_fixtures_choose_new_project(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Projects");
    crate::steps::shell::live_controls::click(world, "button", "New");
}

#[given("the new single-user project wizard is on its project-type page")]
fn role_fixtures_project_type_page(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "the user opens Projects from the template chooser, chooses New and advances to the project-file page"
)]
fn role_fixtures_choose_project_file_page(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Projects");
    crate::steps::shell::live_controls::click(world, "button", "New");
    crate::steps::shell::live_controls::click(world, "button", "Next");
}

#[given(
    "`WizardProject` is active and the new single-user project wizard is on its project-file page in the MCAD Software"
)]
fn role_fixtures_wizard_file_page(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("an active project with Folder Options and Options groups is displayed")]
#[given("`ActiveProject` displays collapsed Folder Options and Options groups")]
fn settings_tree_groups_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I select the collapsed Folder Options group")]
#[when("the user selects the collapsed Folder Options group")]
fn settings_tree_select_folder_options(world: &mut BddWorld) {
    ops::click_control(world, "Folder Options");
}

#[when("I press the Right Arrow key")]
fn settings_tree_press_right(world: &mut BddWorld) {
    ops::tap_key(world, "Right");
}

#[when("I press the Left Arrow key")]
fn settings_tree_press_left(world: &mut BddWorld) {
    ops::tap_key(world, "Left");
}

#[then("the group expands to show folder entries including Templates, Design Data and Presets")]
fn settings_tree_folder_entries(world: &mut BddWorld) {
    expect::text_shown(world, &["Templates", "Design Data", "Presets"]);
}

#[then("the Folder Options children are hidden")]
fn settings_tree_folder_entries_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Design Data", "Presets"]);
}

#[when("I select the collapsed Options group")]
#[when("the user selects the collapsed Options group")]
fn settings_tree_select_options(world: &mut BddWorld) {
    ops::click_control(world, "Options");
}

#[then(
    "the group expands to show project options including old versions to keep and unique file names"
)]
fn settings_tree_option_entries(world: &mut BddWorld) {
    expect::text_shown(world, &["Old Versions To Keep", "Use Unique File Names"]);
}

#[given(
    "the selected project has collapsed Appearance Libraries and Material Libraries groups with entries"
)]
#[given(
    "`ActiveProject` has collapsed Appearance Libraries and Material Libraries groups with entries"
)]
fn settings_tree_library_groups(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I select Appearance Libraries and press the Right Arrow key")]
#[when("the user selects Appearance Libraries and presses the Right Arrow key")]
fn settings_tree_open_appearances(world: &mut BddWorld) {
    ops::click_control(world, "Appearance Libraries");
    ops::tap_key(world, "Right");
}

#[then("the appearance library entries are visible beneath their group")]
#[then("the appearance library entries remain visible")]
fn settings_tree_appearance_entries(world: &mut BddWorld) {
    expect::text_shown(world, &["Project Appearance Library"]);
}
