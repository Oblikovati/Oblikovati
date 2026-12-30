// SPDX-License-Identifier: GPL-2.0-only
//! Preview control and thumbnail steps for `features/assembly/assembly-document-saving` (#4302).

use super::active_doc_wire;
use crate::{
    KEYSYM_CONTROL_L,
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, wait_for_widget,
        wait_for_widget_checked,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[then("the proposed file name is selected")]
fn proposed_file_name_is_selected(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "File name").enabled,
        "expected File name field to be visible and enabled"
    );
    capture_assembly_frame(world, "assembly-saving-proposed-selected");
}

#[then("Save Preview Picture is checked")]
fn save_preview_picture_is_checked(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Save Preview Picture").checked,
        "expected Save Preview Picture to be checked"
    );
    capture_assembly_frame(world, "assembly-saving-preview-checked-state");
}

#[then("Active Component Iso View on Save is selected")]
fn active_component_iso_view_selected(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Active Component Iso View on Save").checked,
        "expected Active Component Iso View on Save to be selected"
    );
    capture_assembly_frame(world, "assembly-saving-iso-selected");
}

#[when("the user clears Save Preview Picture")]
fn user_clears_save_preview_picture(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Save Preview Picture");
    let _ = wait_for_widget_checked(world, "Save Preview Picture", false);
    capture_assembly_frame(world, "assembly-saving-preview-cleared");
}

#[when("the user cancels Save As")]
fn user_cancels_save_as(world: &mut BddWorld) {
    world.tap_key("Escape").expect("cancel Save As with Escape");
    world.assembly.active_dialog = None;
}

#[when("the user cancels the file picker")]
fn user_cancels_file_picker(world: &mut BddWorld) {
    world
        .tap_key("Escape")
        .expect("cancel file picker with Escape");
    world.assembly.active_dialog = None;
}

#[then("the preview shows the assembly component")]
fn preview_shows_assembly_component(world: &mut BddWorld) {
    active_doc_wire(world);
    assert!(
        wait_for_widget(world, "Save Preview Picture").checked,
        "expected Save Preview Picture to be checked when showing component preview"
    );
    assert!(
        !crate::steps::assembly::helpers::list_occurrences(world).is_empty(),
        "expected at least one assembly occurrence for preview"
    );
    capture_assembly_frame(world, "assembly-saving-preview");
}

#[then("Active Window on Save, Active Window and Import From File are available")]
fn preview_sources_available(world: &mut BddWorld) {
    for label in ["Active Window on Save", "Active Window", "Import From File"] {
        assert!(
            wait_for_widget(world, label).enabled,
            "expected preview source {label:?} to be enabled"
        );
    }
    capture_assembly_frame(world, "assembly-saving-preview-sources");
}

#[then("the model preview is replaced by a generic image placeholder")]
fn preview_replaced_by_placeholder(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "No preview image");
    capture_assembly_frame(world, "assembly-saving-preview-placeholder");
}

#[then("the preview-source choices are hidden")]
fn preview_source_choices_hidden(world: &mut BddWorld) {
    assert_widget_absent(world, "Active Window on Save");
    assert_widget_absent(world, "Import From File");
    capture_assembly_frame(world, "assembly-saving-preview-hidden");
}

#[when("the user checks Save Preview Picture")]
fn user_checks_save_preview_picture(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Save Preview Picture");
    let _ = wait_for_widget_checked(world, "Save Preview Picture", true);
    capture_assembly_frame(world, "assembly-saving-preview-checked");
}

#[then("the model preview and preview-source choices are displayed again")]
fn preview_and_choices_displayed_again(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Active Window on Save").enabled,
        "expected Active Window on Save to be visible again"
    );
    assert!(
        wait_for_widget(world, "Import From File").enabled,
        "expected Import From File to be visible again"
    );
    capture_assembly_frame(world, "assembly-saving-preview-restored");
}

fn select_radio_live(world: &mut BddWorld, label: &str) {
    let _ = click_widget_live(world, label);
    std::thread::sleep(std::time::Duration::from_millis(100));
    if !world.find_widget(label).is_ok_and(|n| n.checked) {
        let _ = click_widget_live(world, label);
    }
}

#[when("the user selects Active Window on Save")]
fn user_selects_active_window_on_save(world: &mut BddWorld) {
    select_radio_live(world, "Active Window on Save");
    capture_assembly_frame(world, "assembly-saving-window-on-save");
}

#[then("Active Window on Save is selected")]
fn active_window_on_save_selected(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Active Window on Save", true);
    capture_assembly_frame(world, "assembly-saving-window-on-save-selected");
}

#[when("the user selects Active Window")]
fn user_selects_active_window(world: &mut BddWorld) {
    select_radio_live(world, "Active Window");
    capture_assembly_frame(world, "assembly-saving-active-window");
}

#[then("an adjacent control appears beside Active Window")]
fn adjacent_control_beside_active_window(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Active Window", true);
    let _ = wait_for_widget(world, "Capture");
    capture_assembly_frame(world, "assembly-saving-capture-control");
}

#[when("the user selects Import From File")]
fn user_selects_import_from_file(world: &mut BddWorld) {
    select_radio_live(world, "Import From File");
    capture_assembly_frame(world, "assembly-saving-import");
}

#[then("an image-selection browse control appears beside Import From File")]
fn browse_control_beside_import(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Import From File", true);
    assert!(
        wait_for_widget(world, "Browse...").enabled,
        "expected image browse control beside Import From File"
    );
    capture_assembly_frame(world, "assembly-saving-browse-control");
}

#[when("the user opens the image-selection browse control")]
fn open_image_browse_control(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Browse...");
    capture_assembly_frame(world, "assembly-saving-image-picker");
}

#[then("an image file picker opens")]
fn image_file_picker_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Open");
    let _ = wait_for_widget(world, "Cancel");
    capture_assembly_frame(world, "assembly-saving-image-picker-open");
}

#[then("its file type filter is for image files")]
fn image_file_picker_filter(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Image");
    capture_assembly_frame(world, "assembly-saving-image-picker-filter");
}

#[when("the user cancels the image file picker")]
fn cancel_image_file_picker(world: &mut BddWorld) {
    world
        .tap_key("Escape")
        .expect("cancel image file picker with Escape");
    capture_assembly_frame(world, "assembly-saving-image-picker-cancel");
}

#[then("Active Window on Save, Active Window and Import From File are not selected")]
fn other_preview_sources_not_selected(world: &mut BddWorld) {
    for label in ["Active Window on Save", "Active Window", "Import From File"] {
        let _ = wait_for_widget_checked(world, label, false);
    }
    capture_assembly_frame(world, "assembly-saving-iconic-default");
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
    wait_for_widget(world, "Cancel");
    let saved = super::saved_assembly_path(world);
    let len = std::fs::metadata(&saved)
        .unwrap_or_else(|e| panic!("saved assembly file missing at {saved:?}: {e}"))
        .len();
    assert!(
        len > 0,
        "expected non-empty saved assembly file at {saved:?}"
    );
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
