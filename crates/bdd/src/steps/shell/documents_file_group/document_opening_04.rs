// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part name and preview are displayed")]
fn lists_name_and_preview(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.name_and_preview.120");
}

#[when("I open the file display menu")]
#[when("the user opens the file display menu")]
fn lists_open_display(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.open_display.121");
}

#[then("the menu offers extra large, large, medium and small icon sizes")]
fn lists_icon_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.icon_rows.122");
}

#[then("it offers List, Details, Tiles and Content views")]
fn lists_view_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.view_rows.123");
}

#[then("Details is indicated as the current view")]
fn lists_details_marked(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.details_marked.124");
}

#[when("I dismiss the menu without choosing another view")]
#[when("the user dismisses the menu without choosing another view")]
fn lists_dismiss_display(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.dismiss_display.125");
}

#[then("the file list remains in Details view")]
fn lists_stays_details(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.stays_details.126");
}

#[given("two saved drawings are already open in separate tabs in the MCAD Software")]
fn multi_reopen_two_open(world: &mut BddWorld) {
    step_op(world, "document_opening", "multi_reopen.two_open.127");
}

#[given("one of those drawings is active")]
fn multi_reopen_one_active(world: &mut BddWorld) {
    step_op(world, "document_opening", "multi_reopen.one_active.128");
}

#[given("the Open dialog displays their exact saved files")]
fn multi_reopen_dialog_shows_files(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "multi_reopen.dialog_shows_files.129",
    );
}

#[when("I select both drawings and choose Open")]
#[when("the user selects both drawings and chooses Open")]
fn multi_reopen_select_both_open(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "multi_reopen.select_both_open.130",
    );
}

#[then("both existing drawing tabs remain available")]
#[then("no duplicate tab is created for either drawing")]
fn multi_reopen_tabs_kept(world: &mut BddWorld) {
    step_check(world, "document_opening", "multi_reopen.tabs_kept.131");
}

#[then("one of those drawing tabs becomes active")]
fn multi_reopen_one_tab_active(world: &mut BddWorld) {
    step_check(world, "document_opening", "multi_reopen.one_tab_active.132");
}

#[given("a saved drawing is already open in a tab in the MCAD Software")]
fn multi_reopen_one_open(world: &mut BddWorld) {
    step_op(world, "document_opening", "multi_reopen.one_open.133");
}

#[given("a second saved drawing with available references is not open")]
fn multi_reopen_second_closed(world: &mut BddWorld) {
    step_op(world, "document_opening", "multi_reopen.second_closed.134");
}

#[given("the Open dialog displays the exact files for both drawings")]
fn multi_reopen_dialog_both_files(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "multi_reopen.dialog_both_files.135",
    );
}

#[then("the previously open drawing retains its existing tab without a duplicate")]
fn multi_reopen_no_duplicate(world: &mut BddWorld) {
    step_check(world, "document_opening", "multi_reopen.no_duplicate.136");
}

#[then("the second drawing opens in a new tab")]
fn multi_reopen_second_new_tab(world: &mut BddWorld) {
    step_check(world, "document_opening", "multi_reopen.second_new_tab.137");
}

#[then("the second drawing is active with its sheet displayed")]
fn multi_reopen_second_active(world: &mut BddWorld) {
    step_check(world, "document_opening", "multi_reopen.second_active.138");
}

#[given(
    "writable copies of `fixtures/cad/document-opening/OpenDrawingA.odd`, `OpenDrawingB.odd` and `OpenPart.opd` are staged in the same working folder"
)]
fn published_drawings_stage_drawings(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.stage_drawings.139",
    );
}

#[given("the user opens both staged drawings in separate tabs")]
fn published_drawings_open_both_staged(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.open_both_staged.140",
    );
}

#[given("the user opens only the staged OpenDrawingA.odd")]
fn published_drawings_open_only_first(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.open_only_first.141",
    );
}

#[given("`OpenDrawingA.odd` and `OpenDrawingB.odd` are open from their package paths")]
fn published_drawings_staged_tabs_open(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.staged_tabs_open.142",
    );
}

#[given("`OpenDrawingA.odd` is open and `OpenDrawingB.odd` is closed")]
fn published_drawings_staged_first_only(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.staged_first_only.143",
    );
}

#[given("`OpenDrawingA.odd` and `OpenDrawingB.odd` are visible in the same folder")]
fn published_drawings_staged_drawing_rows(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.staged_drawing_rows.144",
    );
}

#[given("`OpenDrawingB.odd` is selected in the Options pane")]
fn published_drawings_second_drawing_options(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.second_drawing_options.145",
    );
}

#[given(
    "the user opens and saves each drawing to establish its sheet preview, then closes the drawings"
)]
fn published_drawings_save_drawing_previews(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.save_drawing_previews.146",
    );
}

#[given("the folder contains `OpenPart.opd` and `OpenDrawingA.odd` with saved previews")]
fn published_drawings_staged_previews(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.staged_previews.147",
    );
}

#[given(
    "the user opens each drawing, inserts a base view referencing the staged OpenPart.opd, saves it and closes it"
)]
fn published_drawings_create_staged_base_views(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.create_staged_base_views.148",
    );
}

#[given("`OpenPart.opd` is the active part and `OpenDrawingA.odd` is closed")]
#[given("`OpenPart.opd` is active and the closed `OpenDrawingA.odd` drawing is available")]
fn published_drawings_staged_part_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_drawings.staged_part_active.149",
    );
}

#[given("Home is active with no model document open in the MCAD Software")]
fn published_entry_home_is_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.home_is_active.150",
    );
}

#[given("a saved document fixture is available")]
fn published_entry_saved_fixture_available(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.saved_fixture_available.151",
    );
}

#[given("`fixtures/cad/single-occurrence.oad` and its referenced native component are available")]
fn published_entry_assembly_with_component(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.assembly_with_component.152",
    );
}

#[when("the user opens the saved fixture through the Open dialog")]
fn published_entry_open_from_home(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.open_from_home.153",
    );
}

#[then("the fixture document becomes active in a document tab")]
fn published_entry_assembly_tab_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "published_entry.assembly_tab_active.154",
    );
}

#[then("its document workspace is displayed")]
fn published_entry_assembly_workspace(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "published_entry.assembly_workspace.155",
    );
}

#[then("Home remains available")]
fn published_entry_home_remains_available(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "published_entry.home_remains_available.156",
    );
}

#[given("a model document is active in the MCAD Software")]
fn published_entry_model_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.model_active.157",
    );
}

#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is the active document")]
fn published_entry_exact_part_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.exact_part_active.158",
    );
}

#[when("the user opens the Open dialog")]
fn published_entry_open_while_model_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.open_while_model_active.159",
    );
}

#[then("the same model document remains active")]
fn published_entry_original_model_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "published_entry.original_model_active.160",
    );
}
