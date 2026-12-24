// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the metric template gallery remains visible")]
fn gallery_folder_keyboard_metric_gallery_visible(_world: &mut BddWorld) {
    expect::not_implemented("the metric template gallery remains visible");
}

#[then("the details pane still identifies Standard (mm)")]
fn gallery_folder_keyboard_captured_standard_details(_world: &mut BddWorld) {
    expect::not_implemented("the details pane still identifies Standard (mm)");
}

#[when("the user clicks the highlighted English folder")]
fn gallery_folder_keyboard_activate_english(world: &mut BddWorld) {
    ops::click_control(world, "Folder");
}

#[then("the details pane still identifies Standard (mm) with millimeter units")]
fn gallery_folder_keyboard_metric_details_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the details pane still identifies Standard (mm) with millimeter units",
    );
}

#[given("the Part group contains Standard (in) and Sheet Metal (in)")]
fn gallery_secondary_inch_part_tiles(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("the user right-clicks the Standard (in) part template")]
fn gallery_secondary_secondary_standard(world: &mut BddWorld) {
    ops::right_click_control(world, "Part");
}

#[then("Standard (in) is selected and its details show inch units")]
fn gallery_secondary_standard_inch_details(_world: &mut BddWorld) {
    expect::not_implemented("Standard (in) is selected and its details show inch units");
}

#[then("no context menu is visible")]
fn gallery_secondary_no_secondary_menu(world: &mut BddWorld) {
    ops::assert_no_context_menu(world, "gallery_secondary_no_secondary_menu");
}

#[when("the user right-clicks the Sheet Metal (in) part template")]
fn gallery_secondary_secondary_sheet_metal(world: &mut BddWorld) {
    ops::right_click_control(world, "Part");
}

#[then("Sheet Metal (in) is selected and its details show inch units")]
#[then("Sheet Metal (in) remains selected and its details remain displayed")]
fn gallery_secondary_sheet_metal_inch_details(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[when("the user right-clicks empty space in the Part gallery")]
fn gallery_secondary_secondary_empty_gallery(world: &mut BddWorld) {
    ops::right_click_control(world, "Part");
}

#[then("the chooser closes and the original part remains active")]
fn gallery_secondary_original_part_after_chooser(world: &mut BddWorld) {
    ops::assert_active_doc_type(
        world,
        "part",
        "gallery_secondary_original_part_after_chooser",
    );
}

#[given("the new-document chooser shows the metric folder grouped by type using Medium icons")]
#[given("the template chooser shows the metric folder grouped by type using Medium icons")]
fn gallery_views_metric_medium_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the template chooser shows the metric folder grouped by type")]
#[given("the template chooser shows the metric folder and its grouped templates")]
fn gallery_views_metric_grouped_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the template chooser shows the English folder grouped by type using Medium icons")]
fn gallery_views_english_medium_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the metric template folder is selected")]
fn gallery_views_metric_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("a standard metric part template's details are displayed")]
fn gallery_views_part_details_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("templates are grouped by type")]
fn gallery_views_grouped_by_default(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("I clear Grouped by Type in the template display menu")]
#[when("I select Grouped by Type in the template display menu")]
#[when("the user clears Grouped by Type in the template display menu")]
#[when("the user selects Grouped by Type in the template display menu")]
fn gallery_views_change_grouping(world: &mut BddWorld) {
    ops::click_control(world, "Type");
}

#[then("the template gallery displays a flat collection without type group headings")]
fn gallery_views_flat_gallery(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Type Group", "gallery_views_flat_gallery");
}

#[then("the details pane continues to display the metric part template information")]
fn gallery_views_details_continue(_world: &mut BddWorld) {
    expect::not_implemented(
        "the details pane continues to display the metric part template information",
    );
}

#[then("the gallery displays part, assembly and drawing group headings")]
fn gallery_views_headings_back(_world: &mut BddWorld) {
    expect::not_implemented("the gallery displays part, assembly and drawing group headings");
}

#[when("I choose List in the template display menu")]
#[when("the user chooses List in the template display menu")]
fn gallery_views_choose_list_view(world: &mut BddWorld) {
    ops::click_control(world, "Template");
}

#[then("the gallery displays compact template entries under type headings")]
fn gallery_views_compact_entries(_world: &mut BddWorld) {
    expect::not_implemented("the gallery displays compact template entries under type headings");
}

#[when("I select the standard metric assembly template in the list")]
#[when("the user selects the standard metric assembly template in the list")]
fn gallery_views_select_assembly_in_list(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[then("the details pane identifies an assembly with millimeter units")]
#[then("the details pane continues to identify the metric assembly template")]
fn gallery_views_details_identify_assembly(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I choose Medium icons in the template display menu")]
#[when("the user chooses Medium icons in the template display menu")]
fn gallery_views_choose_medium_view(world: &mut BddWorld) {
    ops::click_control(world, "Template");
}

#[then("the gallery displays medium-sized template icons")]
fn gallery_views_medium_tiles(_world: &mut BddWorld) {
    expect::not_implemented("the gallery displays medium-sized template icons");
}

#[when("I choose Back in the chooser navigation bar")]
#[when("the user chooses Back in the chooser navigation bar")]
fn gallery_views_chooser_back(world: &mut BddWorld) {
    ops::click_control(world, "Back");
}

#[when("I choose Forward in the chooser navigation bar")]
#[when("the user chooses Forward in the chooser navigation bar")]
fn gallery_views_chooser_forward(world: &mut BddWorld) {
    ops::click_control(world, "Forward");
}

#[then("the English folder is selected")]
fn gallery_views_english_selected(_world: &mut BddWorld) {
    expect::not_implemented("the English folder is selected");
}

#[then("the metric folder is selected")]
fn gallery_views_metric_folder_selected(_world: &mut BddWorld) {
    expect::not_implemented("the metric folder is selected");
}

#[then("the gallery displays its inch templates")]
fn gallery_views_inch_gallery(_world: &mut BddWorld) {
    expect::not_implemented("the gallery displays its inch templates");
}

#[then("the gallery displays its metric templates")]
fn gallery_views_metric_gallery(_world: &mut BddWorld) {
    expect::not_implemented("the gallery displays its metric templates");
}

#[given("the metric folder and standard metric assembly template are selected")]
#[given("the standard metric assembly template details are displayed")]
fn gallery_views_assembly_details_shown(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("I reopen the new-document chooser during the same session")]
#[when("the user reopens the new-document chooser during the same session")]
fn gallery_views_reopen_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[then("the standard metric assembly template is selected")]
fn gallery_views_assembly_tile_selected(_world: &mut BddWorld) {
    expect::not_implemented("the standard metric assembly template is selected");
}

#[then("its details identify an assembly with millimeter units")]
fn gallery_views_its_assembly_details(_world: &mut BddWorld) {
    expect::not_implemented("its details identify an assembly with millimeter units");
}

#[given("the template root has no templates directly in it")]
fn gallery_views_root_has_no_templates(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}
