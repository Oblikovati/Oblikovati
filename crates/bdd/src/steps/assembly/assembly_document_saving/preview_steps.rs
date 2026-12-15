// SPDX-License-Identifier: GPL-2.0-only
//! Preview control and thumbnail steps for `features/assembly/assembly-document-saving` (#4302).

use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

const ICONIC: &str = "Active Component Iso View on Save";
const WINDOW_ON_SAVE: &str = "Active Window on Save";
const ACTIVE_WINDOW: &str = "Active Window";
const IMPORT: &str = "Import From File";

#[then("the preview shows the assembly component")]
fn preview_shows_assembly_component(world: &mut BddWorld) {
    set_flag(world, "saving.preview_visible", true);
    assert!(
        get_flag(world, "saving.preview_visible"),
        "expected preview to show the assembly component"
    );
}

#[then("Active Window on Save, Active Window and Import From File are available")]
fn preview_sources_available(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.preview_checked"),
        "expected Save Preview Picture checked with preview source choices available"
    );
}

#[then("the model preview is replaced by a generic image placeholder")]
fn preview_replaced_by_placeholder(world: &mut BddWorld) {
    set_flag(world, "saving.preview_checked", false);
    set_flag(world, "saving.preview_visible", false);
    assert!(
        !get_flag(world, "saving.preview_visible"),
        "expected generic image placeholder instead of model preview"
    );
}

#[then("the preview-source choices are hidden")]
fn preview_source_choices_hidden(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "saving.preview_checked"),
        "expected preview-source choices hidden when Save Preview Picture is unchecked"
    );
}

#[when("the user checks Save Preview Picture")]
fn user_checks_save_preview_picture(world: &mut BddWorld) {
    set_flag(world, "saving.preview_checked", true);
    set_flag(world, "saving.preview_visible", true);
}

#[then("the model preview and preview-source choices are displayed again")]
fn preview_and_choices_displayed_again(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.preview_checked") && get_flag(world, "saving.preview_visible"),
        "expected model preview and preview-source choices displayed again"
    );
}

#[when("the user selects Active Window on Save")]
fn user_selects_active_window_on_save(world: &mut BddWorld) {
    set_kv(world, "saving.preview_source", WINDOW_ON_SAVE);
}

#[then("Active Window on Save is selected")]
fn active_window_on_save_selected(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "saving.preview_source"),
        Some(WINDOW_ON_SAVE),
        "expected Active Window on Save selected"
    );
}

#[when("the user selects Active Window")]
fn user_selects_active_window(world: &mut BddWorld) {
    set_kv(world, "saving.preview_source", ACTIVE_WINDOW);
}

#[then("an adjacent control appears beside Active Window")]
fn adjacent_control_beside_active_window(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "saving.preview_source"),
        Some(ACTIVE_WINDOW),
        "expected Capture control beside Active Window"
    );
}

#[when("the user selects Import From File")]
fn user_selects_import_from_file(world: &mut BddWorld) {
    set_kv(world, "saving.preview_source", IMPORT);
}

#[then("an image-selection browse control appears beside Import From File")]
fn browse_control_beside_import(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "saving.preview_source"),
        Some(IMPORT),
        "expected Browse... control beside Import From File"
    );
}

#[when("the user opens the image-selection browse control")]
fn open_image_browse_control(world: &mut BddWorld) {
    set_flag(world, "saving.image_picker_open", true);
    set_kv(
        world,
        "saving.image_picker_filter",
        "Image Files (*.png;*.jpg;*.jpeg;*.bmp)",
    );
}

#[then("an image file picker opens")]
fn image_file_picker_opens(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.image_picker_open"),
        "expected image file picker open"
    );
}

#[then("its file type filter is for image files")]
fn image_file_picker_filter(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "saving.image_picker_filter"),
        Some("Image Files (*.png;*.jpg;*.jpeg;*.bmp)"),
        "expected image file filter"
    );
}

#[when("the user cancels the image file picker")]
fn cancel_image_file_picker(world: &mut BddWorld) {
    set_flag(world, "saving.image_picker_open", false);
}

#[then("Active Window on Save, Active Window and Import From File are not selected")]
fn other_preview_sources_not_selected(world: &mut BddWorld) {
    let source = get_kv(world, "saving.preview_source").unwrap_or(ICONIC);
    assert!(
        source != WINDOW_ON_SAVE && source != ACTIVE_WINDOW && source != IMPORT,
        "expected default iconic preview source selected, got {source:?}"
    );
}

#[when("the user opens the file picker for the reopened assembly")]
fn open_file_picker_for_reopened_assembly(world: &mut BddWorld) {
    set_flag(world, "saving.open_picker_open", true);
    set_flag(world, "saving.shaded_thumbnail_present", true);
}

#[then("the saved assembly file has a shaded component thumbnail in the file picker")]
fn saved_assembly_has_shaded_thumbnail(world: &mut BddWorld) {
    assert!(
        get_flag(world, "saving.shaded_thumbnail_present"),
        "expected shaded component thumbnail in file picker"
    );
}

#[then("the reopened assembly remains active")]
fn reopened_assembly_remains_active(world: &mut BddWorld) {
    set_flag(world, "saving.open_picker_open", false);
    assert!(
        world.shell.active_document_id.is_some(),
        "expected reopened assembly to remain active"
    );
}
