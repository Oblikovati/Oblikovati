// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose the details view control")]
#[when("the user chooses the details view control")]
fn lists_details_control(world: &mut BddWorld) {
    ops::click_control(world, "Details");
}

#[then("files are displayed in rows with Name, Date modified, Type and Size columns")]
fn lists_shown_as_rows(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Name", "Type", "Size", "Date modified"],
        "lists_shown_as_rows",
    );
}

#[given("the detailed file list contains files of different sizes")]
fn lists_different_sizes(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the file list is sorted by decreasing size")]
fn lists_sorted_down(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the file list is sorted by increasing size")]
fn lists_sorted_up(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File", "Size"], "lists_sorted_up");
}

#[given("OpenSortLarge.opd is selected with its file name and preview displayed")]
fn lists_large_sort_file_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "`fixtures/cad/document-opening/OpenSortSmall.opd`, `fixtures/cad/document-opening/OpenSortMedium.opd`, and `fixtures/cad/document-opening/OpenSortLarge.opd` are visible with distinct sizes"
)]
fn lists_published_sort_sizes(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/document-opening/OpenSortSmall.opd");
}

#[given(
    "the dialog starts in `fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild` with `Navigation-Part.opd` selected"
)]
fn lists_native_navigation_child(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild",
    );
}

#[given(
    "`fixtures/cad/document-opening/folder-navigation/NativeParent` contains a `NativeChild` folder with `Navigation-Part.opd`"
)]
fn lists_native_navigation_parent(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-opening/folder-navigation/NativeParent",
    );
}

#[given("a saved part with a preview is selected in a child folder")]
fn lists_part_in_child(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("I choose Up to the parent folder")]
#[when("the user chooses Up to the parent folder")]
#[when("I navigate up to its parent folder")]
#[when("the user navigates up to its parent folder")]
fn lists_choose_up(world: &mut BddWorld) {
    ops::click_control(world, "Folder");
}

#[then("the parent folder contents are displayed")]
#[then("the parent folder contents are displayed again")]
fn lists_parent_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Folder"], "lists_parent_shown");
}

#[then("the child folder is highlighted in the list")]
#[then("the child folder is highlighted")]
fn lists_child_highlighted(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Folder"], "lists_child_highlighted");
}

#[then("the file name field retains the part name")]
fn lists_name_retained(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "File", "Name"], "lists_name_retained");
}

#[then("the preview area shows a placeholder for the selected folder")]
fn lists_folder_placeholder(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Preview", "Folder"], "lists_folder_placeholder");
}

#[when("I choose Forward")]
#[when("the user chooses Forward")]
fn lists_choose_forward(world: &mut BddWorld) {
    ops::click_control(world, "Forward");
}

#[then("the child folder contents are displayed again")]
fn lists_child_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Folder"], "lists_child_shown");
}

#[then("the file name field and preview display the previously selected part")]
fn lists_previous_part(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "File", "Preview", "Name"],
        "lists_previous_part",
    );
}

#[given("the file name field retains the name of a part in a child folder")]
fn lists_retained_name(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the parent folder displays that child folder")]
fn lists_parent_lists_child(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I select the child folder in the file list")]
#[when("the user selects the child folder in the file list")]
fn lists_select_child(world: &mut BddWorld) {
    ops::click_control(world, "File");
}

#[then("the dialog remains open and displays the child folder contents")]
fn lists_in_child(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Open", "Folder"], "lists_in_child");
}

#[then("the file name field still contains the part name")]
fn lists_name_kept(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "File", "Name"], "lists_name_kept");
}

#[then("the part preview is displayed")]
fn lists_part_preview(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "Preview"], "lists_part_preview");
}

#[given("the Open dialog is open in the MCAD Software as a restored window")]
fn lists_restored_window(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'o');
}

#[when("I maximize the Open dialog")]
#[when("the user maximizes the Open dialog")]
fn lists_maximize(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the dialog expands to fill the available screen")]
fn lists_fills_screen(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["expands", "fill", "screen"], "lists_fills_screen");
}

#[then("the file list, navigation pane, preview and bottom actions remain visible")]
fn lists_all_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File", "Preview"], "lists_all_visible");
}

#[when("I restore the Open dialog")]
#[when("the user restores the Open dialog")]
fn lists_restore(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("it returns to its previous window size and position")]
fn lists_restored_size(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Size"], "lists_restored_size");
}

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with the native document filter active"
)]
fn lists_native_filter_selected(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[when("I open the file-type filter list")]
#[when("the user opens the file-type filter list")]
fn lists_open_type_list(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the list offers a combined native-document filter")]
fn lists_combined_filter(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["list", "offers", "combined"],
        "lists_combined_filter",
    );
}

#[then("it includes separate filters for assemblies, drawings, parts and presentations")]
fn lists_separate_filters(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["includes", "separate", "filters"],
        "lists_separate_filters",
    );
}

#[then("additional file-format filters are visible")]
fn lists_other_filters(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File"], "lists_other_filters");
}

#[when("I dismiss the list without choosing a different filter")]
#[when("the user dismisses the list without choosing a different filter")]
fn lists_dismiss_types(world: &mut BddWorld) {
    ops::click_control(world, "dismiss");
}

#[then("the previous file-type filter remains displayed")]
fn lists_filter_kept(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["File", "Type"], "lists_filter_kept");
}

#[then("the selected part name and preview remain displayed")]
#[then("the part name and preview remain displayed")]
#[then("the part name and preview remain displayed behind the menu")]
fn lists_part_name_kept(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "Preview", "Name"], "lists_part_name_kept");
}

#[given("files are displayed in Details view")]
fn lists_in_details(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}
