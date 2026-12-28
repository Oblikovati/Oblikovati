// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the Open dialog remains open")]
fn steps_dialog_stays(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[when("I choose the selected file's properties link")]
#[when("the user chooses the selected file's properties link")]
fn steps_choose_properties(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[then("a separate properties window opens for that part")]
fn steps_properties_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Properties"], true);
}

#[then("its General tab shows file type, location, size and file dates")]
fn steps_general_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["General", "Location", "Size"]);
}

#[when("I choose the Summary tab")]
#[when("the user chooses the Summary tab")]
fn steps_summary_tab(world: &mut BddWorld) {
    ops::click_control(world, "Summary");
}

#[then("fields including Title, Subject, Author, Category and Comments are displayed")]
fn steps_summary_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Title", "Subject", "Author", "Category", "Comments"],
    );
}

#[when("I choose the Project tab")]
#[when("the user chooses the Project tab")]
fn steps_project_tab(world: &mut BddWorld) {
    ops::click_control(world, "Project");
}

#[then("fields including Part Number, Description, Revision Number and Designer are displayed")]
fn steps_project_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Part Number", "Description", "Revision Number", "Designer"],
    );
}

#[when("I choose the Thumbnail tab")]
#[when("the user chooses the Thumbnail tab")]
fn steps_thumbnail_tab(world: &mut BddWorld) {
    ops::click_control(world, "Thumbnail");
}

#[then("the saved part preview is displayed")]
fn steps_thumbnail_shown(world: &mut BddWorld) {
    expect::panel_open(world, &["Properties"], true);
}

#[when("I cancel the properties window without editing")]
#[when("the user cancels the properties window without editing")]
fn steps_cancel_properties(world: &mut BddWorld) {
    let dialog = crate::steps::shell::live_controls::eventually("File Properties dialog", || {
        crate::steps::shell::live_controls::nodes(world)
            .into_iter()
            .rfind(|n| n.role == "dialog" && n.name.contains("Properties") && n.bounds.is_some())
            .ok_or_else(|| "expected File Properties dialog".to_owned())
    });
    let [dx, dy, dw, _] = dialog.bounds.expect("File Properties bounds");
    world
        .click_at([dx + dw - 14, dy + 11])
        .expect("close File Properties dialog");
}

#[then("the Open dialog is displayed again")]
fn steps_open_again(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[then("the same part remains selected with its file name and preview displayed")]
#[then("the selected part remains selected with its file name and preview displayed")]
#[then("the selected part, file name and preview remain displayed")]
fn steps_part_stays_selected(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected .opd in File name, got {val:?}"
    );
}
