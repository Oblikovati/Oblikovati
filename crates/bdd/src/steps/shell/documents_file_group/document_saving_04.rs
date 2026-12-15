// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I select Save Preview Picture again")]
#[when("the user selects Save Preview Picture again")]
fn steps_select_preview(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.select_preview.112");
}

#[then("the preview source choices are hidden")]
fn steps_sources_hidden(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.sources_hidden.113");
}

#[then("the preview area displays a placeholder")]
#[then("the preview area still displays a placeholder")]
fn steps_placeholder(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.placeholder.114");
}

#[then("the preview source choices reappear")]
fn steps_sources_back(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.sources_back.115");
}

#[when("I choose Active Window on Save")]
#[when("the user chooses Active Window on Save")]
fn steps_choose_window(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.choose_window.116");
}

#[then("that preview source is selected")]
fn steps_window_selected(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.window_selected.117");
}

#[then("Active Component Iso View on Save is not selected")]
fn steps_iso_not_selected(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.iso_not_selected.118");
}

#[when("I choose Active Component Iso View on Save")]
#[when("the user chooses Active Component Iso View on Save")]
fn steps_choose_iso(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.choose_iso.119");
}

#[when("I choose Import From File as the preview source")]
#[when("the user chooses Import From File as the preview source")]
fn steps_choose_import(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.choose_import.120");
}

#[then("a browse control appears beside that option")]
fn steps_browse_beside(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.browse_beside.121");
}

#[when("I choose the browse control")]
#[when("the user chooses the browse control")]
fn steps_choose_browse(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.choose_browse.122");
}

#[then("an image file chooser opens above the Save As dialog")]
fn steps_chooser_above(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.chooser_above.123");
}

#[when("I cancel the image file chooser")]
#[when("the user cancels the image file chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.cancel_chooser.124");
}

#[then("the Save As dialog remains open")]
fn steps_dialog_remains(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.dialog_remains.125");
}

#[then("Import From File remains selected")]
fn steps_import_selected(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.import_selected.126");
}

#[when("I open the file type list")]
#[when("the user opens the file type list")]
fn steps_open_types(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.open_types.127");
}

#[then("the list offers the native part file type and an All Files filter")]
fn steps_types_offered(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.types_offered.128");
}

#[given("an unsaved part containing a finished empty sketch is active in the MCAD Software")]
#[given("an unsaved modified part is active in the MCAD Software")]
fn steps_unsaved_with_sketch(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.unsaved_with_sketch.129");
}

#[given("an unsaved part containing a finished sketch is active in the MCAD Software")]
fn steps_unsaved_with_rectangle(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.unsaved_with_rectangle.130");
}

#[given("another document is open")]
fn steps_another_open(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.another_open.131");
}

#[given("save-change prompts are configured to always show")]
fn steps_prompts_always(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.prompts_always.132");
}

#[then("a save-changes prompt offers Yes, No and Cancel")]
fn steps_prompt_buttons(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.prompt_buttons.133");
}

#[when("I choose Cancel")]
#[when("I cancel the save-changes prompt")]
#[when("the user cancels the save-changes prompt")]
#[when("I choose Cancel at the save-changes prompt")]
#[when("the user chooses Cancel at the save-changes prompt")]
fn steps_prompt_cancel(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.prompt_cancel.134");
}

#[then("the part remains active")]
fn steps_part_remains(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.part_remains.135");
}

#[when("I choose Yes in the save-changes prompt")]
#[when("the user chooses Yes in the save-changes prompt")]
#[when("I choose Yes to save changes")]
#[when("the user chooses Yes to save changes")]
fn steps_prompt_yes(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.prompt_yes.136");
}

#[when("I open the prompt-frequency list")]
#[when("the user opens the prompt-frequency list")]
fn steps_open_frequency(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.open_frequency.137");
}

#[then(
    "the list offers always show, once per operation, suppress for this session and suppress permanently"
)]
fn steps_frequency_offers(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.frequency_offers.138");
}

#[when("I dismiss the list without changing its selection")]
#[when("the user dismisses the list without changing its selection")]
fn steps_dismiss_frequency(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.dismiss_frequency.139");
}

#[then("the document closes")]
fn steps_document_closes(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.document_closes.140");
}

#[then("another open document becomes active")]
fn steps_other_active(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.other_active.141");
}

#[given("a part with a rectangular sketch is saved in the MCAD Software")]
fn steps_saved_sketch_part(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.saved_sketch_part.142");
}

#[given("the part uses the observed preview configuration for a sketch thumbnail")]
fn steps_stored_picture(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.stored_picture.143");
}
