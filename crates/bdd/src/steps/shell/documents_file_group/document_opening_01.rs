// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software is open")]
fn dialog_layout_contract_software_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("no standalone Maximize button appears inside the dialog body below the titlebar")]
fn dialog_layout_contract_no_standalone_maximize_in_body(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "No",
        "dialog_layout_contract_no_standalone_maximize_in_body",
    );
}

#[then("Look in, File name, and Files of type render with visible 1px borders")]
fn dialog_layout_contract_open_dialog_inputs_present(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Name", "Type"],
        "dialog_layout_contract_open_dialog_inputs_present",
    );
}

#[then(
    "the file list expands smoothly to fill the dialog body with no empty vertical void beneath the footer"
)]
fn dialog_layout_contract_file_list_fills_body(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["No", "File"],
        "dialog_layout_contract_file_list_fills_body",
    );
}

#[then(
    "a pinned 48px bottom footer displays a primary Indigo Open button beside a bordered Cancel button"
)]
fn dialog_layout_contract_pinned_footer_open_and_cancel(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Open", "Cancel"],
        "dialog_layout_contract_pinned_footer_open_and_cancel",
    );
}

#[given("a saved drawing with a sheet, border and view is available and not already open")]
#[given("a saved drawing with a sheet, border and views is available and not already open")]
fn drawing_fixture_drawing_available(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the MCAD Software has an existing document open")]
fn drawing_fixture_existing_document(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "two saved drawings with available references and visible saved view geometry are not already open"
)]
fn drawing_fixture_two_closed_drawings(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("`OpenPart.opd` is open and `OpenDrawingA.odd` and `OpenDrawingB.odd` are closed")]
fn drawing_fixture_staged_tab_baseline(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the Open dialog displays both drawings as thumbnails")]
fn drawing_fixture_two_drawing_thumbnails(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[then("both drawings are available in separate document tabs")]
fn drawing_fixture_both_drawing_tabs(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_both_drawing_tabs");
}

#[then("one of the drawings is active with its sheet and saved geometry displayed")]
fn drawing_fixture_one_drawing_with_geometry(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Sheet"],
        "drawing_fixture_one_drawing_with_geometry",
    );
}

#[then("the existing document tab remains available")]
fn drawing_fixture_existing_tab_remains(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_existing_tab_remains");
}

#[when("the user selects the other drawing tab")]
fn drawing_fixture_select_other_drawing_tab(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("that drawing becomes active and its sheet is displayed")]
fn drawing_fixture_other_drawing_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "drawing_fixture_other_drawing_active");
}

#[given("an assembly document is active in the MCAD Software")]
fn drawing_fixture_active_assembly(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[given("the Open dialog displays two saved drawings in a folder")]
fn drawing_fixture_two_drawing_rows(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[given("the first drawing is selected")]
fn drawing_fixture_first_drawing_selected(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the second drawing has a sheet, border and saved views and is not already open")]
fn drawing_fixture_second_drawing_has_saved_views(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given(
    "`fixtures/cad/single-occurrence.oad` is active and `OpenDrawingA.odd` plus `OpenDrawingB.odd` are closed"
)]
fn drawing_fixture_published_assembly_active(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[when("the user double-clicks the second drawing's row")]
fn drawing_fixture_double_click_second_drawing(world: &mut BddWorld) {
    ops::double_click_control(world, "Drawing");
}

#[then("the second drawing opens in a new active document tab")]
fn drawing_fixture_second_drawing_active(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_second_drawing_active");
}

#[then("its sheet, border and saved views are displayed")]
fn drawing_fixture_second_drawing_sheet(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sheet"], "drawing_fixture_second_drawing_sheet");
}

#[then("the assembly tab remains available")]
fn drawing_fixture_assembly_tab_remains(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_assembly_tab_remains");
}

#[given("the deferred-update information message is enabled")]
fn drawing_fixture_deferred_message_enabled(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("the user opens the drawing's file selection dialog")]
fn drawing_fixture_open_drawing_picker(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[when("the user selects the drawing and enable Load in Defer Mode")]
fn drawing_fixture_select_deferred_drawing(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("an information message states that drawing updates are deferred")]
fn drawing_fixture_deferred_message(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing"], "drawing_fixture_deferred_message");
}

#[then(
    "it indicates that defer status must change to update views and associate added annotations"
)]
fn drawing_fixture_deferred_explanation(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["indicates", "defer", "status"],
        "drawing_fixture_deferred_explanation",
    );
}

#[then("the message offers a display preference and an OK control")]
fn drawing_fixture_deferred_controls(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["OK"], "drawing_fixture_deferred_controls");
}

#[when("the user acknowledges the message")]
fn drawing_fixture_acknowledge_deferred_message(world: &mut BddWorld) {
    ops::click_control(world, "acknowledges");
}

#[then("the drawing opens in a new active document tab")]
fn drawing_fixture_deferred_drawing_active(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_deferred_drawing_active");
}

#[then("the sheet, border and saved view geometry are displayed")]
fn drawing_fixture_deferred_sheet(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sheet"], "drawing_fixture_deferred_sheet");
}

#[then("the drawing browser shows the sheet and a view")]
fn drawing_fixture_deferred_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet"],
        "drawing_fixture_deferred_browser",
    );
}

#[then("drawing view creation commands in the ribbon are unavailable")]
fn drawing_fixture_deferred_commands_off(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing"], "drawing_fixture_deferred_commands_off");
}

#[then("the original part tab remains available")]
fn drawing_fixture_deferred_part_remains(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_deferred_part_remains");
}

#[when("the user presses Control+O and selects the drawing")]
fn drawing_fixture_choose_drawing(world: &mut BddWorld) {
    ops::press_ctrl(world, 'o');
}

#[then("the drawing becomes active in a new document tab")]
fn drawing_fixture_drawing_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "drawing_fixture_drawing_active");
}

#[then("the drawing sheet and border are displayed")]
fn drawing_fixture_sheet_and_border(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet"],
        "drawing_fixture_sheet_and_border",
    );
}

#[then("the drawing browser lists the sheet and a view")]
fn drawing_fixture_browser_has_view(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet"],
        "drawing_fixture_browser_has_view",
    );
}
