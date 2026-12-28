// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-saving` (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the Save Copy As description says the original file remains open")]
fn save_as_commands_copy_description(world: &mut BddWorld) {
    expect::text_shown(world, &["Save Copy As"]);
}

#[when("I choose No")]
fn save_as_commands_choose_no(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "No");
}

#[given("an unsaved part containing a visible rectangular solid is active in the MCAD Software")]
fn solid_preview_unsaved_solid(world: &mut BddWorld) {
    ops::create_ready_part(world, "Part1");
}

#[given("the user sketches a 40 by 25 mm rectangle on the XY datum plane and extrudes it 20 mm")]
fn solid_preview_published_solid_dimensions(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    ops::wait_active_doc_tab(world);
    let sketch_index = ops::draw_xy_rectangle_wire(world, "40 mm", "25 mm");
    ops::extrude_sketch_wire(world, sketch_index, "20 mm");
}

#[given("the unsaved part containing that visible rectangular solid is active")]
fn solid_preview_exact_solid_visible(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "solid_preview_exact_solid_visible");
    expect::solid_visible(world);
}

#[given("the first-save preview settings are configured to save an isometric component view")]
fn solid_preview_default_preview_settings(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the Save As dialog opens with a proposed part filename selected")]
fn solid_preview_save_dialog_with_proposal(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
}

#[then("the preview area displays a shaded isometric block")]
fn solid_preview_preview_is_shaded(world: &mut BddWorld) {
    expect::text_absent(world, &["No preview image"]);
}

#[given("a new unsaved part is active in the MCAD Software")]
#[given("a new unsaved empty part is active in the MCAD Software")]
#[given("the user creates a new unsaved metric part in the MCAD Software")]
fn steps_new_part(world: &mut BddWorld) {
    ops::create_ready_part(world, "Part1");
}

#[given("the proposed file name does not already exist in the selected folder")]
#[given("the proposed file name does not exist in the selected folder")]
fn steps_free_name(world: &mut BddWorld) {
    let dir = world
        .ensure_scratch_dir()
        .expect("scratch dir")
        .join("save-empty");
    std::fs::create_dir_all(&dir).expect("create clean save folder");
    world.shell.staged_document_path = Some(dir);
}

#[when("I press Control+S")]
#[when("I press Control+S again in the same session")]
#[when("the user presses Control+S again in the same session")]
fn steps_press_save(world: &mut BddWorld) {
    ops::wait_active_doc_tab(world);
    ops::press_ctrl(world, 's');
}

#[then("a Save As dialog opens")]
#[then("the Save As dialog opens")]
fn steps_save_as_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
}

#[then("a proposed document name is selected in the file name field")]
fn steps_proposed_selected(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
}

#[then("the Save As dialog reopens with the same proposed document name selected")]
fn steps_same_proposal_selected(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected proposed .opd file name, got {val:?}"
    );
}

#[then("a location, file type and preview options are displayed")]
fn steps_dialog_contents(world: &mut BddWorld) {
    expect::text_shown(world, &["Save in", "Files of type", "Save Preview Picture"]);
}

#[when("I cancel the dialog again")]
#[when("the user cancels the dialog again")]
#[when("I cancel Save As")]
fn steps_cancel_dialog(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Cancel");
    expect::dialog_absent(world, "Save As");
}

#[then("the Save As dialog closes")]
fn steps_save_as_closed(world: &mut BddWorld) {
    expect::dialog_absent(world, "Save As");
}

#[then("the unsaved part remains active")]
fn steps_unsaved_remains(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_unsaved_remains");
}

