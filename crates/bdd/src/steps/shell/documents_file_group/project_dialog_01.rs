// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the wizard fixture has no entries in either library list")]
fn cancellation_empty_library_fixture(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "cancellation.empty_library_fixture.1",
    );
}

#[then("both library lists are empty")]
fn cancellation_empty_library_lists(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "cancellation.empty_library_lists.2",
    );
}

#[then("a provisional project entry is visible in the project list behind the wizard")]
fn cancellation_provisional_visible(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "cancellation.provisional_visible.3",
    );
}

#[then("the chooser still displays the original active project")]
fn cancellation_chooser_keeps_project(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "cancellation.chooser_keeps_project.4",
    );
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with `Sketch1` visible and the new-document template chooser open in the MCAD Software"
)]
fn role_fixtures_open_part_and_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.open_part_and_chooser.5",
    );
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` as its first project and `fixtures/cad/workspace-layout-native.opd` as its part"
)]
fn role_fixtures_start_project_with_part(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.start_project_with_part.6",
    );
}

#[given("`Sketch1` is visible and the new-document template chooser is open")]
fn role_fixtures_visible_sketch_and_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.visible_sketch_and_chooser.7",
    );
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` as its first project"
)]
fn role_fixtures_start_active_project(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.start_active_project.8",
    );
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` first and `fixtures/cad/project-dialog-native/AlternateProject.opj` second"
)]
fn role_fixtures_start_two_projects(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.start_two_projects.9",
    );
}

#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/WizardProject.opj` as its first project"
)]
fn role_fixtures_start_wizard_project(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.start_wizard_project.10",
    );
}

#[given("`ActiveProject` is the active project")]
fn role_fixtures_active_project(world: &mut BddWorld) {
    step_op(world, "project_dialog", "role_fixtures.active_project.11");
}

#[given("the Projects dialog is open with `ActiveProject` and `AlternateProject` listed")]
fn role_fixtures_two_projects(world: &mut BddWorld) {
    step_op(world, "project_dialog", "role_fixtures.two_projects.12");
}

#[given("`ActiveProject` and `AlternateProject` are listed")]
fn role_fixtures_project_rows_listed(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.project_rows_listed.13",
    );
}

#[given("`ActiveProject` is marked active and `AlternateProject` remains unselected")]
fn role_fixtures_original_marked_and_selected(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.original_marked_and_selected.14",
    );
}

#[given("the Projects dialog is open with `ActiveProject` active")]
#[given("the Projects dialog is open with `ActiveProject` selected")]
fn role_fixtures_active_dialog(world: &mut BddWorld) {
    step_op(world, "project_dialog", "role_fixtures.active_dialog.15");
}

#[given("the Projects dialog is open with `WizardProject` active")]
fn role_fixtures_wizard_project(world: &mut BddWorld) {
    step_op(world, "project_dialog", "role_fixtures.wizard_project.16");
}

#[given("the user opens the Projects dialog from the template chooser")]
fn role_fixtures_open_projects_from_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.open_projects_from_chooser.17",
    );
}

#[given("the user opens the Projects dialog from the template chooser with `ActiveProject` active")]
fn role_fixtures_open_active_projects(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.open_active_projects.18",
    );
}

#[given("the user opens the Projects dialog from the template chooser and selects `ActiveProject`")]
fn role_fixtures_select_active_project(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.select_active_project.19",
    );
}

#[given("the user opens the Projects dialog from the template chooser with `WizardProject` active")]
fn role_fixtures_open_wizard_projects(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.open_wizard_projects.20",
    );
}

#[given(
    "`WizardProject` is active and the new single-user project wizard is on its project-type page in the MCAD Software"
)]
fn role_fixtures_wizard_type_page(world: &mut BddWorld) {
    step_op(world, "project_dialog", "role_fixtures.wizard_type_page.21");
}

#[given("the user opens Projects from the template chooser and chooses New")]
fn role_fixtures_choose_new_project(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.choose_new_project.22",
    );
}

#[given("the new single-user project wizard is on its project-type page")]
fn role_fixtures_project_type_page(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.project_type_page.23",
    );
}

#[given(
    "the user opens Projects from the template chooser, chooses New and advances to the project-file page"
)]
fn role_fixtures_choose_project_file_page(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "role_fixtures.choose_project_file_page.24",
    );
}

#[given(
    "`WizardProject` is active and the new single-user project wizard is on its project-file page in the MCAD Software"
)]
fn role_fixtures_wizard_file_page(world: &mut BddWorld) {
    step_op(world, "project_dialog", "role_fixtures.wizard_file_page.25");
}

#[given("an active project with Folder Options and Options groups is displayed")]
#[given("`ActiveProject` displays collapsed Folder Options and Options groups")]
fn settings_tree_groups_shown(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.groups_shown.26");
}

#[when("I select the collapsed Folder Options group")]
#[when("the user selects the collapsed Folder Options group")]
fn settings_tree_select_folder_options(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "settings_tree.select_folder_options.27",
    );
}

#[when("I press the Right Arrow key")]
fn settings_tree_press_right(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.press_right.28");
}

#[when("I press the Left Arrow key")]
fn settings_tree_press_left(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.press_left.29");
}

#[then("the group expands to show folder entries including Templates, Design Data and Presets")]
fn settings_tree_folder_entries(world: &mut BddWorld) {
    step_check(world, "project_dialog", "settings_tree.folder_entries.30");
}

#[then("the Folder Options children are hidden")]
fn settings_tree_folder_entries_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "settings_tree.folder_entries_hidden.31",
    );
}

#[when("I select the collapsed Options group")]
#[when("the user selects the collapsed Options group")]
fn settings_tree_select_options(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.select_options.32");
}

#[then(
    "the group expands to show project options including old versions to keep and unique file names"
)]
fn settings_tree_option_entries(world: &mut BddWorld) {
    step_check(world, "project_dialog", "settings_tree.option_entries.33");
}

#[given(
    "the selected project has collapsed Appearance Libraries and Material Libraries groups with entries"
)]
#[given(
    "`ActiveProject` has collapsed Appearance Libraries and Material Libraries groups with entries"
)]
fn settings_tree_library_groups(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.library_groups.34");
}

#[when("I select Appearance Libraries and press the Right Arrow key")]
#[when("the user selects Appearance Libraries and presses the Right Arrow key")]
fn settings_tree_open_appearances(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.open_appearances.35");
}

#[then("the appearance library entries are visible beneath their group")]
#[then("the appearance library entries remain visible")]
fn settings_tree_appearance_entries(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "settings_tree.appearance_entries.36",
    );
}
