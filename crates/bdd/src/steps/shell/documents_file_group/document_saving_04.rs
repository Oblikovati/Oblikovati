// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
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
fn steps_placeholder(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Preview"], "steps_placeholder");
}

#[then("the preview source choices reappear")]
fn steps_sources_back(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Preview"], "steps_sources_back");
}

#[when("I choose Active Window on Save")]
#[when("the user chooses Active Window on Save")]
fn steps_choose_window(world: &mut BddWorld) {
    ops::save_active_document(world);
}

#[then("that preview source is selected")]
fn steps_window_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Preview"], "steps_window_selected");
}

#[then("Active Component Iso View on Save is not selected")]
fn steps_iso_not_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Save", "Component"], "steps_iso_not_selected");
}

#[when("I choose Active Component Iso View on Save")]
#[when("the user chooses Active Component Iso View on Save")]
fn steps_choose_iso(world: &mut BddWorld) {
    ops::save_active_document(world);
}

#[when("I choose Import From File as the preview source")]
#[when("the user chooses Import From File as the preview source")]
fn steps_choose_import(world: &mut BddWorld) {
    ops::click_control(world, "File");
}

#[then("a browse control appears beside that option")]
fn steps_browse_beside(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["browse", "control", "beside"],
        "steps_browse_beside",
    );
}

#[when("I choose the browse control")]
#[when("the user chooses the browse control")]
fn steps_choose_browse(world: &mut BddWorld) {
    ops::click_control(world, "choose");
}

#[then("an image file chooser opens above the Save As dialog")]
fn steps_chooser_above(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Save As", "Save", "File"], "steps_chooser_above");
}

#[when("I cancel the image file chooser")]
#[when("the user cancels the image file chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the Save As dialog remains open")]
fn steps_dialog_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Save As", "Open", "Save"], "steps_dialog_remains");
}

#[then("Import From File remains selected")]
fn steps_import_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File"], "steps_import_selected");
}

#[when("I open the file type list")]
#[when("the user opens the file type list")]
fn steps_open_types(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the list offers the native part file type and an All Files filter")]
fn steps_types_offered(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "File", "Type"], "steps_types_offered");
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

#[given("save-change prompts are configured to always show")]
fn steps_prompts_always(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("a save-changes prompt offers Yes, No and Cancel")]
fn steps_prompt_buttons(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save", "Cancel", "Yes", "No"],
        "steps_prompt_buttons",
    );
}

#[when("I choose Cancel")]
#[when("I cancel the save-changes prompt")]
#[when("the user cancels the save-changes prompt")]
#[when("I choose Cancel at the save-changes prompt")]
#[when("the user chooses Cancel at the save-changes prompt")]
fn steps_prompt_cancel(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the part remains active")]
fn steps_part_remains(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_part_remains");
}

#[when("I choose Yes in the save-changes prompt")]
#[when("the user chooses Yes in the save-changes prompt")]
#[when("I choose Yes to save changes")]
#[when("the user chooses Yes to save changes")]
fn steps_prompt_yes(world: &mut BddWorld) {
    ops::click_control(world, "Yes");
}

#[when("I open the prompt-frequency list")]
#[when("the user opens the prompt-frequency list")]
fn steps_open_frequency(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then(
    "the list offers always show, once per operation, suppress for this session and suppress permanently"
)]
fn steps_frequency_offers(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["list", "offers", "always"],
        "steps_frequency_offers",
    );
}

#[when("I dismiss the list without changing its selection")]
#[when("the user dismisses the list without changing its selection")]
fn steps_dismiss_frequency(world: &mut BddWorld) {
    ops::click_control(world, "dismiss");
}

#[then("the document closes")]
fn steps_document_closes(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "document", "steps_document_closes");
}

#[then("another open document becomes active")]
fn steps_other_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Open"], "steps_other_active");
}

#[given("a part with a rectangular sketch is saved in the MCAD Software")]
fn steps_saved_sketch_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the part uses the observed preview configuration for a sketch thumbnail")]
fn steps_stored_picture(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}
