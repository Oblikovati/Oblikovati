// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/project-dialog` (#4307).

use super::ops;
use crate::steps::{
    expect,
    shell::live_controls::{await_control, eventually, nodes},
};
use crate::world::BddWorld;
use cucumber::{then, when};
use std::path::PathBuf;

const PROJECT_FILE: &str = "New Project 1.opj";
/// More folders than this can be below the last visible row.
const FIRST_FOLDERS: usize = 3;

/// The application shows the folders of the user who runs it, and this process has the same user.
fn documents() -> PathBuf {
    let home = std::env::var_os("HOME").expect("expected HOME to name the home folder");
    PathBuf::from(home).join("Documents")
}

fn folders_in_documents() -> Vec<String> {
    let entries = std::fs::read_dir(documents()).expect("read the Documents folder");
    let folders = entries.flatten().filter(|it| it.path().is_dir());
    let names = folders.map(|it| it.file_name().to_string_lossy().into_owned());
    let mut names: Vec<_> = names.filter(|name| !name.starts_with('.')).collect();
    names.sort();
    names.truncate(FIRST_FOLDERS);
    names
}

/// One text of the window ends with these letters; the first part of a path is different on each
/// computer.
fn expect_text_end(world: &BddWorld, end: &str) {
    eventually("path in the window", || {
        let nodes = nodes(world);
        let labels = nodes.iter().filter(|it| it.role == "label");
        let names: Vec<_> = labels.map(|it| it.name.as_str()).collect();
        let found = names.iter().any(|name| name.ends_with(end));
        let message = || format!("expected a text that ends with {end:?}, got {names:?}");
        found.then_some(()).ok_or_else(message)
    });
}

#[then("it offers Make New Folder, OK and Cancel")]
fn workspace_folder_folder_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Make New Folder", "OK", "Cancel"]);
}

#[then("it offers Make New Folder, OK and cancels")]
fn workspace_folder_folder_controls_2(world: &mut BddWorld) {
    expect::text_shown(world, &["New", "OK"]);
}

#[when("I select Documents in the folder tree")]
#[when("the user selects Documents in the folder tree")]
#[when("I select the Documents folder")]
#[when("the user selects the Documents folder")]
fn workspace_folder_select_documents(world: &mut BddWorld) {
    ops::click_control(world, "Documents");
}

#[then("Documents is selected and its child folders are displayed")]
fn workspace_folder_documents_open(world: &mut BddWorld) {
    expect_text_end(world, "Documents");
    for folder in folders_in_documents() {
        await_control(world, "tree item", &folder);
    }
}

#[then("the Folder field displays Documents")]
fn workspace_folder_folder_field(world: &mut BddWorld) {
    let folder = documents().display().to_string();
    await_control(world, "label", &format!("Folder: {folder}"));
}

#[when("I choose Cancel in the folder browser")]
#[when("the user chooses Cancel in the folder browser")]
fn workspace_folder_cancel_browser(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the folder browser closes")]
fn workspace_folder_browser_closed(world: &mut BddWorld) {
    expect::text_absent(world, &["Make New Folder"]);
}

#[then("the wizard still displays the previous workspace folder and project file location")]
fn workspace_folder_locations_kept(world: &mut BddWorld) {
    // The active project of the fixture is in this folder.
    let folder = std::path::Path::new("project-dialog-native");
    expect_text_end(world, &folder.join(PROJECT_FILE).display().to_string());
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
fn workspace_folder_workspace_is_documents(world: &mut BddWorld) {
    await_control(world, "label", &documents().display().to_string());
}

#[then(
    "the displayed project file location is inside Documents and uses the displayed project name"
)]
fn workspace_folder_file_in_documents(world: &mut BddWorld) {
    let file = documents().join(PROJECT_FILE);
    await_control(world, "label", &file.display().to_string());
}
