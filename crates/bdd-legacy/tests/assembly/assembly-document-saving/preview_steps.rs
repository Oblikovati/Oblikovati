// SPDX-License-Identifier: GPL-2.0-only
//! Preview control and thumbnail assertions for `assembly/assembly-document-saving`.
use super::*;
use cucumber::{then, when};

const ICONIC: &str = "Active Component Iso View on Save";
const WINDOW_ON_SAVE: &str = "Active Window on Save";
const ACTIVE_WINDOW: &str = "Active Window";
const IMPORT: &str = "Import From File";
const NO_PREVIEW: &str = "No preview image";
const IMAGE_CHOOSER: &str = "Select preview image";

fn assert_shaded_preview_above(world: &mut ApplicationWorld, anchor_label: &str) {
    world.expect_no_text("Picture captured on save");
    world.expect_no_text(NO_PREVIEW);
    let anchor = world.run(anchor_label).clone();
    let capture = capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as usize;
    let left = anchor.minimum[0] as usize;
    let bottom = anchor.minimum[1] as usize - 8;
    let top = bottom.saturating_sub(90);
    let mut colours = std::collections::BTreeSet::new();
    for y in top..bottom {
        for x in left..(left + 220).min(width) {
            let offset = (y * width + x) * 4;
            colours.insert([
                capture.rgba[offset] / 8,
                capture.rgba[offset + 1] / 8,
                capture.rgba[offset + 2] / 8,
            ]);
        }
    }
    assert!(
        colours.len() >= 4,
        "expected shaded component preview above {anchor_label:?}, found {} colours",
        colours.len()
    );
}

#[then("the preview shows the assembly component")]
fn preview_shows_assembly_component(world: &mut ApplicationWorld) {
    settle(world);
    assert_shaded_preview_above(world, "Save Preview Picture");
}

#[then("Active Window on Save, Active Window and Import From File are available")]
fn preview_sources_available(world: &mut ApplicationWorld) {
    for label in [WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        world.expect_text(label);
    }
}

#[then("the model preview is replaced by a generic image placeholder")]
fn preview_replaced_by_placeholder(world: &mut ApplicationWorld) {
    world.expect_text(NO_PREVIEW);
}

#[then("the preview-source choices are hidden")]
fn preview_source_choices_hidden(world: &mut ApplicationWorld) {
    for label in [ICONIC, WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        world.expect_no_text(label);
    }
}

#[when("the user checks Save Preview Picture")]
fn user_checks_save_preview_picture(world: &mut ApplicationWorld) {
    assert!(!world.checked("Save Preview Picture"));
    world.click_text("Save Preview Picture");
    settle(world);
    assert!(world.checked("Save Preview Picture"));
}

#[then("the model preview and preview-source choices are displayed again")]
fn preview_and_choices_displayed_again(world: &mut ApplicationWorld) {
    for label in [ICONIC, WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        world.expect_text(label);
    }
    assert_shaded_preview_above(world, "Save Preview Picture");
}

#[when("the user selects Active Window on Save")]
fn user_selects_active_window_on_save(world: &mut ApplicationWorld) {
    world.click_text(WINDOW_ON_SAVE);
    settle(world);
}

#[then("Active Window on Save is selected")]
fn active_window_on_save_selected(world: &mut ApplicationWorld) {
    assert!(world.radio_selected(WINDOW_ON_SAVE));
    assert!(!world.radio_selected(ICONIC));
}

#[when("the user selects Active Window")]
fn user_selects_active_window(world: &mut ApplicationWorld) {
    world.click_text(ACTIVE_WINDOW);
    settle(world);
    assert!(world.radio_selected(ACTIVE_WINDOW));
}

#[then("an adjacent control appears beside Active Window")]
fn adjacent_control_beside_active_window(world: &mut ApplicationWorld) {
    let option = world.run(ACTIVE_WINDOW);
    let button = world.run("Capture");
    assert!(
        button.list == option.list
            && button.minimum[0] > option.maximum[0]
            && (button.center()[1] - option.center()[1]).abs() < 6.,
        "expected Capture beside Active Window; option={option:?}, button={button:?}"
    );
}

#[when("the user selects Import From File")]
fn user_selects_import_from_file(world: &mut ApplicationWorld) {
    world.click_text(IMPORT);
    settle(world);
    assert!(world.radio_selected(IMPORT));
}

#[then("an image-selection browse control appears beside Import From File")]
fn browse_control_beside_import(world: &mut ApplicationWorld) {
    let option = world.run(IMPORT);
    let button = world.run("Browse...");
    assert!(
        button.list == option.list
            && button.minimum[0] > option.maximum[0]
            && (button.center()[1] - option.center()[1]).abs() < 6.,
        "expected Browse... beside Import From File; option={option:?}, button={button:?}"
    );
}

#[when("the user opens the image-selection browse control")]
fn open_image_browse_control(world: &mut ApplicationWorld) {
    let button = world.run("Browse...").center();
    world.click(diagnostics::pointer_pixels(button));
    settle(world);
}

#[then("an image file picker opens")]
fn image_file_picker_opens(world: &mut ApplicationWorld) {
    let chooser = world.run(IMAGE_CHOOSER).list;
    let dialog = world.run(SAVE_IN).list;
    assert!(chooser > dialog, "expected image picker above Save As");
}

#[then("its file type filter is for image files")]
fn image_file_picker_filter(world: &mut ApplicationWorld) {
    world.expect_text("Image Files (*.png;*.jpg;*.jpeg;*.bmp)");
}

#[when("the user cancels the image file picker")]
fn cancel_image_file_picker(world: &mut ApplicationWorld) {
    click_dialog_cancel(world);
    settle(world);
    world.expect_no_text(IMAGE_CHOOSER);
}

#[then("Active Window on Save, Active Window and Import From File are not selected")]
fn other_preview_sources_not_selected(world: &mut ApplicationWorld) {
    for label in [WINDOW_ON_SAVE, ACTIVE_WINDOW, IMPORT] {
        assert!(
            !world.radio_selected(label),
            "expected {label:?} to be unselected"
        );
    }
}

#[when("the user opens the file picker for the reopened assembly")]
fn open_file_picker_for_reopened_assembly(world: &mut ApplicationWorld) {
    let path = world.saved_path.clone().expect("expected saved path");
    let folder = path.parent().expect("saved file folder");
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .expect("saved file name");
    document_opening::open_dialog(world);
    document_opening::look_in(world, folder);
    document_opening::select_row(world, file_name);
    settle(world);
}

#[then("the saved assembly file has a shaded component thumbnail in the file picker")]
fn saved_assembly_has_shaded_thumbnail(world: &mut ApplicationWorld) {
    let path = world.saved_path.clone().expect("expected saved path");
    let picture = oblikovati_persistence::package::preview_picture_of_file(&path)
        .expect("expected preview picture saved inside .oad package");
    let unique: std::collections::BTreeSet<_> = picture.rgb.iter().copied().collect();
    assert!(
        unique.len() >= 4,
        "expected shaded saved thumbnail, found {} unique colours",
        unique.len()
    );
    world.expect_no_text(NO_PREVIEW);
}

#[then("the reopened assembly remains active")]
fn reopened_assembly_remains_active(world: &mut ApplicationWorld) {
    world.expect_no_text("Look in");
    expect_saved_tab_and_root_match(world);
}
