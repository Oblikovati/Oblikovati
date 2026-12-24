// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the details still identify the metric assembly template")]
fn chooser_details_still_metric_assembly(_world: &mut BddWorld) {
    expect::not_implemented("the details still identify the metric assembly template");
}

#[then("a new empty assembly document becomes active")]
fn chooser_details_new_empty_assembly(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "assembly", "chooser_details_new_empty_assembly");
}

#[then("its browser displays representations, relationships and origin entries")]
fn chooser_details_its_assembly_browser(_world: &mut BddWorld) {
    expect::not_implemented(
        "its browser displays representations, relationships and origin entries",
    );
}

#[given("an inch drawing template with a populated assembly layout preview is available")]
fn chooser_details_inch_drawing_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("I select the inch drawing template")]
#[when("the user selects the inch drawing template")]
fn chooser_details_select_inch_drawing(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("the chooser displays the template sheet and available layout previews")]
fn chooser_details_layout_previews(_world: &mut BddWorld) {
    expect::not_implemented(
        "the chooser displays the template sheet and available layout previews",
    );
}

#[when("I select the populated assembly layout preview")]
#[when("the user selects the populated assembly layout preview")]
fn chooser_details_select_assembly_layout(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[then("the template chooser closes")]
fn chooser_details_template_chooser_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Template", "chooser_details_template_chooser_closed");
}

#[then("a component-selection dialog opens for a drawing view")]
fn chooser_details_component_dialog_open(_world: &mut BddWorld) {
    expect::not_implemented("a component-selection dialog opens for a drawing view");
}

#[then("the dialog displays a document name field and a browse control")]
fn chooser_details_component_controls(_world: &mut BddWorld) {
    expect::not_implemented("the dialog displays a document name field and a browse control");
}

#[when("I cancel component selection")]
#[when("the user cancels component selection")]
fn chooser_details_cancel_component(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the component-selection dialog closes")]
fn chooser_details_component_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Component", "chooser_details_component_closed");
}

#[then("the original part document remains active")]
fn chooser_details_original_part_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "chooser_details_original_part_active");
}

#[then("no new drawing tab is displayed")]
fn chooser_details_no_drawing_tab(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Drawing", "chooser_details_no_drawing_tab");
}

#[given("a populated drawing layout is being created in the MCAD Software")]
fn chooser_details_layout_being_created(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the component-selection dialog displays a document name")]
#[given("the component-selection dialog displays an initial component")]
fn chooser_details_component_name_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I choose Browse beside the document name")]
#[when("the user chooses Browse beside the document name")]
fn chooser_details_browse_component(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[then("a file-selection dialog opens above component selection")]
fn chooser_details_file_dialog_above(_world: &mut BddWorld) {
    expect::not_implemented("a file-selection dialog opens above component selection");
}

#[when("I cancel the file-selection dialog")]
#[when("the user cancels the file-selection dialog")]
fn chooser_details_cancel_file_dialog(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the component-selection dialog is displayed again")]
fn chooser_details_component_again(_world: &mut BddWorld) {
    expect::not_implemented("the component-selection dialog is displayed again");
}

#[then("its previous document name remains displayed")]
fn chooser_details_component_name_remains(_world: &mut BddWorld) {
    expect::not_implemented("its previous document name remains displayed");
}

#[then("the original document remains active")]
fn chooser_details_original_document_active(_world: &mut BddWorld) {
    expect::not_implemented("the original document remains active");
}

#[given("a different part file that needs updating is available")]
fn chooser_details_different_part_file(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("I select the different part file and choose Open")]
#[when("the user selects the different part file and choose Open")]
fn chooser_details_select_different_file(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("the component-selection dialog displays the selected file name")]
fn chooser_details_component_shows_file(_world: &mut BddWorld) {
    expect::not_implemented("the component-selection dialog displays the selected file name");
}

#[then("it displays a file list, a file name field and Open and Cancel controls")]
fn chooser_details_component_file_chooser_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "it displays a file list, a file name field and Open and Cancel controls",
    );
}

#[then("the chooser closes and a new empty part becomes active")]
fn chooser_navigation_regressions_new_empty_part_after_chooser(world: &mut BddWorld) {
    ops::assert_active_doc_type(
        world,
        "part",
        "chooser_navigation_regressions_new_empty_part_after_chooser",
    );
}

#[then("a new document tab is visible alongside the original part")]
#[then("a new document tab appears alongside the original part")]
fn chooser_navigation_regressions_both_part_tabs_visible(world: &mut BddWorld) {
    ops::assert_tabs_present(
        world,
        1,
        "chooser_navigation_regressions_both_part_tabs_visible",
    );
}

#[when("the user closes the new unedited part")]
fn chooser_navigation_regressions_close_new_part(world: &mut BddWorld) {
    ops::close_active_document(world, true);
}

#[then("the original part becomes active")]
fn chooser_navigation_regressions_original_part_reactivated(world: &mut BddWorld) {
    ops::assert_active_doc_type(
        world,
        "part",
        "chooser_navigation_regressions_original_part_reactivated",
    );
}

#[then("the Part group remains collapsed")]
fn chooser_navigation_regressions_part_group_stays_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the Part group remains collapsed");
}

#[then("Standard (mm) is shown as the selected template")]
fn chooser_navigation_regressions_part_selection_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("Standard (mm) is shown as the selected template");
}

#[given("the details pane identifies the selected Standard (mm) part template")]
fn gallery_folder_keyboard_metric_part_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("the user clicks the Metric folder in the folder tree")]
fn gallery_folder_keyboard_click_metric_folder(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[when("the user presses Up")]
fn gallery_folder_keyboard_press_folder_up(world: &mut BddWorld) {
    ops::tap_key(world, "Up");
}

#[when("the user clicks Metric in the folder tree and presses Up")]
fn gallery_folder_keyboard_highlight_english(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[then("English is highlighted in the tree")]
#[then("the English folder is highlighted in the tree")]
fn gallery_folder_keyboard_english_highlighted(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the metric gallery and Standard (mm) details remain visible")]
fn gallery_folder_keyboard_metric_gallery_retained(_world: &mut BddWorld) {
    expect::not_implemented("the metric gallery and Standard (mm) details remain visible");
}
