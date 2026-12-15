// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the metric template gallery remains visible")]
fn gallery_folder_keyboard_metric_gallery_visible(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_folder_keyboard.metric_gallery_visible.79",
    );
}

#[then("the details pane still identifies Standard (mm)")]
fn gallery_folder_keyboard_captured_standard_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_folder_keyboard.captured_standard_details.80",
    );
}

#[when("the user clicks the highlighted English folder")]
fn gallery_folder_keyboard_activate_english(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_folder_keyboard.activate_english.81",
    );
}

#[then("the details pane still identifies Standard (mm) with millimeter units")]
fn gallery_folder_keyboard_metric_details_retained(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_folder_keyboard.metric_details_retained.82",
    );
}

#[given("the Part group contains Standard (in) and Sheet Metal (in)")]
fn gallery_secondary_inch_part_tiles(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_secondary.inch_part_tiles.83",
    );
}

#[when("the user right-clicks the Standard (in) part template")]
fn gallery_secondary_secondary_standard(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_secondary.secondary_standard.84",
    );
}

#[then("Standard (in) is selected and its details show inch units")]
fn gallery_secondary_standard_inch_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_secondary.standard_inch_details.85",
    );
}

#[then("no context menu is visible")]
fn gallery_secondary_no_secondary_menu(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_secondary.no_secondary_menu.86",
    );
}

#[when("the user right-clicks the Sheet Metal (in) part template")]
fn gallery_secondary_secondary_sheet_metal(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_secondary.secondary_sheet_metal.87",
    );
}

#[then("Sheet Metal (in) is selected and its details show inch units")]
#[then("Sheet Metal (in) remains selected and its details remain displayed")]
fn gallery_secondary_sheet_metal_inch_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_secondary.sheet_metal_inch_details.88",
    );
}

#[when("the user right-clicks empty space in the Part gallery")]
fn gallery_secondary_secondary_empty_gallery(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_secondary.secondary_empty_gallery.89",
    );
}

#[then("the chooser closes and the original part remains active")]
fn gallery_secondary_original_part_after_chooser(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_secondary.original_part_after_chooser.90",
    );
}

#[given("the new-document chooser shows the metric folder grouped by type using Medium icons")]
#[given("the template chooser shows the metric folder grouped by type using Medium icons")]
fn gallery_views_metric_medium_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.metric_medium_chooser.91",
    );
}

#[given("the template chooser shows the metric folder grouped by type")]
#[given("the template chooser shows the metric folder and its grouped templates")]
fn gallery_views_metric_grouped_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.metric_grouped_chooser.92",
    );
}

#[given("the template chooser shows the English folder grouped by type using Medium icons")]
fn gallery_views_english_medium_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.english_medium_chooser.93",
    );
}

#[given("the metric template folder is selected")]
fn gallery_views_metric_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.metric_selected.94",
    );
}

#[given("a standard metric part template's details are displayed")]
fn gallery_views_part_details_shown(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.part_details_shown.95",
    );
}

#[given("templates are grouped by type")]
fn gallery_views_grouped_by_default(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.grouped_by_default.96",
    );
}

#[when("I clear Grouped by Type in the template display menu")]
#[when("I select Grouped by Type in the template display menu")]
#[when("the user clears Grouped by Type in the template display menu")]
#[when("the user selects Grouped by Type in the template display menu")]
fn gallery_views_change_grouping(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.change_grouping.97",
    );
}

#[then("the template gallery displays a flat collection without type group headings")]
fn gallery_views_flat_gallery(world: &mut BddWorld) {
    step_check(world, "document_creation", "gallery_views.flat_gallery.98");
}

#[then("the details pane continues to display the metric part template information")]
fn gallery_views_details_continue(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.details_continue.99",
    );
}

#[then("the gallery displays part, assembly and drawing group headings")]
fn gallery_views_headings_back(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.headings_back.100",
    );
}

#[when("I choose List in the template display menu")]
#[when("the user chooses List in the template display menu")]
fn gallery_views_choose_list_view(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.choose_list_view.101",
    );
}

#[then("the gallery displays compact template entries under type headings")]
fn gallery_views_compact_entries(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.compact_entries.102",
    );
}

#[when("I select the standard metric assembly template in the list")]
#[when("the user selects the standard metric assembly template in the list")]
fn gallery_views_select_assembly_in_list(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.select_assembly_in_list.103",
    );
}

#[then("the details pane identifies an assembly with millimeter units")]
#[then("the details pane continues to identify the metric assembly template")]
fn gallery_views_details_identify_assembly(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.details_identify_assembly.104",
    );
}

#[when("I choose Medium icons in the template display menu")]
#[when("the user chooses Medium icons in the template display menu")]
fn gallery_views_choose_medium_view(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.choose_medium_view.105",
    );
}

#[then("the gallery displays medium-sized template icons")]
fn gallery_views_medium_tiles(world: &mut BddWorld) {
    step_check(world, "document_creation", "gallery_views.medium_tiles.106");
}

#[when("I choose Back in the chooser navigation bar")]
#[when("the user chooses Back in the chooser navigation bar")]
fn gallery_views_chooser_back(world: &mut BddWorld) {
    step_op(world, "document_creation", "gallery_views.chooser_back.107");
}

#[when("I choose Forward in the chooser navigation bar")]
#[when("the user chooses Forward in the chooser navigation bar")]
fn gallery_views_chooser_forward(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.chooser_forward.108",
    );
}

#[then("the English folder is selected")]
fn gallery_views_english_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.english_selected.109",
    );
}

#[then("the metric folder is selected")]
fn gallery_views_metric_folder_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.metric_folder_selected.110",
    );
}

#[then("the gallery displays its inch templates")]
fn gallery_views_inch_gallery(world: &mut BddWorld) {
    step_check(world, "document_creation", "gallery_views.inch_gallery.111");
}

#[then("the gallery displays its metric templates")]
fn gallery_views_metric_gallery(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.metric_gallery.112",
    );
}

#[given("the metric folder and standard metric assembly template are selected")]
#[given("the standard metric assembly template details are displayed")]
fn gallery_views_assembly_details_shown(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.assembly_details_shown.113",
    );
}

#[when("I reopen the new-document chooser during the same session")]
#[when("the user reopens the new-document chooser during the same session")]
fn gallery_views_reopen_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.reopen_chooser.114",
    );
}

#[then("the standard metric assembly template is selected")]
fn gallery_views_assembly_tile_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.assembly_tile_selected.115",
    );
}

#[then("its details identify an assembly with millimeter units")]
fn gallery_views_its_assembly_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.its_assembly_details.116",
    );
}

#[given("the template root has no templates directly in it")]
fn gallery_views_root_has_no_templates(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.root_has_no_templates.117",
    );
}
