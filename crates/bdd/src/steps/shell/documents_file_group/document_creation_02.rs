// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the details still identify the metric assembly template")]
fn chooser_details_still_metric_assembly(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.still_metric_assembly.41",
    );
}

#[then("a new empty assembly document becomes active")]
fn chooser_details_new_empty_assembly(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.new_empty_assembly.42",
    );
}

#[then("its browser displays representations, relationships and origin entries")]
fn chooser_details_its_assembly_browser(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.its_assembly_browser.43",
    );
}

#[given("an inch drawing template with a populated assembly layout preview is available")]
fn chooser_details_inch_drawing_available(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.inch_drawing_available.44",
    );
}

#[when("I select the inch drawing template")]
#[when("the user selects the inch drawing template")]
fn chooser_details_select_inch_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.select_inch_drawing.45",
    );
}

#[then("the chooser displays the template sheet and available layout previews")]
fn chooser_details_layout_previews(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.layout_previews.46",
    );
}

#[when("I select the populated assembly layout preview")]
#[when("the user selects the populated assembly layout preview")]
fn chooser_details_select_assembly_layout(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.select_assembly_layout.47",
    );
}

#[then("the template chooser closes")]
fn chooser_details_template_chooser_closed(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.template_chooser_closed.48",
    );
}

#[then("a component-selection dialog opens for a drawing view")]
fn chooser_details_component_dialog_open(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_dialog_open.49",
    );
}

#[then("the dialog displays a document name field and a browse control")]
fn chooser_details_component_controls(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_controls.50",
    );
}

#[when("I cancel component selection")]
#[when("the user cancels component selection")]
fn chooser_details_cancel_component(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.cancel_component.51",
    );
}

#[then("the component-selection dialog closes")]
fn chooser_details_component_closed(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_closed.52",
    );
}

#[then("the original part document remains active")]
fn chooser_details_original_part_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.original_part_active.53",
    );
}

#[then("no new drawing tab is displayed")]
fn chooser_details_no_drawing_tab(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.no_drawing_tab.54",
    );
}

#[given("a populated drawing layout is being created in the MCAD Software")]
fn chooser_details_layout_being_created(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.layout_being_created.55",
    );
}

#[given("the component-selection dialog displays a document name")]
#[given("the component-selection dialog displays an initial component")]
fn chooser_details_component_name_shown(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.component_name_shown.56",
    );
}

#[when("I choose Browse beside the document name")]
#[when("the user chooses Browse beside the document name")]
fn chooser_details_browse_component(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.browse_component.57",
    );
}

#[then("a file-selection dialog opens above component selection")]
fn chooser_details_file_dialog_above(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.file_dialog_above.58",
    );
}

#[when("I cancel the file-selection dialog")]
#[when("the user cancels the file-selection dialog")]
fn chooser_details_cancel_file_dialog(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.cancel_file_dialog.59",
    );
}

#[then("the component-selection dialog is displayed again")]
fn chooser_details_component_again(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_again.60",
    );
}

#[then("its previous document name remains displayed")]
fn chooser_details_component_name_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_name_remains.61",
    );
}

#[then("the original document remains active")]
fn chooser_details_original_document_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.original_document_active.62",
    );
}

#[given("a different part file that needs updating is available")]
fn chooser_details_different_part_file(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.different_part_file.63",
    );
}

#[when("I select the different part file and choose Open")]
#[when("the user selects the different part file and choose Open")]
fn chooser_details_select_different_file(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.select_different_file.64",
    );
}

#[then("the component-selection dialog displays the selected file name")]
fn chooser_details_component_shows_file(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_shows_file.65",
    );
}

#[then("it displays a file list, a file name field and Open and Cancel controls")]
fn chooser_details_component_file_chooser_controls(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.component_file_chooser_controls.66",
    );
}

#[then("the chooser closes and a new empty part becomes active")]
fn chooser_navigation_regressions_new_empty_part_after_chooser(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_navigation_regressions.new_empty_part_after_chooser.67",
    );
}

#[then("a new document tab is visible alongside the original part")]
#[then("a new document tab appears alongside the original part")]
fn chooser_navigation_regressions_both_part_tabs_visible(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_navigation_regressions.both_part_tabs_visible.68",
    );
}

#[when("the user closes the new unedited part")]
fn chooser_navigation_regressions_close_new_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_navigation_regressions.close_new_part.69",
    );
}

#[then("the original part becomes active")]
fn chooser_navigation_regressions_original_part_reactivated(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_navigation_regressions.original_part_reactivated.70",
    );
}

#[then("the Part group remains collapsed")]
fn chooser_navigation_regressions_part_group_stays_collapsed(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_navigation_regressions.part_group_stays_collapsed.71",
    );
}

#[then("Standard (mm) is shown as the selected template")]
fn chooser_navigation_regressions_part_selection_is_visible(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_navigation_regressions.part_selection_is_visible.72",
    );
}

#[given("the details pane identifies the selected Standard (mm) part template")]
fn gallery_folder_keyboard_metric_part_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_folder_keyboard.metric_part_selected.73",
    );
}

#[when("the user clicks the Metric folder in the folder tree")]
fn gallery_folder_keyboard_click_metric_folder(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_folder_keyboard.click_metric_folder.74",
    );
}

#[when("the user presses Up")]
fn gallery_folder_keyboard_press_folder_up(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_folder_keyboard.press_folder_up.75",
    );
}

#[when("the user clicks Metric in the folder tree and presses Up")]
fn gallery_folder_keyboard_highlight_english(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_folder_keyboard.highlight_english.76",
    );
}

#[then("English is highlighted in the tree")]
#[then("the English folder is highlighted in the tree")]
fn gallery_folder_keyboard_english_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_folder_keyboard.english_highlighted.77",
    );
}

#[then("the metric gallery and Standard (mm) details remain visible")]
fn gallery_folder_keyboard_metric_gallery_retained(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_folder_keyboard.metric_gallery_retained.78",
    );
}
