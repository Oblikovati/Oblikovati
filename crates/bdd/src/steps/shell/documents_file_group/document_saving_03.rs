// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the Save Copy As description says the original file remains open")]
fn save_as_commands_copy_description(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "save_as_commands.copy_description.76",
    );
}

#[then("the confirmation offers Yes and No")]
fn save_as_commands_replace_choices(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "save_as_commands.replace_choices.77",
    );
}

#[when("I choose No")]
#[when("the user chooses No")]
fn save_as_commands_choose_no(world: &mut BddWorld) {
    step_op(world, "document_saving", "save_as_commands.choose_no.78");
}

#[then("the confirmation closes")]
fn save_as_commands_replace_closed(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "save_as_commands.replace_closed.79",
    );
}

#[given("an unsaved part containing a visible rectangular solid is active in the MCAD Software")]
fn solid_preview_unsaved_solid(world: &mut BddWorld) {
    step_op(world, "document_saving", "solid_preview.unsaved_solid.80");
}

#[given("the user sketches a 40 by 25 mm rectangle on the XY datum plane and extrudes it 20 mm")]
fn solid_preview_published_solid_dimensions(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "solid_preview.published_solid_dimensions.81",
    );
}

#[given("the unsaved part containing that visible rectangular solid is active")]
fn solid_preview_exact_solid_visible(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "solid_preview.exact_solid_visible.82",
    );
}

#[given("the first-save preview settings are configured to save an isometric component view")]
fn solid_preview_default_preview_settings(world: &mut BddWorld) {
    step_op(
        world,
        "document_saving",
        "solid_preview.default_preview_settings.83",
    );
}

#[then("the Save As dialog opens with a proposed part filename selected")]
fn solid_preview_save_dialog_with_proposal(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "solid_preview.save_dialog_with_proposal.84",
    );
}

#[then("Save Preview Picture is checked")]
fn solid_preview_preview_is_checked(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "solid_preview.preview_is_checked.85",
    );
}

#[then("the preview area displays a shaded isometric block")]
fn solid_preview_preview_is_shaded(world: &mut BddWorld) {
    step_check(
        world,
        "document_saving",
        "solid_preview.preview_is_shaded.86",
    );
}

#[given("a new unsaved part is active in the MCAD Software")]
#[given("a new unsaved empty part is active in the MCAD Software")]
#[given("the user creates a new unsaved metric part in the MCAD Software")]
fn steps_new_part(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.new_part.87");
}

#[given("the proposed file name does not already exist in the selected folder")]
#[given("the proposed file name does not exist in the selected folder")]
fn steps_free_name(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.free_name.88");
}

#[when("I press Control+S")]
#[when("I press Control+S again in the same session")]
#[when("the user presses Control+S")]
#[when("the user presses Control+S again in the same session")]
fn steps_press_save(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.press_save.89");
}

#[then("a Save As dialog opens")]
#[then("the Save As dialog opens")]
fn steps_save_as_opens(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.save_as_opens.90");
}

#[then("a proposed document name is selected in the file name field")]
fn steps_proposed_selected(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.proposed_selected.91");
}

#[then("the Save As dialog reopens with the same proposed document name selected")]
fn steps_same_proposal_selected(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.same_proposal_selected.92");
}

#[then("a location, file type and preview options are displayed")]
fn steps_dialog_contents(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.dialog_contents.93");
}

#[when("I cancel the dialog")]
#[when("I cancel the dialog again")]
#[when("the user cancels the dialog")]
#[when("the user cancels the dialog again")]
#[when("I cancel Save As")]
#[when("the user cancels Save As")]
fn steps_cancel_dialog(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.cancel_dialog.94");
}

#[then("the Save As dialog closes")]
fn steps_save_as_closed(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.save_as_closed.95");
}

#[then("the unsaved part remains active")]
fn steps_unsaved_remains(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.unsaved_remains.96");
}

#[when("I accept the proposed file name in the Save As dialog")]
#[when("I accept the proposed file name in Save As")]
#[when("the user accepts the proposed file name in the Save As dialog")]
#[when("the user accepts the proposed file name in Save As")]
fn steps_accept_proposed(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.accept_proposed.97");
}

#[then("the active document tab displays the saved file name")]
fn steps_tab_has_file_name(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.tab_has_file_name.98");
}

#[when("I close that document tab")]
#[when("I close the document tab")]
#[when("the user closes that document tab")]
#[when("the user closes the document tab")]
fn steps_close_tab(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.close_tab.99");
}

#[when("I open the saved file from the same folder")]
#[when("the user opens the saved file from the same folder")]
#[when("I reopen the newly saved part in the same session")]
#[when("the user reopens the newly saved part in the same session")]
#[when("I reopen the saved part in the same session")]
#[when("I reopen the saved part file")]
#[when("the user reopens the saved part file")]
fn steps_reopen(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.reopen.100");
}

#[then("the saved part becomes active")]
#[then("the part becomes active")]
#[then("the reopened part is active")]
fn steps_reopened_active(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.reopened_active.101");
}

#[then("its model browser displays the origin and end-of-part marker")]
fn steps_browser_markers(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.browser_markers.102");
}

#[given("a saved empty part is open in the MCAD Software")]
fn steps_saved_part(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.saved_part.103");
}

#[when("I create a planar sketch with a rectangular profile")]
#[when("the user creates a planar sketch with a rectangular profile")]
fn steps_create_rectangle(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.create_rectangle.104");
}

#[when("I finish the sketch")]
#[when("the user finishes the sketch")]
fn steps_finish(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.finish.105");
}

#[then("the existing document remains open without a Save As dialog")]
fn steps_no_dialog(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.no_dialog.106");
}

#[then("the model browser contains the sketch")]
#[then("its sketch remains in the model browser")]
#[then("its model browser contains the finished sketch")]
fn steps_browser_sketch(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.browser_sketch.107");
}

#[then("the rectangular sketch profile is visible in the viewport")]
fn steps_rectangle_visible(world: &mut BddWorld) {
    step_check(world, "document_saving", "steps.rectangle_visible.108");
}

#[given("the Save As dialog is open for a new part in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.dialog_open.109");
}

#[given("Save Preview Picture is selected")]
fn steps_preview_selected(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.preview_selected.110");
}

#[when("I clear Save Preview Picture")]
#[when("the user clears Save Preview Picture")]
fn steps_clear_preview(world: &mut BddWorld) {
    step_op(world, "document_saving", "steps.clear_preview.111");
}
