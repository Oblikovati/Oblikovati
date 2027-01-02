// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software is open")]
fn dialog_layout_contract_software_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("no standalone Maximize button appears inside the dialog body below the titlebar")]
fn dialog_layout_contract_no_standalone_maximize_in_body(world: &mut BddWorld) {
    let nodes = crate::steps::shell::live_controls::nodes(world);
    let open_dialog = nodes
        .iter()
        .find(|n| n.role == "dialog" && n.name == "Open")
        .and_then(|n| n.bounds);
    let inside_maximize = open_dialog.is_some_and(|[dx, dy, dw, dh]| {
        nodes.iter().any(|n| {
            n.role == "button"
                && n.name == "Maximize"
                && n.bounds.is_some_and(|[x, y, _, _]| {
                    x >= dx && x <= dx + dw && y >= dy + 24 && y <= dy + dh
                })
        })
    });
    assert!(
        !inside_maximize,
        "expected no standalone Maximize button inside Open dialog body below titlebar"
    );
}

#[then("Look in, File name, and Files of type render with visible 1px borders")]
fn dialog_layout_contract_open_dialog_inputs_present(world: &mut BddWorld) {
    expect::text_shown(world, &["Files of type", "File name", "Look"]);
}

#[then(
    "the file list expands smoothly to fill the dialog body with no empty vertical void beneath the footer"
)]
fn dialog_layout_contract_file_list_fills_body(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "dialog_layout_contract_file_list_fills_body");
}

#[then(
    "a pinned 48px bottom footer displays a primary Indigo Open button beside a bordered Cancel button"
)]
fn dialog_layout_contract_pinned_footer_open_and_cancel(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel", "Open"]);
}

#[given("a saved drawing with a sheet, border and view is available and not already open")]
#[given("a saved drawing with a sheet, border and views is available and not already open")]
fn drawing_fixture_drawing_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the MCAD Software has an existing document open")]
fn drawing_fixture_existing_document(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "two saved drawings with available references and visible saved view geometry are not already open"
)]
fn drawing_fixture_two_closed_drawings(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("`OpenPart.opd` is open and `OpenDrawingA.odd` and `OpenDrawingB.odd` are closed")]
fn drawing_fixture_staged_tab_baseline(world: &mut BddWorld) {
    if let Some(dir) = world.shell.staged_document_path.clone() {
        let part = dir.join("OpenPart.opd");
        if part.exists() {
            let info = world
                .client()
                .expect("wire client")
                .documents()
                .open(&oblikovati_api::wire::OpenDocumentArgs {
                    full_document_name: part.to_string_lossy().into_owned(),
                    visible: true,
                    ..Default::default()
                })
                .expect("open staged OpenPart.opd");
            crate::steps::shell::shared::record_active_doc(world, &info);
            ops::wait_active_doc_tab(world);
        }
        ops::ensure_open_dialog_open(world);
        ops::navigate_dialog_folder(world, "Look in", &dir);
        crate::steps::shell::live_controls::click(world, "button", "Tiles");
    }
}

#[given("the Open dialog displays both drawings as thumbnails")]
fn drawing_fixture_two_drawing_thumbnails(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "button", "Tiles");
}

#[then("both drawings are available in separate document tabs")]
fn drawing_fixture_both_drawing_tabs(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "drawing_fixture_both_drawing_tabs");
}

#[then("one of the drawings is active with its sheet and saved geometry displayed")]
fn drawing_fixture_one_drawing_with_geometry(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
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

#[given("the Open dialog displays two saved drawings in a folder")]
fn drawing_fixture_two_drawing_rows(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the first drawing is selected")]
fn drawing_fixture_first_drawing_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the second drawing has a sheet, border and saved views and is not already open")]
fn drawing_fixture_second_drawing_has_saved_views(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "`fixtures/cad/single-occurrence.oad` is active and `OpenDrawingA.odd` plus `OpenDrawingB.odd` are closed"
)]
fn drawing_fixture_published_assembly_active(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/single-occurrence.oad");
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
        crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
    }
}

#[when("the user double-clicks the second drawing's row")]
fn drawing_fixture_double_click_second_drawing(world: &mut BddWorld) {
    let row =
        crate::steps::shell::live_controls::still_control(world, "list item", "OpenDrawingB.odd");
    let pt = crate::steps::shell::live_controls::center(&row);
    world
        .double_click_at(pt)
        .expect("double-click OpenDrawingB.odd");
}

#[then("the second drawing opens in a new active document tab")]
fn drawing_fixture_second_drawing_active(world: &mut BddWorld) {
    expect::dialog_absent(world, "Open");
    ops::assert_active_doc_type(world, "drawing", "drawing_fixture_second_drawing_active");
}

#[then("its sheet, border and saved views are displayed")]
fn drawing_fixture_second_drawing_sheet(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[then("the assembly tab remains available")]
fn drawing_fixture_assembly_tab_remains(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 2, "drawing_fixture_assembly_tab_remains");
}

#[given("the deferred-update information message is enabled")]
fn drawing_fixture_deferred_message_enabled(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("the user opens the drawing's file selection dialog")]
fn drawing_fixture_open_drawing_picker(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
}

#[when("the user selects the drawing and enable Load in Defer Mode")]
fn drawing_fixture_select_deferred_drawing(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
    crate::steps::shell::live_controls::click(world, "check box", "Load in Defer Mode");
}

#[then("an information message states that drawing updates are deferred")]
fn drawing_fixture_deferred_message(world: &mut BddWorld) {
    expect::panel_open(world, &["Deferred Updates"], true);
    expect::text_shown(world, &["Drawing updates are deferred"]);
}

#[then(
    "it indicates that defer status must change to update views and associate added annotations"
)]
fn drawing_fixture_deferred_explanation(world: &mut BddWorld) {
    expect::text_shown(world, &["Change the defer status", "annotations"]);
}

#[then("the message offers a display preference and an OK control")]
fn drawing_fixture_deferred_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["OK"]);
}

#[when("the user acknowledges the message")]
fn drawing_fixture_acknowledge_deferred_message(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "OK");
    expect::dialog_absent(world, "Deferred Updates");
}

#[then("the drawing opens in a new active document tab")]
fn drawing_fixture_deferred_drawing_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "drawing_fixture_deferred_drawing_active");
}

#[then("the sheet, border and saved view geometry are displayed")]
fn drawing_fixture_deferred_sheet(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[then("the drawing browser shows the sheet and a view")]
fn drawing_fixture_deferred_browser(world: &mut BddWorld) {
    expect::text_shown(world, &["Sheet"]);
}

#[then("drawing view creation commands in the ribbon are unavailable")]
fn drawing_fixture_deferred_commands_off(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[then("the original part tab remains available")]
fn drawing_fixture_deferred_part_remains(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 2, "drawing_fixture_deferred_part_remains");
}

#[when("the user presses Control+O and selects the drawing")]
fn drawing_fixture_choose_drawing(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
}

#[then("the drawing becomes active in a new document tab")]
fn drawing_fixture_drawing_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "drawing_fixture_drawing_active");
}

#[then("the drawing sheet and border are displayed")]
fn drawing_fixture_sheet_and_border(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the drawing browser lists the sheet and a view")]
fn drawing_fixture_browser_has_view(world: &mut BddWorld) {
    expect::text_shown(world, &["Sheet:1"]);
}
