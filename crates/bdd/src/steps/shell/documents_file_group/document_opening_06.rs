// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I right-click the part thumbnail")]
#[when("the user right-clicks the part thumbnail")]
fn selections_right_click_tile(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.right_click_tile.198");
}

#[then("a context menu appears with Open, Copy, Rename and Properties choices")]
fn selections_tile_menu(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.tile_menu.199");
}

#[when("I click an empty area of the file list")]
#[when("the user clicks an empty area of the file list")]
fn selections_click_empty_list(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.click_empty_list.200");
}

#[then("the selected-item count is cleared")]
fn selections_no_selected_items(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "selections.no_selected_items.201",
    );
}

#[then("the dialog remains open with the part name and preview displayed")]
fn selections_open_with_part(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.open_with_part.202");
}

#[given("the Open dialog in the MCAD Software displays two adjacent saved drawings as thumbnails")]
fn selections_adjacent_tiles(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.adjacent_tiles.203");
}

#[given("each drawing has a saved sheet preview")]
fn selections_each_preview(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.each_preview.204");
}

#[given("the dialog folder contains adjacent `OpenDrawingA.odd` and `OpenDrawingB.odd` thumbnails")]
fn selections_staged_adjacent_drawings(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.staged_adjacent_drawings.205",
    );
}

#[when("I drag a selection rectangle from empty list space across both thumbnails")]
#[when("the user drags a selection rectangle from empty list space across both thumbnails")]
#[when("I select both drawing thumbnails with a selection rectangle")]
#[when("the user selects both drawing thumbnails with a selection rectangle")]
fn selections_drag_rectangle(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.drag_rectangle.206");
}

#[then("both drawing thumbnails are selected")]
fn selections_both_lit(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.both_lit.207");
}

#[then("the status area reports two selected items")]
fn selections_two_selected(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.two_selected.208");
}

#[then("the file name field contains both drawing names in quotes")]
fn selections_quoted(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.quoted.209");
}

#[then("the separate preview area displays a placeholder")]
fn selections_several_placeholder(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "selections.several_placeholder.210",
    );
}

#[then("individual drawing loading options are not displayed")]
fn selections_no_options(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.no_options.211");
}

#[when("I select one of the drawing thumbnails")]
#[when("the user selects one of the drawing thumbnails")]
fn selections_select_one(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.select_one.212");
}

#[then("only that drawing is selected")]
fn selections_only_one(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.only_one.213");
}

#[then("the file name field identifies that drawing")]
fn selections_name_that(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.name_that.214");
}

#[then("its sheet preview and drawing loading options are displayed")]
fn selections_its_options(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.its_options.215");
}

#[given("a folder contains a saved part with a preview and recorded metadata")]
fn steps_part_in_folder(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.part_in_folder.216");
}

#[when("I press Control+O and navigate to that folder")]
#[when("the user presses Control+O and navigates to that folder")]
fn steps_control_o_to_folder(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.control_o_to_folder.217");
}

#[when("the user selects the saved part")]
fn steps_select_saved_part(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.select_saved_part.218");
}

#[then("the part row is selected and the file name field identifies it")]
fn steps_part_row_selected(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.part_row_selected.219");
}

#[then("the preview displays the part")]
#[then("the preview remains visible")]
#[then("the part preview remains visible")]
fn steps_preview_shown(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.preview_shown.220");
}

#[then("the Options pane displays Model State and Design View controls")]
fn steps_part_options(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.part_options.221");
}

#[then("the details include the file type, modification date, size, author and part number")]
fn steps_part_details(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.part_details.222");
}

#[when("I cancel the Open dialog")]
#[when("the user cancels the Open dialog")]
fn steps_cancel_open(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.cancel_open.223");
}

#[then("the previously active part document remains displayed")]
fn steps_part_still_shown(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.part_still_shown.224");
}

#[given("the Open dialog is displaying a folder containing a saved part and drawing with previews")]
fn steps_folder_with_part_and_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "steps.folder_with_part_and_drawing.225",
    );
}

#[given("the saved part is selected and its details are displayed")]
fn steps_part_selected_details(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.part_selected_details.226");
}

#[when("I select the drawing")]
#[when("the user selects the drawing")]
fn steps_select_drawing(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.select_drawing.227");
}

#[then("the file name field identifies the drawing")]
fn steps_name_is_drawing(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.name_is_drawing.228");
}

#[then("the preview displays the drawing sheet")]
fn steps_drawing_preview(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.drawing_preview.229");
}

#[then("the Details pane identifies the drawing and displays its metadata")]
fn steps_drawing_details(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.drawing_details.230");
}

#[when("I choose Options")]
#[when("the user chooses Options")]
fn steps_choose_options(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.choose_options.231");
}

#[then("the drawing options include Load in Defer Mode and Skip all unresolved files")]
fn steps_drawing_options(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.drawing_options.232");
}

#[then("the dialog closes without opening the selected drawing")]
fn steps_closed_unopened(world: &mut BddWorld) {
    step_check(world, "document_opening", "steps.closed_unopened.233");
}

#[given("the Open dialog is open in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.dialog_open.234");
}

#[given("a saved part with named design views is selected")]
#[given("a saved part with a preview and metadata is selected")]
#[given("a saved part with a preview is selected")]
#[given("a saved part is selected with its file name and preview displayed")]
#[given("a saved part is selected with its name and preview displayed")]
#[given("a saved part with a preview is selected in the detailed file list")]
fn steps_saved_part_selected(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.saved_part_selected.235");
}

#[given("its Design View field displays Last Active")]
#[then("the Design View field still displays Last Active")]
fn steps_view_last_active(world: &mut BddWorld) {
    step_op(world, "document_opening", "steps.view_last_active.236");
}