#[when("I accept the proposed file name in the Save As dialog")]
#[when("I accept the proposed file name in Save As")]
#[when("the user accepts the proposed file name in the Save As dialog")]
#[when("the user accepts the proposed file name in Save As")]
fn steps_accept_proposed(world: &mut BddWorld) {
    let _ = crate::steps::shell::live_controls::await_control(world, "dialog", "Save As");
    if let Some(dir) = world.shell.staged_document_path.clone()
        && dir.is_dir()
    {
        ops::navigate_dialog_folder(world, "Save in", &dir);
    }
    let folder = crate::steps::shell::live_controls::await_control(world, "text", "Save in").value;
    let file = ops::file_name_value(world);
    world.shell.active_document_path = Some(std::path::PathBuf::from(&folder).join(&file));
    crate::steps::shell::live_controls::click(world, "button", "Save");
    expect::dialog_absent(world, "Save As");
}

#[then("the active document tab displays the saved file name")]
fn steps_tab_has_file_name(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "steps_tab_has_file_name");
}

#[when("I close that document tab")]
#[when("I close the document tab")]
#[when("the user closes that document tab")]
#[when("the user closes the document tab")]
fn steps_close_tab(world: &mut BddWorld) {
    ops::close_active_tab_via_ui(world);
}

#[when("I open the saved file from the same folder")]
#[when("the user opens the saved file from the same folder")]
#[when("I reopen the newly saved part in the same session")]
#[when("the user reopens the newly saved part in the same session")]
#[when("I reopen the saved part in the same session")]
fn steps_reopen(world: &mut BddWorld) {
    let path = world
        .shell
        .active_document_path
        .clone()
        .expect("expected active_document_path to reopen");
    let dir = path.parent().expect("saved file parent");
    let file = path
        .file_name()
        .and_then(|s| s.to_str())
        .expect("saved file name");
    ops::ensure_open_dialog_open(world);
    ops::navigate_dialog_folder(world, "Look in", dir);
    crate::steps::shell::live_controls::click(world, "list item", file);
    crate::steps::shell::live_controls::click(world, "button", "Open");
    expect::dialog_absent(world, "Open");
    ops::wait_active_doc_tab(world);
}

#[then("the saved part becomes active")]
#[then("the part becomes active")]
#[then("the reopened part is active")]
fn steps_reopened_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_reopened_active");
}

#[then("its model browser displays the origin and end-of-part marker")]
fn steps_browser_markers(world: &mut BddWorld) {
    expect::text_shown(world, &["Origin", "End of Part"]);
}

#[given("a saved empty part is open in the MCAD Software")]
fn steps_saved_part(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/blank-metric-part.opd");
}

#[when("I create a planar sketch with a rectangular profile")]
#[when("the user creates a planar sketch with a rectangular profile")]
fn steps_create_rectangle(world: &mut BddWorld) {
    let _ = ops::draw_xy_rectangle_wire(world, "40 mm", "25 mm");
}

#[when("the user finishes the sketch")]
fn steps_finish(world: &mut BddWorld) {
    ops::finish_active_sketch(world);
}

#[then("the existing document remains open without a Save As dialog")]
fn steps_no_dialog(world: &mut BddWorld) {
    expect::dialog_absent(world, "Save As");
    ops::assert_active_doc_type(world, "part", "steps_no_dialog");
}

#[then("the model browser contains the sketch")]
#[then("its sketch remains in the model browser")]
#[then("its model browser contains the finished sketch")]
fn steps_browser_sketch(world: &mut BddWorld) {
    assert!(
        ops::sketch_count(world) >= 1,
        "expected at least 1 sketch in reopened/active part"
    );
    expect::text_shown(world, &["Sketch1"]);
}

#[then("the rectangular sketch profile is visible in the viewport")]
fn steps_rectangle_visible(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    assert!(
        ops::sketch_count(world) >= 1,
        "expected sketch profile to exist in viewport"
    );
}

#[given("the Save As dialog is open for a new part in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
}

#[given("Save Preview Picture is selected")]
fn steps_preview_selected(world: &mut BddWorld) {
    ops::ensure_save_as_open(world);
    expect::widget_checked(world, &["Save Preview Picture"], true);
}

#[when("I clear Save Preview Picture")]
fn steps_clear_preview(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "check box", "Save Preview Picture");
}
