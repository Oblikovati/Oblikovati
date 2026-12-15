// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose the details view control")]
#[when("the user chooses the details view control")]
fn lists_details_control(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.details_control.81");
}

#[then("files are displayed in rows with Name, Date modified, Type and Size columns")]
fn lists_shown_as_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.shown_as_rows.82");
}

#[given("the detailed file list contains files of different sizes")]
fn lists_different_sizes(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.different_sizes.83");
}

#[given("the file list is sorted by decreasing size")]
fn lists_sorted_down(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.sorted_down.84");
}

#[then("the file list is sorted by increasing size")]
fn lists_sorted_up(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.sorted_up.85");
}

#[given("OpenSortLarge.opd is selected with its file name and preview displayed")]
fn lists_large_sort_file_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "lists.large_sort_file_selected.86",
    );
}

#[given(
    "`fixtures/cad/document-opening/OpenSortSmall.opd`, `fixtures/cad/document-opening/OpenSortMedium.opd`, and `fixtures/cad/document-opening/OpenSortLarge.opd` are visible with distinct sizes"
)]
fn lists_published_sort_sizes(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.published_sort_sizes.87");
}

#[given(
    "the dialog starts in `fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild` with `Navigation-Part.opd` selected"
)]
fn lists_native_navigation_child(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "lists.native_navigation_child.88",
    );
}

#[given(
    "`fixtures/cad/document-opening/folder-navigation/NativeParent` contains a `NativeChild` folder with `Navigation-Part.opd`"
)]
fn lists_native_navigation_parent(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "lists.native_navigation_parent.89",
    );
}

#[given("a saved part with a preview is selected in a child folder")]
fn lists_part_in_child(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.part_in_child.90");
}

#[when("I choose Up to the parent folder")]
#[when("the user chooses Up to the parent folder")]
#[when("I navigate up to its parent folder")]
#[when("the user navigates up to its parent folder")]
fn lists_choose_up(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.choose_up.91");
}

#[then("the parent folder contents are displayed")]
#[then("the parent folder contents are displayed again")]
fn lists_parent_shown(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.parent_shown.92");
}

#[then("the child folder is highlighted in the list")]
#[then("the child folder is highlighted")]
fn lists_child_highlighted(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.child_highlighted.93");
}

#[then("the file name field retains the part name")]
fn lists_name_retained(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.name_retained.94");
}

#[then("the preview area shows a placeholder for the selected folder")]
fn lists_folder_placeholder(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.folder_placeholder.95");
}

#[when("I choose Forward")]
#[when("the user chooses Forward")]
fn lists_choose_forward(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.choose_forward.96");
}

#[then("the child folder contents are displayed again")]
fn lists_child_shown(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.child_shown.97");
}

#[then("the file name field and preview display the previously selected part")]
fn lists_previous_part(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.previous_part.98");
}

#[given("the file name field retains the name of a part in a child folder")]
fn lists_retained_name(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.retained_name.99");
}

#[given("the parent folder displays that child folder")]
fn lists_parent_lists_child(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.parent_lists_child.100");
}

#[when("I select the child folder in the file list")]
#[when("the user selects the child folder in the file list")]
fn lists_select_child(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.select_child.101");
}

#[then("the dialog remains open and displays the child folder contents")]
fn lists_in_child(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.in_child.102");
}

#[then("the file name field still contains the part name")]
fn lists_name_kept(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.name_kept.103");
}

#[then("the part preview is displayed")]
fn lists_part_preview(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.part_preview.104");
}

#[given("the Open dialog is open in the MCAD Software as a restored window")]
fn lists_restored_window(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.restored_window.105");
}

#[when("I maximize the Open dialog")]
#[when("the user maximizes the Open dialog")]
fn lists_maximize(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.maximize.106");
}

#[then("the dialog expands to fill the available screen")]
fn lists_fills_screen(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.fills_screen.107");
}

#[then("the file list, navigation pane, preview and bottom actions remain visible")]
fn lists_all_visible(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.all_visible.108");
}

#[when("I restore the Open dialog")]
#[when("the user restores the Open dialog")]
fn lists_restore(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.restore.109");
}

#[then("it returns to its previous window size and position")]
fn lists_restored_size(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.restored_size.110");
}

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with the native document filter active"
)]
fn lists_native_filter_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "lists.native_filter_selected.111",
    );
}

#[when("I open the file-type filter list")]
#[when("the user opens the file-type filter list")]
fn lists_open_type_list(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.open_type_list.112");
}

#[then("the list offers a combined native-document filter")]
fn lists_combined_filter(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.combined_filter.113");
}

#[then("it includes separate filters for assemblies, drawings, parts and presentations")]
fn lists_separate_filters(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.separate_filters.114");
}

#[then("additional file-format filters are visible")]
fn lists_other_filters(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.other_filters.115");
}

#[when("I dismiss the list without choosing a different filter")]
#[when("the user dismisses the list without choosing a different filter")]
fn lists_dismiss_types(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.dismiss_types.116");
}

#[then("the previous file-type filter remains displayed")]
fn lists_filter_kept(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.filter_kept.117");
}

#[then("the selected part name and preview remain displayed")]
#[then("the part name and preview remain displayed")]
#[then("the part name and preview remain displayed behind the menu")]
fn lists_part_name_kept(world: &mut BddWorld) {
    step_check(world, "document_opening", "lists.part_name_kept.118");
}

#[given("files are displayed in Details view")]
fn lists_in_details(world: &mut BddWorld) {
    step_op(world, "document_opening", "lists.in_details.119");
}
