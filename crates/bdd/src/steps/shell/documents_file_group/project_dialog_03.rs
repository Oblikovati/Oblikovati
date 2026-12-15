// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("it offers Make New Folder, OK and Cancel")]
#[then("it offers Make New Folder, OK and cancels")]
fn workspace_folder_folder_controls(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.folder_controls.77",
    );
}

#[when("I select Documents in the folder tree")]
#[when("the user selects Documents in the folder tree")]
#[when("I select the Documents folder")]
#[when("the user selects the Documents folder")]
fn workspace_folder_select_documents(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "workspace_folder.select_documents.78",
    );
}

#[then("Documents is selected and its child folders are displayed")]
fn workspace_folder_documents_open(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.documents_open.79",
    );
}

#[then("the Folder field displays Documents")]
fn workspace_folder_folder_field(world: &mut BddWorld) {
    step_check(world, "project_dialog", "workspace_folder.folder_field.80");
}

#[when("I choose Cancel in the folder browser")]
#[when("the user chooses Cancel in the folder browser")]
fn workspace_folder_cancel_browser(world: &mut BddWorld) {
    step_op(
        world,
        "project_dialog",
        "workspace_folder.cancel_browser.81",
    );
}

#[then("the folder browser closes")]
fn workspace_folder_browser_closed(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.browser_closed.82",
    );
}

#[then("the wizard still displays the previous workspace folder and project file location")]
fn workspace_folder_locations_kept(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.locations_kept.83",
    );
}

#[when("I cancel the project wizard")]
#[when("the user cancels the project wizard")]
fn workspace_folder_cancel_wizard(world: &mut BddWorld) {
    step_op(world, "project_dialog", "workspace_folder.cancel_wizard.84");
}

#[then("the Projects dialog is displayed")]
fn workspace_folder_projects_shown(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.projects_shown.85",
    );
}

#[when("I choose OK in the folder browser")]
#[when("the user chooses OK in the folder browser")]
fn workspace_folder_accept_folder(world: &mut BddWorld) {
    step_op(world, "project_dialog", "workspace_folder.accept_folder.86");
}

#[then("the wizard displays Documents as the workspace folder")]
fn workspace_folder_workspace_is_documents(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.workspace_is_documents.87",
    );
}

#[then(
    "the displayed project file location is inside Documents and uses the displayed project name"
)]
fn workspace_folder_file_in_documents(world: &mut BddWorld) {
    step_check(
        world,
        "project_dialog",
        "workspace_folder.file_in_documents.88",
    );
}
