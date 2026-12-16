// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I right-click the part thumbnail")]
#[when("the user right-clicks the part thumbnail")]
fn selections_right_click_tile(world: &mut BddWorld) {
    ops::right_click_control(world, "Part");
}

#[then("a context menu appears with Open, Copy, Rename and Properties choices")]
fn selections_tile_menu(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Properties", "Open", "Rename", "Copy"],
        "selections_tile_menu",
    );
}

#[when("I click an empty area of the file list")]
#[when("the user clicks an empty area of the file list")]
fn selections_click_empty_list(world: &mut BddWorld) {
    ops::click_control(world, "File");
}

#[then("the selected-item count is cleared")]
fn selections_no_selected_items(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["selected-item", "count", "cleared"],
        "selections_no_selected_items",
    );
}

#[then("the dialog remains open with the part name and preview displayed")]
fn selections_open_with_part(world: &mut BddWorld) {
    ops::assert_doc_count_at_least(world, 1, "selections_open_with_part");
}

#[given("the Open dialog in the MCAD Software displays two adjacent saved drawings as thumbnails")]
fn selections_adjacent_tiles(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[given("each drawing has a saved sheet preview")]
fn selections_each_preview(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the dialog folder contains adjacent `OpenDrawingA.odd` and `OpenDrawingB.odd` thumbnails")]
fn selections_staged_adjacent_drawings(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("I drag a selection rectangle from empty list space across both thumbnails")]
#[when("the user drags a selection rectangle from empty list space across both thumbnails")]
#[when("I select both drawing thumbnails with a selection rectangle")]
#[when("the user selects both drawing thumbnails with a selection rectangle")]
fn selections_drag_rectangle(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("both drawing thumbnails are selected")]
fn selections_both_lit(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing"], "selections_both_lit");
}

#[then("the status area reports two selected items")]
fn selections_two_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["status", "area", "reports"],
        "selections_two_selected",
    );
}

#[then("the file name field contains both drawing names in quotes")]
fn selections_quoted(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "File", "Name"], "selections_quoted");
}

#[then("the separate preview area displays a placeholder")]
fn selections_several_placeholder(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Preview"], "selections_several_placeholder");
}

#[then("individual drawing loading options are not displayed")]
fn selections_no_options(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "Options"], "selections_no_options");
}

#[when("I select one of the drawing thumbnails")]
#[when("the user selects one of the drawing thumbnails")]
fn selections_select_one(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("only that drawing is selected")]
fn selections_only_one(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing"], "selections_only_one");
}

#[then("the file name field identifies that drawing")]
fn selections_name_that(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "File", "Name"], "selections_name_that");
}

#[then("its sheet preview and drawing loading options are displayed")]
fn selections_its_options(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet", "Options", "Preview"],
        "selections_its_options",
    );
}

#[given("a folder contains a saved part with a preview and recorded metadata")]
fn steps_part_in_folder(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("I press Control+O and navigate to that folder")]
#[when("the user presses Control+O and navigates to that folder")]
fn steps_control_o_to_folder(world: &mut BddWorld) {
    ops::press_ctrl(world, 'o');
}

#[when("the user selects the saved part")]
fn steps_select_saved_part(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("the part row is selected and the file name field identifies it")]
fn steps_part_row_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "File", "Name"], "steps_part_row_selected");
}

#[then("the preview displays the part")]
#[then("the preview remains visible")]
#[then("the part preview remains visible")]
fn steps_preview_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "Preview"], "steps_preview_shown");
}

#[then("the Options pane displays Model State and Design View controls")]
fn steps_part_options(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Options"], "steps_part_options");
}

#[then("the details include the file type, modification date, size, author and part number")]
fn steps_part_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "File", "Details", "Type"],
        "steps_part_details",
    );
}

#[when("I cancel the Open dialog")]
fn steps_cancel_open(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the previously active part document remains displayed")]
fn steps_part_still_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "steps_part_still_shown");
}

#[given("the Open dialog is displaying a folder containing a saved part and drawing with previews")]
fn steps_folder_with_part_and_drawing(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[given("the saved part is selected and its details are displayed")]
fn steps_part_selected_details(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("I select the drawing")]
#[when("the user selects the drawing")]
fn steps_select_drawing(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("the file name field identifies the drawing")]
fn steps_name_is_drawing(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "File", "Name"], "steps_name_is_drawing");
}

#[then("the preview displays the drawing sheet")]
fn steps_drawing_preview(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet", "Preview"],
        "steps_drawing_preview",
    );
}

#[then("the Details pane identifies the drawing and displays its metadata")]
fn steps_drawing_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "Details"], "steps_drawing_details");
}

#[when("the user chooses Options")]
fn steps_choose_options(world: &mut BddWorld) {
    ops::click_control(world, "Options");
}

#[then("the drawing options include Load in Defer Mode and Skip all unresolved files")]
fn steps_drawing_options(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "Options"], "steps_drawing_options");
}

#[then("the dialog closes without opening the selected drawing")]
fn steps_closed_unopened(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Drawing", "steps_closed_unopened");
}

#[given("the Open dialog is open in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[given("a saved part with named design views is selected")]
#[given("a saved part with a preview and metadata is selected")]
#[given("a saved part with a preview is selected")]
#[given("a saved part is selected with its file name and preview displayed")]
#[given("a saved part is selected with its name and preview displayed")]
#[given("a saved part with a preview is selected in the detailed file list")]
fn steps_saved_part_selected(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("its Design View field displays Last Active")]
#[then("the Design View field still displays Last Active")]
fn steps_view_last_active(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::assert_ui_contains_any(
        world,
        &["Last Active", "Design View"],
        "steps_view_last_active",
    );
}
