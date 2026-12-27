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
fn steps_properties_open(_world: &mut BddWorld) {
    expect::not_implemented("a separate properties window opens for that part");
}

#[then("its General tab shows file type, location, size and file dates")]
fn steps_general_rows(_world: &mut BddWorld) {
    expect::not_implemented("its General tab shows file type, location, size and file dates");
}

#[when("I choose the Summary tab")]
#[when("the user chooses the Summary tab")]
fn steps_summary_tab(world: &mut BddWorld) {
    ops::click_control(world, "Summary");
}

#[then("fields including Title, Subject, Author, Category and Comments are displayed")]
fn steps_summary_rows(_world: &mut BddWorld) {
    expect::not_implemented(
        "fields including Title, Subject, Author, Category and Comments are displayed",
    );
}

#[when("I choose the Project tab")]
#[when("the user chooses the Project tab")]
fn steps_project_tab(world: &mut BddWorld) {
    ops::click_control(world, "Project");
}

#[then("fields including Part Number, Description, Revision Number and Designer are displayed")]
fn steps_project_rows(_world: &mut BddWorld) {
    expect::not_implemented(
        "fields including Part Number, Description, Revision Number and Designer are displayed",
    );
}

#[when("I choose the Thumbnail tab")]
#[when("the user chooses the Thumbnail tab")]
fn steps_thumbnail_tab(world: &mut BddWorld) {
    ops::click_control(world, "Thumbnail");
}

#[then("the saved part preview is displayed")]
fn steps_thumbnail_shown(_world: &mut BddWorld) {
    expect::not_implemented("the saved part preview is displayed");
}

#[when("I cancel the properties window without editing")]
#[when("the user cancels the properties window without editing")]
fn steps_cancel_properties(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[then("the Open dialog is displayed again")]
fn steps_open_again(world: &mut BddWorld) {
    expect::text_shown(world, &["Open"]);
}

#[then("the same part remains selected with its file name and preview displayed")]
#[then("the selected part remains selected with its file name and preview displayed")]
#[then("the selected part, file name and preview remain displayed")]
fn steps_part_stays_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
