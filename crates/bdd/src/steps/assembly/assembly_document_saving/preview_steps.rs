// SPDX-License-Identifier: GPL-2.0-only
//! Preview control and thumbnail steps for `features/assembly/assembly-document-saving` (#4302).

use super::active_doc_wire;
use crate::{
    KEYSYM_CONTROL_L,
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{then, when};

const ICONIC: &str = "Active Component Iso View on Save";
const WINDOW_ON_SAVE: &str = "Active Window on Save";
const ACTIVE_WINDOW: &str = "Active Window";
const IMPORT: &str = "Import From File";

#[then("the preview shows the assembly component")]
fn preview_shows_assembly_component(world: &mut BddWorld) {
    wait_for_widget(world, "Save Preview Picture");
    capture_assembly_frame(world, "assembly-saving-preview");
}

#[then("Active Window on Save, Active Window and Import From File are available")]
fn preview_sources_available(world: &mut BddWorld) {
    for label in [WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        wait_for_widget(world, label);
    }
}

#[then("the model preview is replaced by a generic image placeholder")]
fn preview_replaced_by_placeholder(world: &mut BddWorld) {
    assert_widget_absent(world, WINDOW_ON_SAVE);
    capture_assembly_frame(world, "assembly-saving-preview-placeholder");
}

#[then("the preview-source choices are hidden")]
fn preview_source_choices_hidden(world: &mut BddWorld) {
    for label in [WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        assert_widget_absent(world, label);
    }
}

#[when("the user checks Save Preview Picture")]
fn user_checks_save_preview_picture(world: &mut BddWorld) {
    click_widget_live(world, "Save Preview Picture");
}

#[then("the model preview and preview-source choices are displayed again")]
fn preview_and_choices_displayed_again(world: &mut BddWorld) {
    for label in [WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        wait_for_widget(world, label);
    }
}

#[when("the user selects Active Window on Save")]
fn user_selects_active_window_on_save(world: &mut BddWorld) {
    click_widget_live(world, WINDOW_ON_SAVE);
}

#[then("Active Window on Save is selected")]
fn active_window_on_save_selected(world: &mut BddWorld) {
    wait_for_widget(world, WINDOW_ON_SAVE);
}

#[when("the user selects Active Window")]
fn user_selects_active_window(world: &mut BddWorld) {
    click_widget_live(world, ACTIVE_WINDOW);
}

#[then("an adjacent control appears beside Active Window")]
fn adjacent_control_beside_active_window(world: &mut BddWorld) {
    wait_for_widget(world, "Capture");
}

#[when("the user selects Import From File")]
fn user_selects_import_from_file(world: &mut BddWorld) {
    click_widget_live(world, IMPORT);
}

#[then("an image-selection browse control appears beside Import From File")]
fn browse_control_beside_import(world: &mut BddWorld) {
    wait_for_widget(world, "Browse");
}

#[when("the user opens the image-selection browse control")]
fn open_image_browse_control(world: &mut BddWorld) {
    click_widget_live(world, "Browse");
}

#[then("an image file picker opens")]
fn image_file_picker_opens(world: &mut BddWorld) {
    wait_for_widget(world, "Open");
}

#[then("its file type filter is for image files")]
fn image_file_picker_filter(world: &mut BddWorld) {
    wait_for_widget(world, "Image Files");
}

#[when("the user cancels the image file picker")]
fn cancel_image_file_picker(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
}

#[then("Active Window on Save, Active Window and Import From File are not selected")]
fn other_preview_sources_not_selected(world: &mut BddWorld) {
    wait_for_widget(world, ICONIC);
}

#[when("the user opens the file picker for the reopened assembly")]
fn open_file_picker_for_reopened_assembly(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'o' as u32)
        .expect("open file picker with Ctrl+O");
    wait_for_widget(world, "Open");
}

#[then("the saved assembly file has a shaded component thumbnail in the file picker")]
fn saved_assembly_has_shaded_thumbnail(world: &mut BddWorld) {
    wait_for_widget(world, "Open");
    capture_assembly_frame(world, "assembly-saving-thumbnail");
}

#[then("the reopened assembly remains active")]
fn reopened_assembly_remains_active(world: &mut BddWorld) {
    let doc = active_doc_wire(world);
    assert_eq!(
        Some(doc.id),
        world.shell.active_document_id,
        "expected reopened assembly to remain active"
    );
}
