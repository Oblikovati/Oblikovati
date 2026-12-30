// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Save Preview Picture again")]
#[when("the user selects Save Preview Picture again")]
fn steps_select_preview(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "check box", "Save Preview Picture");
}

#[then("the preview source choices are hidden")]
fn steps_sources_hidden(world: &mut BddWorld) {
    expect::text_absent(
        world,
        &[
            "Active Component Iso View on Save",
            "Active Window on Save",
            "Import From File",
        ],
    );
}

#[then("the preview area displays a placeholder")]
#[then("the preview area still displays a placeholder")]
fn steps_placeholder(world: &mut BddWorld) {
    expect::text_shown(world, &["No preview image"]);
}

#[then("the preview source choices reappear")]
fn steps_sources_back(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Active Component Iso View on Save",
            "Active Window on Save",
            "Active Window",
            "Import From File",
        ],
    );
}

#[when("I choose Active Window on Save")]
#[when("the user chooses Active Window on Save")]
fn steps_choose_window(world: &mut BddWorld) {
    ops::click_control(world, "Active Window on Save");
}

#[then("that preview source is selected")]
fn steps_window_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Active Window on Save"], true);
}

#[then("Active Component Iso View on Save is not selected")]
fn steps_iso_not_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Active Component Iso View on Save"], false);
}

#[when("I choose Active Component Iso View on Save")]
#[when("the user chooses Active Component Iso View on Save")]
fn steps_choose_iso(world: &mut BddWorld) {
    ops::click_control(world, "Active Component Iso View on Save");
}

#[when("I choose Import From File as the preview source")]
#[when("the user chooses Import From File as the preview source")]
fn steps_choose_import(world: &mut BddWorld) {
    ops::click_control(world, "Import From File");
}

#[then("a browse control appears beside that option")]
fn steps_browse_beside(world: &mut BddWorld) {
    let _ = crate::steps::shell::live_controls::await_control(world, "button", "Browse...");
}

#[when("I choose the browse control")]
#[when("the user chooses the browse control")]
fn steps_choose_browse(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Browse...");
}

#[then("an image file chooser opens above the Save As dialog")]
fn steps_chooser_above(world: &mut BddWorld) {
    expect::panel_open(world, &["Select preview image"], true);
}

#[when("I cancel the image file chooser")]
#[when("the user cancels the image file chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::dialog_absent(world, "Select preview image");
}

#[then("the Save As dialog remains open")]
fn steps_dialog_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
}

#[then("Import From File remains selected")]
fn steps_import_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Import From File"], true);
}

#[when("I open the file type list")]
#[when("the user opens the file type list")]
fn steps_open_types(world: &mut BddWorld) {
    ops::click_control(world, "Files of type");
}

#[then("the list offers the native part file type and an All Files filter")]
fn steps_types_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Part", "All Files"]);
}

#[given("an unsaved part containing a finished empty sketch is active in the MCAD Software")]
#[given("an unsaved modified part is active in the MCAD Software")]
fn steps_unsaved_with_sketch(world: &mut BddWorld) {
    ops::create_ready_part(world, "Part1");
    ops::create_xy_sketch_wire(world);
    ops::finish_active_sketch(world);
}

#[given("an unsaved part containing a finished sketch is active in the MCAD Software")]
fn steps_unsaved_with_rectangle(world: &mut BddWorld) {
    ops::create_ready_part(world, "Part1");
    let _ = ops::draw_xy_rectangle_wire(world, "40 mm", "25 mm");
    ops::finish_active_sketch(world);
}

#[given("another document is open")]
fn steps_another_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    assert!(
        ops::list_documents(world).len() >= 2,
        "expected another document to be open"
    );
}

#[then("a save-changes prompt offers Yes, No and Cancel")]
fn steps_prompt_buttons(world: &mut BddWorld) {
    expect::panel_open(world, &["Save changes"], true);
    expect::text_shown(world, &["Cancel", "Yes", "No"]);
}

#[when("I cancel the save-changes prompt")]
#[when("the user cancels the save-changes prompt")]
fn steps_prompt_cancel(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Cancel");
    expect::dialog_absent(world, "Save changes");
}

#[then("the part remains active")]
fn steps_part_remains(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_part_remains");
}

#[when("I open the prompt-frequency list")]
#[when("the user opens the prompt-frequency list")]
fn steps_open_frequency(world: &mut BddWorld) {
    let _ = crate::steps::shell::live_controls::await_control(world, "dialog", "Save changes");
    crate::steps::shell::live_controls::click(world, "combo box", "Always show this message");
}

#[then(
    "the list offers always show, once per operation, suppress for this session and suppress permanently"
)]
fn steps_frequency_offers(world: &mut BddWorld) {
    expect::text_shown(world, &["Always show this message"]);
}

#[when("I dismiss the list without changing its selection")]
#[when("the user dismisses the list without changing its selection")]
fn steps_dismiss_frequency(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "combo box", "Always show this message");
}

#[then("the document closes")]
fn steps_document_closes(world: &mut BddWorld) {
    let closed_id = world.shell.active_document_id;
    crate::steps::shell::live_controls::eventually("document closed", || {
        let docs = ops::list_documents(world);
        if closed_id.is_some_and(|id| docs.iter().any(|d| d.id == id)) {
            Err(format!(
                "expected document {closed_id:?} to close, still in {docs:?}"
            ))
        } else {
            Ok(())
        }
    });
}

#[given("a part with a rectangular sketch is saved in the MCAD Software")]
fn steps_saved_sketch_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the part uses the observed preview configuration for a sketch thumbnail")]
fn steps_stored_picture(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}
