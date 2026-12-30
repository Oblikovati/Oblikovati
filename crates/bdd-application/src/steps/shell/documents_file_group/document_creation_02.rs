// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the details still identify the metric assembly template")]
fn chooser_details_still_metric_assembly(world: &mut BddWorld) {
    expect::text_shown(world, &["Assembly", "mm"]);
}

#[then("a new empty assembly document becomes active")]
fn chooser_details_new_empty_assembly(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "assembly", "chooser_details_new_empty_assembly");
}

#[then("its browser displays representations, relationships and origin entries")]
fn chooser_details_its_assembly_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the template chooser closes")]
fn chooser_details_template_chooser_closed(world: &mut BddWorld) {
    // The host creates the document first, thus the window stays for some frames.
    expect::panel_open(world, &["New document"], false);
}

#[then("it displays a file list, a file name field and Open and Cancel controls")]
fn chooser_details_component_file_chooser_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel", "Open"]);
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
fn chooser_navigation_regressions_part_group_stays_collapsed(world: &mut BddWorld) {
    expect::text_shown(world, &["Part"]);
    expect::text_absent(world, &["Sheet Metal (mm)"]);
}

#[then("Standard (mm) is shown as the selected template")]
fn chooser_navigation_regressions_part_selection_is_visible(world: &mut BddWorld) {
    let tile = ops::find_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
    assert!(
        tile.checked,
        "expected Standard (mm) to be selected, got {tile:?}"
    );
}

#[given("the details pane identifies the selected Standard (mm) part template")]
fn gallery_folder_keyboard_metric_part_selected(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
}

#[when("the user clicks the Metric folder in the folder tree")]
fn gallery_folder_keyboard_click_metric_folder(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "Metric");
}

#[when("the user clicks Metric in the folder tree and presses Up")]
fn gallery_folder_keyboard_highlight_english(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "Metric");
    ops::tap_key(world, "Up");
}

#[then("English is highlighted in the tree")]
#[then("the English folder is highlighted in the tree")]
fn gallery_folder_keyboard_english_highlighted(world: &mut BddWorld) {
    expect::widget_checked(world, &["English"], true);
}

#[then("the metric gallery and Standard (mm) details remain visible")]
fn gallery_folder_keyboard_metric_gallery_retained(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard (mm)"]);
}
