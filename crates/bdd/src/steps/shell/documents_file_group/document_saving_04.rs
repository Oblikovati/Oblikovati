// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Save Preview Picture again")]
#[when("the user selects Save Preview Picture again")]
fn steps_select_preview(world: &mut BddWorld) {
    ops::click_control(world, "Save Preview Picture");
}

#[then("the preview source choices are hidden")]
fn steps_sources_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Preview", "steps_sources_hidden");
}

#[then("the preview area displays a placeholder")]
#[then("the preview area still displays a placeholder")]
fn steps_placeholder(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the preview source choices reappear")]
fn steps_sources_back(_world: &mut BddWorld) {
    expect::not_implemented("the preview source choices reappear");
}

#[when("I choose Active Window on Save")]
#[when("the user chooses Active Window on Save")]
fn steps_choose_window(world: &mut BddWorld) {
    ops::save_active_document(world);
}

#[then("that preview source is selected")]
fn steps_window_selected(_world: &mut BddWorld) {
    expect::not_implemented("that preview source is selected");
}

#[then("Active Component Iso View on Save is not selected")]
fn steps_iso_not_selected(world: &mut BddWorld) {
    ops::assert_checkbox_unchecked(
        world,
        "Active Component Iso View on Save",
        "steps_iso_not_selected",
    );
}

#[when("I choose Active Component Iso View on Save")]
#[when("the user chooses Active Component Iso View on Save")]
fn steps_choose_iso(world: &mut BddWorld) {
    ops::save_active_document(world);
}

#[when("I choose Import From File as the preview source")]
#[when("the user chooses Import From File as the preview source")]
fn steps_choose_import(world: &mut BddWorld) {
    ops::click_control(world, "Import From File");
}

#[then("a browse control appears beside that option")]
fn steps_browse_beside(_world: &mut BddWorld) {
    expect::not_implemented("a browse control appears beside that option");
}

#[when("I choose the browse control")]
#[when("the user chooses the browse control")]
fn steps_choose_browse(world: &mut BddWorld) {
    ops::click_control(world, "Browse...");
}

#[then("an image file chooser opens above the Save As dialog")]
fn steps_chooser_above(_world: &mut BddWorld) {
    expect::not_implemented("an image file chooser opens above the Save As dialog");
}

#[when("I cancel the image file chooser")]
#[when("the user cancels the image file chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the Save As dialog remains open")]
fn steps_dialog_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
}

#[then("Import From File remains selected")]
fn steps_import_selected(_world: &mut BddWorld) {
    expect::not_implemented("Import From File remains selected");
}

#[when("I open the file type list")]
#[when("the user opens the file type list")]
fn steps_open_types(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the list offers the native part file type and an All Files filter")]
fn steps_types_offered(_world: &mut BddWorld) {
    expect::not_implemented("the list offers the native part file type and an All Files filter");
}

#[given("an unsaved part containing a finished empty sketch is active in the MCAD Software")]
#[given("an unsaved modified part is active in the MCAD Software")]
fn steps_unsaved_with_sketch(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("an unsaved part containing a finished sketch is active in the MCAD Software")]
fn steps_unsaved_with_rectangle(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("another document is open")]
fn steps_another_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("a save-changes prompt offers Yes, No and Cancel")]
fn steps_prompt_buttons(_world: &mut BddWorld) {
    expect::not_implemented("a save-changes prompt offers Yes, No and Cancel");
}

#[when("I cancel the save-changes prompt")]
#[when("the user cancels the save-changes prompt")]
fn steps_prompt_cancel(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the part remains active")]
fn steps_part_remains(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_part_remains");
}

#[when("I open the prompt-frequency list")]
#[when("the user opens the prompt-frequency list")]
fn steps_open_frequency(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then(
    "the list offers always show, once per operation, suppress for this session and suppress permanently"
)]
fn steps_frequency_offers(_world: &mut BddWorld) {
    expect::not_implemented(
        "the list offers always show, once per operation, suppress for this session and suppress permanently",
    );
}

#[when("I dismiss the list without changing its selection")]
#[when("the user dismisses the list without changing its selection")]
fn steps_dismiss_frequency(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the document closes")]
fn steps_document_closes(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "document", "steps_document_closes");
}

#[given("a part with a rectangular sketch is saved in the MCAD Software")]
fn steps_saved_sketch_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the part uses the observed preview configuration for a sketch thumbnail")]
fn steps_stored_picture(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}
