// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I select Material Libraries and press the Right Arrow key")]
#[when("the user selects Material Libraries and presses the Right Arrow key")]
fn settings_tree_open_materials(world: &mut BddWorld) {
    step_op(world, "project_dialog", "settings_tree.open_materials.37");
}

#[then("the material library entries are visible beneath their group")]
fn settings_tree_material_entries(world: &mut BddWorld) {
    step_check(world, "project_dialog", "settings_tree.material_entries.38");
}

#[then("the material library entries are hidden")]
fn settings_tree_material_hidden(world: &mut BddWorld) {
    step_check(world, "project_dialog", "settings_tree.material_hidden.39");
}

#[given("a project is active")]
fn steps_project_active(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.project_active.40");
}

#[when("I choose Projects in the chooser")]
#[when("the user chooses Projects in the chooser")]
fn steps_choose_projects(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.choose_projects.41");
}

#[then("a Projects dialog opens above the chooser")]
fn steps_projects_above(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.projects_above.42");
}

#[then("it lists project names and locations")]
#[then("the dialog lists project names and locations")]
fn steps_project_rows_listed(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.project_rows_listed.43");
}

#[then("the active project is marked")]
fn steps_project_marked(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.project_marked.44");
}

#[then("the dialog displays a project settings tree")]
fn steps_project_tree(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.project_tree.45");
}

#[when("I choose Done without changing the project")]
#[when("the user chooses Done without changing the project")]
fn steps_choose_done(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.choose_done.46");
}

#[then("the Projects dialog closes")]
fn steps_projects_closed(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.projects_closed.47");
}

#[then("the template chooser is displayed again")]
fn steps_chooser_again(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.chooser_again.48");
}

#[then("New, Browse, Save, Apply and Done controls are displayed")]
fn steps_project_controls(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.project_controls.49");
}

#[given("the Projects dialog lists an active project and another project")]
fn steps_two_projects(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.two_projects.50");
}

#[given("the active project is marked in the list")]
fn steps_marked_in_list(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.marked_in_list.51");
}

#[when("I select the other project with a single click")]
#[when("the user selects the other project with a single click")]
fn steps_select_other(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.select_other.52");
}

#[then("the other project row is highlighted")]
fn steps_other_highlighted(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.other_highlighted.53");
}

#[then("the settings tree displays information for the selected project")]
fn steps_tree_shows_other(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.tree_shows_other.54");
}

#[then("the active-project mark remains beside the original project")]
#[then("the active project remains marked in the project list")]
#[then("the original project remains marked active")]
fn steps_mark_remains(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.mark_remains.55");
}

#[when("I choose Done")]
#[when("the user chooses Done")]
fn steps_choose_done_button(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.choose_done_button.56");
}

#[given("the Projects dialog is open in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.dialog_open.57");
}

#[given("an existing project is active")]
fn steps_existing_active(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.existing_active.58");
}

#[when("the user chooses New")]
fn steps_choose_new(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.choose_new.59");
}

#[then("the new-project wizard opens on a project-type page")]
#[then("the project-type page is displayed")]
fn steps_type_page(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.type_page.60");
}

#[then("New Single User Project is selected")]
#[then("New Single User Project remains selected")]
fn steps_single_user_selected(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.single_user_selected.61");
}

#[then("the Next and Cancel controls are available")]
#[then("the Next and cancels controls are available")]
fn steps_next_and_cancel(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.next_and_cancel.62");
}

#[when("I choose Next")]
#[when("the user chooses Next")]
fn steps_choose_next(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.choose_next.63");
}

#[then("the wizard displays a project name, workspace folder and project file to be created")]
#[then("the project-file page displays the project name and workspace folder")]
#[then("the project-file page is displayed")]
#[then("its project name and workspace folder remain displayed")]
fn steps_file_page(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.file_page.64");
}

#[then("it provides a folder browsing control")]
fn steps_browse_control(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.browse_control.65");
}

#[then("the wizard displays a Select Libraries page")]
#[then("the Select Libraries page is displayed")]
fn steps_libraries(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.libraries.66");
}

#[then("the page has All Projects and New Project lists with transfer controls")]
fn steps_library_lists(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.library_lists.67");
}

#[then("the wizard closes and the Projects dialog is displayed")]
fn steps_wizard_closes(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.wizard_closes.68");
}

#[then("the provisional project entry is no longer listed")]
fn steps_provisional_gone(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.provisional_gone.69");
}

#[given("the new single-user project wizard is on its project-type page in the MCAD Software")]
fn steps_wizard_on_type(world: &mut BddWorld) {
    step_op(world, "project_dialog", "steps.wizard_on_type.70");
}

#[then("Back and Finish are unavailable")]
fn steps_back_finish_off(world: &mut BddWorld) {
    step_check(world, "project_dialog", "steps.back_finish_off.71");
}

#[given("the new single-user project wizard is on its project-file page in the MCAD Software")]
fn workspace_folder_wizard_on_file(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "workspace_folder.wizard_on_file.72",
    );
}

#[given("a workspace folder and project file location are displayed")]
fn workspace_folder_locations_shown(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "workspace_folder.locations_shown.73",
    );
}

#[given("the project has a displayed name")]
fn workspace_folder_name_shown(world: &mut BddWorld) {
    step_op(world, "project_dialog", "workspace_folder.name_shown.74");
}

#[when("I choose the workspace folder browse control")]
#[when("the user chooses the workspace folder browse control")]
fn workspace_folder_browse_folder(world: &mut BddWorld) {
    step_op(world, "project_dialog", "workspace_folder.browse_folder.75");
}

#[then("a folder browser opens with a folder tree and a Folder field")]
fn workspace_folder_folder_browser_open(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.folder_browser_open.76",
    );
}
