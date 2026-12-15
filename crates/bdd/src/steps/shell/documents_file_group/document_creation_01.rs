// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-native-candidate.opj` as its active project"
)]
fn basic_catalog_load_basic_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "basic_catalog.load_basic_project.1",
    );
}

#[given(
    "its Metric catalog contains the native standard part, assembly, drawing, sheet-metal and presentation templates"
)]
fn basic_catalog_verify_basic_catalog(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "basic_catalog.verify_basic_catalog.2",
    );
}

#[given("the native catalog contains metric and inch templates in their respective folders")]
fn basic_catalog_verify_catalog_folders(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "basic_catalog.verify_catalog_folders.3",
    );
}

#[given("the catalog root has no direct template files")]
fn basic_catalog_catalog_root_is_empty(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "basic_catalog.catalog_root_is_empty.4",
    );
}

#[given("`fixtures/cad/workspace-layout-native.opd` is open and active in the MCAD Software")]
fn basic_catalog_open_starting_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "basic_catalog.open_starting_part.5",
    );
}

#[given("the new-document template chooser shows the metric folder in grouped Details view")]
fn captured_catalog_metric_details_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "captured_catalog.metric_details_chooser.6",
    );
}

#[given("the previously selected standard inch part is displayed in the details pane")]
fn captured_catalog_selected_captured_inch(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "captured_catalog.selected_captured_inch.7",
    );
}

#[given("the gallery is at its leftmost horizontal position")]
fn captured_catalog_captured_gallery_view(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "captured_catalog.captured_gallery_view.8",
    );
}

#[given("Standard (mm) is selected in the expanded Part group")]
fn captured_catalog_captured_collapsed_selection(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "captured_catalog.captured_collapsed_selection.9",
    );
}

#[then("the previously selected template details remain displayed")]
#[then("the selected template details remain displayed")]
fn chooser_details_previous_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.previous_details.10",
    );
}

#[given("the gallery is grouped by template type and displayed in Details view")]
#[given("the metric gallery is grouped by template type in Details view")]
fn chooser_details_details_view_grouped(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.details_view_grouped.11",
    );
}

#[given("the standard metric part template details are displayed")]
fn chooser_details_metric_part_details_shown(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.metric_part_details_shown.12",
    );
}

#[when("I click the Size column header")]
#[when("the user clicks the Size column header")]
#[when("I click the Size column header again")]
fn chooser_details_click_size(world: &mut BddWorld) {
    step_op(world, "document_creation", "chooser_details.click_size.13");
}

#[given("the Size column is not the active sort column")]
fn chooser_details_size_not_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.size_not_active.14",
    );
}

#[then("the visible part templates are ordered by increasing file size")]
fn chooser_details_ordered_increasing(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.ordered_increasing.15",
    );
}

#[given("Size is the active sort with visible part templates ordered by increasing file size")]
fn chooser_details_sorted_ascending(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.sorted_ascending.16",
    );
}

#[then("the visible part templates are ordered by decreasing file size")]
fn chooser_details_ordered_decreasing(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.ordered_decreasing.17",
    );
}

#[then("the standard metric part template details remain displayed")]
#[then("the details pane still identifies Standard (mm) as a millimeter part template")]
fn chooser_details_part_details_remain(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.part_details_remain.18",
    );
}

#[then("the gallery remains grouped by template type")]
fn chooser_details_still_grouped(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.still_grouped.19",
    );
}

#[given("the visible part templates are sorted by decreasing file size")]
fn chooser_details_sorted_decreasing(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.sorted_decreasing.20",
    );
}

#[when("I reopen the chooser in the same session")]
#[when("the user reopens the chooser in the same session")]
#[when("the user reopens the template chooser in the same session")]
fn chooser_details_reopen_same_session(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.reopen_same_session.21",
    );
}

#[then("the metric template folder and medium icon view are displayed")]
fn chooser_details_metric_medium(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.metric_medium.22",
    );
}

#[when("I choose Details in the template display menu")]
#[when("the user chooses Details in the template display menu")]
fn chooser_details_choose_details_view(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.choose_details_view.23",
    );
}

#[then("the Size column indicates descending order")]
fn chooser_details_size_descending(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.size_descending.24",
    );
}

#[given("the standard metric part template is selected")]
fn chooser_details_metric_part_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.metric_part_selected.25",
    );
}

#[given("the template root contains no direct template entries")]
fn chooser_details_root_empty(world: &mut BddWorld) {
    step_op(world, "document_creation", "chooser_details.root_empty.26");
}

#[when("I choose Home in the template chooser")]
#[when("the user chooses Home in the template chooser")]
fn chooser_details_home_in_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.home_in_chooser.27",
    );
}

#[then("the root is selected and its template groups are empty")]
fn chooser_details_root_groups_empty(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.root_groups_empty.28",
    );
}

#[given("no template is selected")]
fn chooser_details_none_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.none_selected.29",
    );
}

#[given(
    "the user opens the new-document template chooser for the first time in this fresh session"
)]
fn chooser_details_open_chooser_first_time(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.open_chooser_first_time.30",
    );
}

#[given("the user chooses Home before selecting any template")]
fn chooser_details_go_home_before_selection(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.go_home_before_selection.31",
    );
}

#[given("the selected template root has no direct template entries")]
fn chooser_details_root_selected_no_entries(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.root_selected_no_entries.32",
    );
}

#[given("Create is disabled")]
#[then("Create is disabled")]
#[then("Create remains disabled")]
fn chooser_details_create_disabled(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.create_disabled.33",
    );
}

#[then("template tiles are displayed")]
fn chooser_details_tiles_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.tiles_displayed.34",
    );
}

#[then("its assembly details are displayed")]
fn chooser_details_assembly_details_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.assembly_details_displayed.35",
    );
}

#[then("Create is enabled")]
#[then("Create remains enabled")]
fn chooser_details_create_enabled(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.create_enabled.36",
    );
}

#[then("the details pane identifies Standard (mm) and Create is enabled")]
fn chooser_details_can_create_retained_part(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.can_create_retained_part.37",
    );
}

#[given("the standard metric assembly template is selected")]
fn chooser_details_assembly_chosen(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.assembly_chosen.38",
    );
}

#[when("I select the English template folder without selecting another template")]
#[when("the user selects the English template folder without selecting another template")]
fn chooser_details_english_only(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "chooser_details.english_only.39",
    );
}

#[then("the gallery displays the English folder templates")]
fn chooser_details_english_folder_gallery(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "chooser_details.english_folder_gallery.40",
    );
}
