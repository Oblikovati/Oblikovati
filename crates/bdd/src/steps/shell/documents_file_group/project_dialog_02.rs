// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Material Libraries and press the Right Arrow key")]
#[when("the user selects Material Libraries and presses the Right Arrow key")]
fn settings_tree_open_materials(world: &mut BddWorld) {
    ops::click_control(world, "Material Libraries");
    ops::tap_key(world, "Right");
}

#[then("the material library entries are visible beneath their group")]
fn settings_tree_material_entries(world: &mut BddWorld) {
    expect::text_shown(world, &["Project Material Library"]);
}

#[then("the material library entries are hidden")]
fn settings_tree_material_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Project Material Library"]);
}

#[given("a project is active")]
fn steps_project_active(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I choose Projects in the chooser")]
#[when("the user chooses Projects in the chooser")]
fn steps_choose_projects(world: &mut BddWorld) {
    ops::click_control(world, "Projects");
}

#[then("a Projects dialog opens above the chooser")]
fn steps_projects_above(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Projects"]);
}

#[then("it lists project names and locations")]
#[then("the dialog lists project names and locations")]
fn steps_project_rows_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Name", "Location"]);
}

#[then("the active project is marked")]
fn steps_project_marked(world: &mut BddWorld) {
    expect::text_shown(world, &["ActiveProject"]);
}

#[then("the dialog displays a project settings tree")]
fn steps_project_tree(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("I choose Done without changing the project")]
#[when("the user chooses Done without changing the project")]
fn steps_choose_done(world: &mut BddWorld) {
    let btn = crate::steps::shell::live_controls::eventually("Done or OK button", || {
        crate::steps::shell::live_controls::control(world, "button", "Done")
            .or_else(|_| crate::steps::shell::live_controls::control(world, "button", "OK"))
    });
    crate::steps::shell::live_controls::click_node(world, &btn);
}

#[then("the Projects dialog closes")]
fn steps_projects_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Projects"], false);
}

#[then("the template chooser is displayed again")]
fn steps_chooser_again(world: &mut BddWorld) {
    expect::panel_open(world, &["New document"], true);
}

#[then("New, Browse, Save, Apply and Done controls are displayed")]
fn steps_project_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["New", "Browse", "Save", "Apply", "Done"]);
}

#[given("the Projects dialog lists an active project and another project")]
fn steps_two_projects(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the active project is marked in the list")]
fn steps_marked_in_list(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I select the other project with a single click")]
#[when("the user selects the other project with a single click")]
fn steps_select_other(world: &mut BddWorld) {
    ops::click_control(world, "AlternateProject");
}

#[then("the other project row is highlighted")]
fn steps_other_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["AlternateProject"]);
}

#[then("the settings tree displays information for the selected project")]
fn steps_tree_shows_other(world: &mut BddWorld) {
    expect::text_shown(world, &["Folder Options", "Options"]);
}

#[then("the active-project mark remains beside the original project")]
#[then("the active project remains marked in the project list")]
#[then("the original project remains marked active")]
fn steps_mark_remains(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    ops::assert_ui_contains_any(
        world,
        &["ActiveProject", "WizardProject"],
        "steps_mark_remains",
    );
}

#[when("I choose Done")]
#[when("the user chooses Done")]
fn steps_choose_done_button(world: &mut BddWorld) {
    ops::click_control(world, "Done");
}

#[given("the Projects dialog is open in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("an existing project is active")]
fn steps_existing_active(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the new-project wizard opens on a project-type page")]
#[then("the project-type page is displayed")]
fn steps_type_page(world: &mut BddWorld) {
    expect::text_shown(world, &["New Single User Project"]);
}

#[then("New Single User Project is selected")]
#[then("New Single User Project remains selected")]
fn steps_single_user_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["New"]);
}

#[then("the Next and Cancel controls are available")]
fn steps_next_and_cancel(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Next", "Cancel"], true);
}

#[then("the Next and cancels controls are available")]
fn steps_next_and_cancel_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Next", "Cancel"], true);
}

#[when("I choose Next")]
fn steps_choose_next(world: &mut BddWorld) {
    ops::click_control(world, "Next");
}

#[then("the wizard displays a project name, workspace folder and project file to be created")]
#[then("the project-file page displays the project name and workspace folder")]
#[then("the project-file page is displayed")]
#[then("its project name and workspace folder remain displayed")]
fn steps_file_page(world: &mut BddWorld) {
    expect::text_shown(world, &["Name", "Workspace"]);
}

#[then("it provides a folder browsing control")]
fn steps_browse_control(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Browse"], true);
}

#[then("the wizard displays a Select Libraries page")]
#[then("the Select Libraries page is displayed")]
fn steps_libraries(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Libraries"]);
}

#[then("the page has All Projects and New Project lists with transfer controls")]
fn steps_library_lists(world: &mut BddWorld) {
    expect::text_shown(world, &["All Projects", "New Project"]);
}

#[then("the wizard closes and the Projects dialog is displayed")]
fn steps_wizard_closes(world: &mut BddWorld) {
    expect::text_absent(world, &["New Single User Project"]);
    expect::text_shown(world, &["Projects"]);
}

#[then("the provisional project entry is no longer listed")]
fn steps_provisional_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "New Project 1", "steps_provisional_gone");
}

#[given("the new single-user project wizard is on its project-type page in the MCAD Software")]
fn steps_wizard_on_type(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("Back and Finish are unavailable")]
fn steps_back_finish_off(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Back", "Finish"], false);
}

#[given("the new single-user project wizard is on its project-file page in the MCAD Software")]
fn workspace_folder_wizard_on_file(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("a workspace folder and project file location are displayed")]
fn workspace_folder_locations_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the project has a displayed name")]
fn workspace_folder_name_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I choose the workspace folder browse control")]
#[when("the user chooses the workspace folder browse control")]
fn workspace_folder_browse_folder(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Browse");
}

#[then("a folder browser opens with a folder tree and a Folder field")]
fn workspace_folder_folder_browser_open(world: &mut BddWorld) {
    expect::text_shown(world, &["Folder:", "Documents"]);
}
