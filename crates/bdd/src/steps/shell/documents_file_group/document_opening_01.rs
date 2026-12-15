// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software is open")]
fn dialog_layout_contract_software_open(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "dialog_layout_contract.software_open.1",
    );
}

#[then("no standalone Maximize button appears inside the dialog body below the titlebar")]
fn dialog_layout_contract_no_standalone_maximize_in_body(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "dialog_layout_contract.no_standalone_maximize_in_body.2",
    );
}

#[then("Look in, File name, and Files of type render with visible 1px borders")]
fn dialog_layout_contract_open_dialog_inputs_present(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "dialog_layout_contract.open_dialog_inputs_present.3",
    );
}

#[then(
    "the file list expands smoothly to fill the dialog body with no empty vertical void beneath the footer"
)]
fn dialog_layout_contract_file_list_fills_body(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "dialog_layout_contract.file_list_fills_body.4",
    );
}

#[then(
    "a pinned 48px bottom footer displays a primary Indigo Open button beside a bordered Cancel button"
)]
fn dialog_layout_contract_pinned_footer_open_and_cancel(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "dialog_layout_contract.pinned_footer_open_and_cancel.5",
    );
}

#[given("a saved drawing with a sheet, border and view is available and not already open")]
#[given("a saved drawing with a sheet, border and views is available and not already open")]
fn drawing_fixture_drawing_available(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.drawing_available.6",
    );
}

#[given("the MCAD Software has an existing document open")]
fn drawing_fixture_existing_document(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.existing_document.7",
    );
}

#[given(
    "two saved drawings with available references and visible saved view geometry are not already open"
)]
fn drawing_fixture_two_closed_drawings(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.two_closed_drawings.8",
    );
}

#[given("`OpenPart.opd` is open and `OpenDrawingA.odd` and `OpenDrawingB.odd` are closed")]
fn drawing_fixture_staged_tab_baseline(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.staged_tab_baseline.9",
    );
}

#[given("the Open dialog displays both drawings as thumbnails")]
fn drawing_fixture_two_drawing_thumbnails(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.two_drawing_thumbnails.10",
    );
}

#[then("both drawings are available in separate document tabs")]
fn drawing_fixture_both_drawing_tabs(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.both_drawing_tabs.11",
    );
}

#[then("one of the drawings is active with its sheet and saved geometry displayed")]
fn drawing_fixture_one_drawing_with_geometry(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.one_drawing_with_geometry.12",
    );
}

#[then("the existing document tab remains available")]
fn drawing_fixture_existing_tab_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.existing_tab_remains.13",
    );
}

#[when("the user selects the other drawing tab")]
fn drawing_fixture_select_other_drawing_tab(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.select_other_drawing_tab.14",
    );
}

#[then("that drawing becomes active and its sheet is displayed")]
fn drawing_fixture_other_drawing_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.other_drawing_active.15",
    );
}

#[given("an assembly document is active in the MCAD Software")]
fn drawing_fixture_active_assembly(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.active_assembly.16",
    );
}

#[given("the Open dialog displays two saved drawings in a folder")]
fn drawing_fixture_two_drawing_rows(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.two_drawing_rows.17",
    );
}

#[given("the first drawing is selected")]
fn drawing_fixture_first_drawing_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.first_drawing_selected.18",
    );
}

#[given("the second drawing has a sheet, border and saved views and is not already open")]
fn drawing_fixture_second_drawing_has_saved_views(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.second_drawing_has_saved_views.19",
    );
}

#[given(
    "`fixtures/cad/single-occurrence.oad` is active and `OpenDrawingA.odd` plus `OpenDrawingB.odd` are closed"
)]
fn drawing_fixture_published_assembly_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.published_assembly_active.20",
    );
}

#[when("the user double-clicks the second drawing's row")]
fn drawing_fixture_double_click_second_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.double_click_second_drawing.21",
    );
}

#[then("the second drawing opens in a new active document tab")]
fn drawing_fixture_second_drawing_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.second_drawing_active.22",
    );
}

#[then("its sheet, border and saved views are displayed")]
fn drawing_fixture_second_drawing_sheet(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.second_drawing_sheet.23",
    );
}

#[then("the assembly tab remains available")]
fn drawing_fixture_assembly_tab_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.assembly_tab_remains.24",
    );
}

#[given("the deferred-update information message is enabled")]
fn drawing_fixture_deferred_message_enabled(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.deferred_message_enabled.25",
    );
}

#[when("the user opens the drawing's file selection dialog")]
fn drawing_fixture_open_drawing_picker(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.open_drawing_picker.26",
    );
}

#[when("the user selects the drawing and enable Load in Defer Mode")]
fn drawing_fixture_select_deferred_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.select_deferred_drawing.27",
    );
}

#[then("an information message states that drawing updates are deferred")]
fn drawing_fixture_deferred_message(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_message.28",
    );
}

#[then(
    "it indicates that defer status must change to update views and associate added annotations"
)]
fn drawing_fixture_deferred_explanation(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_explanation.29",
    );
}

#[then("the message offers a display preference and an OK control")]
fn drawing_fixture_deferred_controls(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_controls.30",
    );
}

#[when("the user acknowledges the message")]
fn drawing_fixture_acknowledge_deferred_message(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.acknowledge_deferred_message.31",
    );
}

#[then("the drawing opens in a new active document tab")]
fn drawing_fixture_deferred_drawing_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_drawing_active.32",
    );
}

#[then("the sheet, border and saved view geometry are displayed")]
fn drawing_fixture_deferred_sheet(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_sheet.33",
    );
}

#[then("the drawing browser shows the sheet and a view")]
fn drawing_fixture_deferred_browser(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_browser.34",
    );
}

#[then("drawing view creation commands in the ribbon are unavailable")]
fn drawing_fixture_deferred_commands_off(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_commands_off.35",
    );
}

#[then("the original part tab remains available")]
fn drawing_fixture_deferred_part_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.deferred_part_remains.36",
    );
}

#[when("the user presses Control+O and selects the drawing")]
fn drawing_fixture_choose_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "drawing_fixture.choose_drawing.37",
    );
}

#[then("the drawing becomes active in a new document tab")]
fn drawing_fixture_drawing_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.drawing_active.38",
    );
}

#[then("the drawing sheet and border are displayed")]
fn drawing_fixture_sheet_and_border(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.sheet_and_border.39",
    );
}

#[then("the drawing browser lists the sheet and a view")]
fn drawing_fixture_browser_has_view(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "drawing_fixture.browser_has_view.40",
    );
}
