// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the Open dialog remains open")]
fn steps_dialog_stays(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.dialog_stays.237");
}

#[when("I choose the selected file's properties link")]
#[when("the user chooses the selected file's properties link")]
fn steps_choose_properties(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.choose_properties.238");
}

#[then("a separate properties window opens for that part")]
fn steps_properties_open(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.properties_open.239");
}

#[then("its General tab shows file type, location, size and file dates")]
fn steps_general_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.general_rows.240");
}

#[when("I choose the Summary tab")]
#[when("the user chooses the Summary tab")]
fn steps_summary_tab(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.summary_tab.241");
}

#[then("fields including Title, Subject, Author, Category and Comments are displayed")]
fn steps_summary_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.summary_rows.242");
}

#[when("I choose the Project tab")]
#[when("the user chooses the Project tab")]
fn steps_project_tab(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.project_tab.243");
}

#[then("fields including Part Number, Description, Revision Number and Designer are displayed")]
fn steps_project_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.project_rows.244");
}

#[when("I choose the Thumbnail tab")]
#[when("the user chooses the Thumbnail tab")]
fn steps_thumbnail_tab(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.thumbnail_tab.245");
}

#[then("the saved part preview is displayed")]
fn steps_thumbnail_shown(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.thumbnail_shown.246");
}

#[when("I cancel the properties window without editing")]
#[when("the user cancels the properties window without editing")]
fn steps_cancel_properties(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.cancel_properties.247");
}

#[then("the Open dialog is displayed again")]
fn steps_open_again(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.open_again.248");
}

#[then("the same part remains selected with its file name and preview displayed")]
#[then("the selected part remains selected with its file name and preview displayed")]
#[then("the selected part, file name and preview remain displayed")]
fn steps_part_stays_selected(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.part_stays_selected.249");
}
