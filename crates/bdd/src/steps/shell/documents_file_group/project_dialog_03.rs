// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("it offers Make New Folder, OK and Cancel")]
fn workspace_folder_folder_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Make New Folder", "OK", "Cancel"]);
}

#[then("it offers Make New Folder, OK and cancels")]
fn workspace_folder_folder_controls_2(_world: &mut BddWorld) {
    expect::not_implemented("it offers Make New Folder, OK and cancels");
}

#[when("I select Documents in the folder tree")]
#[when("the user selects Documents in the folder tree")]
#[when("I select the Documents folder")]
#[when("the user selects the Documents folder")]
fn workspace_folder_select_documents(world: &mut BddWorld) {
    ops::click_control(world, "Documents");
}

#[then("Documents is selected and its child folders are displayed")]
fn workspace_folder_documents_open(_world: &mut BddWorld) {
    expect::not_implemented("Documents is selected and its child folders are displayed");
}

#[then("the Folder field displays Documents")]
fn workspace_folder_folder_field(world: &mut BddWorld) {
    expect::text_shown(world, &["Documents"]);
}

#[when("I choose Cancel in the folder browser")]
#[when("the user chooses Cancel in the folder browser")]
fn workspace_folder_cancel_browser(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the folder browser closes")]
fn workspace_folder_browser_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Folder", "workspace_folder_browser_closed");
}

#[then("the wizard still displays the previous workspace folder and project file location")]
fn workspace_folder_locations_kept(_world: &mut BddWorld) {
    expect::not_implemented(
        "the wizard still displays the previous workspace folder and project file location",
    );
}

#[when("I cancel the project wizard")]
#[when("the user cancels the project wizard")]
fn workspace_folder_cancel_wizard(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the Projects dialog is displayed")]
fn workspace_folder_projects_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Projects"]);
}

#[when("I choose OK in the folder browser")]
#[when("the user chooses OK in the folder browser")]
fn workspace_folder_accept_folder(world: &mut BddWorld) {
    ops::click_control(world, "OK");
}

#[then("the wizard displays Documents as the workspace folder")]
fn workspace_folder_workspace_is_documents(_world: &mut BddWorld) {
    expect::not_implemented("the wizard displays Documents as the workspace folder");
}

#[then(
    "the displayed project file location is inside Documents and uses the displayed project name"
)]
fn workspace_folder_file_in_documents(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed project file location is inside Documents and uses the displayed project name",
    );
}
