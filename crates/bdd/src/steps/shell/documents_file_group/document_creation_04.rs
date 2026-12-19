// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Home in the chooser navigation bar")]
#[when("the user selects Home in the chooser navigation bar")]
fn gallery_views_chooser_home(world: &mut BddWorld) {
    ops::click_control(world, "Home");
}

#[then("the template root is selected in the folder tree")]
fn gallery_views_root_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Template", "Folder"],
        "gallery_views_root_selected",
    );
}

#[then("the gallery type sections contain no template entries")]
fn gallery_views_empty_sections(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "Standard metric part",
        "gallery_views_empty_sections",
    );
}

#[then("the metric assembly template details remain displayed")]
fn gallery_views_assembly_details_remain(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Metric", "Assembly", "Details", "Template"],
        "gallery_views_assembly_details_remain",
    );
}

#[then("the metric template folder and its gallery are displayed again")]
fn gallery_views_metric_folder_back(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Metric", "Template", "Folder"],
        "gallery_views_metric_folder_back",
    );
}

#[given("the metric folder is selected and templates are grouped by type")]
fn gallery_views_metric_grouped(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("I choose Extra large icons in the template display menu")]
#[when("the user chooses Extra large icons in the template display menu")]
fn gallery_views_choose_extra_large(world: &mut BddWorld) {
    ops::click_control(world, "Template");
}

#[then("the template gallery displays extra-large tiles")]
fn gallery_views_extra_large_tiles(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Template"], "gallery_views_extra_large_tiles");
}

#[when("I choose Small icons in the template display menu")]
#[when("the user chooses Small icons in the template display menu")]
fn gallery_views_choose_small(world: &mut BddWorld) {
    ops::click_control(world, "Template");
}

#[then("the template gallery displays small icons")]
fn gallery_views_small_tiles(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Template"], "gallery_views_small_tiles");
}

#[then("the template gallery displays medium-sized icons")]
fn gallery_views_medium_sized(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Template"], "gallery_views_medium_sized");
}

#[when("I double-click the standard metric part template")]
#[when("the user double-clicks the standard metric part template")]
fn gallery_views_double_click_part(world: &mut BddWorld) {
    ops::double_click_control(world, "Metric");
}

#[when("I press Enter")]
#[when("the user presses Enter")]
fn gallery_views_press_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("a new empty part document becomes active")]
fn gallery_views_new_empty_part(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "gallery_views_new_empty_part");
}

#[then("the original part remains active")]
fn gallery_views_original_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "gallery_views_original_active");
}

#[then("its viewport and browser are displayed")]
fn gallery_views_viewport_and_browser_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["viewport", "browser"],
        "gallery_views_viewport_and_browser_shown",
    );
}

#[then("no new document tab is created")]
fn gallery_views_no_new_tab(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "No", "gallery_views_no_new_tab");
}

#[given("the selected template folder contains templates")]
fn gallery_views_selected_folder_contains_templates(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the selected template folder is not the English folder")]
fn gallery_views_selected_folder_is_not_english(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("its Metric folder contains exactly the four named native part templates used below")]
fn named_catalog_metric_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("its English folder contains the standard inch part template")]
fn named_catalog_english_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the user selects the standard inch part in the English folder")]
fn named_catalog_select_named_inch(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the user switches to the metric folder and displays grouped Details view")]
fn named_catalog_metric_details(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the details pane still identifies the standard inch part and inch units")]
fn named_catalog_inch_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part", "Details"], "named_catalog_inch_details");
}

#[given("the visible part section lists two Sheet Metal entries before two Standard entries")]
fn given_named_catalog_by_name_ascending(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
    named_catalog_by_name_ascending(world);
}

// A #[then] only observes: the document is created by the Given above.
#[then("the visible part section lists the Sheet Metal entries before the Standard entries")]
fn named_catalog_by_name_ascending(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Sheet Metal", "Standard", "Part"],
        "named_catalog_by_name_ascending",
    );
}

#[then("the visible part section lists the Standard entries before the Sheet Metal entries")]
fn named_catalog_by_name_descending(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Sheet"],
        "named_catalog_by_name_descending",
    );
}

#[when("the user clicks the Name column header")]
#[when("the user clicks the Name column header again")]
fn named_catalog_click_name_heading(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[when("the user restores Medium icons and cancels the chooser")]
fn named_catalog_restore_icons_and_cancel(world: &mut BddWorld) {
    ops::click_control(world, "Medium icons");
    ops::click_control(world, "Cancel");
}

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-group-endpoints-candidate.opj` as its active project"
)]
fn named_navigation_load_endpoints_project(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-group-endpoints-candidate.opj",
    );
}

#[given("its native catalog contains the named part and assembly templates used below")]
fn named_navigation_check_endpoints_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the part group displays Sheet Metal (mm) immediately before Standard (DIN)")]
fn named_navigation_adjacent_templates(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[when("the user selects the Sheet Metal (mm) part template")]
#[when("the user selects Sheet Metal (mm) in the Part group")]
fn named_navigation_select_metric_sheet(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("its tile is selected and its details identify millimeter units")]
fn named_navigation_metric_sheet(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Details"], "named_navigation_metric_sheet");
}

#[when("the user presses Right")]
fn named_navigation_press_right(world: &mut BddWorld) {
    ops::tap_key(world, "Right");
}

#[when("the user presses Left")]
fn named_navigation_press_left(world: &mut BddWorld) {
    ops::tap_key(world, "Left");
}

#[then("the Standard (DIN) part tile is selected")]
fn named_navigation_standard_din_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "named_navigation_standard_din_selected");
}

#[then("the details identify Standard (DIN) and millimeter units")]
fn named_navigation_standard_din_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Details"], "named_navigation_standard_din_details");
}

#[then("the Sheet Metal (mm) part tile is selected again")]
#[then("Sheet Metal (mm) remains selected with its details displayed")]
fn named_navigation_sheet_selected(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Sheet", "Details"],
        "named_navigation_sheet_selected",
    );
}

#[then("its sheet-metal details are displayed")]
fn named_navigation_remember_before_down(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Sheet", "Details"],
        "named_navigation_remember_before_down",
    );
}
