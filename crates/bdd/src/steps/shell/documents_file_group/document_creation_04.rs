// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I select Home in the chooser navigation bar")]
#[when("the user selects Home in the chooser navigation bar")]
fn gallery_views_chooser_home(world: &mut BddWorld) {
    step_op(world, "document_creation", "gallery_views.chooser_home.118");
}

#[then("the template root is selected in the folder tree")]
fn gallery_views_root_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.root_selected.119",
    );
}

#[then("the gallery type sections contain no template entries")]
fn gallery_views_empty_sections(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.empty_sections.120",
    );
}

#[then("the metric assembly template details remain displayed")]
fn gallery_views_assembly_details_remain(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.assembly_details_remain.121",
    );
}

#[then("the metric template folder and its gallery are displayed again")]
fn gallery_views_metric_folder_back(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.metric_folder_back.122",
    );
}

#[given("the metric folder is selected and templates are grouped by type")]
fn gallery_views_metric_grouped(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.metric_grouped.123",
    );
}

#[when("I choose Extra large icons in the template display menu")]
#[when("the user chooses Extra large icons in the template display menu")]
fn gallery_views_choose_extra_large(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.choose_extra_large.124",
    );
}

#[then("the template gallery displays extra-large tiles")]
fn gallery_views_extra_large_tiles(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.extra_large_tiles.125",
    );
}

#[when("I choose Small icons in the template display menu")]
#[when("the user chooses Small icons in the template display menu")]
fn gallery_views_choose_small(world: &mut BddWorld) {
    step_op(world, "document_creation", "gallery_views.choose_small.126");
}

#[then("the template gallery displays small icons")]
fn gallery_views_small_tiles(world: &mut BddWorld) {
    step_check(world, "document_creation", "gallery_views.small_tiles.127");
}

#[then("the template gallery displays medium-sized icons")]
fn gallery_views_medium_sized(world: &mut BddWorld) {
    step_check(world, "document_creation", "gallery_views.medium_sized.128");
}

#[when("I double-click the standard metric part template")]
#[when("the user double-clicks the standard metric part template")]
fn gallery_views_double_click_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.double_click_part.129",
    );
}

#[when("I press Enter")]
#[when("the user presses Enter")]
fn gallery_views_press_enter(world: &mut BddWorld) {
    step_op(world, "document_creation", "gallery_views.press_enter.130");
}

#[then("a new empty part document becomes active")]
fn gallery_views_new_empty_part(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.new_empty_part.131",
    );
}

#[then("the original part remains active")]
fn gallery_views_original_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.original_active.132",
    );
}

#[then("its viewport and browser are displayed")]
fn gallery_views_viewport_and_browser_shown(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "gallery_views.viewport_and_browser_shown.133",
    );
}

#[then("no new document tab is created")]
fn gallery_views_no_new_tab(world: &mut BddWorld) {
    step_check(world, "document_creation", "gallery_views.no_new_tab.134");
}

#[given("the selected template folder contains templates")]
fn gallery_views_selected_folder_contains_templates(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.selected_folder_contains_templates.135",
    );
}

#[given("the selected template folder is not the English folder")]
fn gallery_views_selected_folder_is_not_english(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "gallery_views.selected_folder_is_not_english.136",
    );
}

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-navigation-candidate.opj` as its active project"
)]
fn named_catalog_load_navigation_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.load_navigation_project.137",
    );
}

#[given("its Metric folder contains exactly the four named native part templates used below")]
fn named_catalog_metric_catalog(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.metric_catalog.138",
    );
}

#[given("its English folder contains the standard inch part template")]
fn named_catalog_english_catalog(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.english_catalog.139",
    );
}

#[given("the user selects the standard inch part in the English folder")]
fn named_catalog_select_named_inch(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.select_named_inch.140",
    );
}

#[given("the user switches to the metric folder and displays grouped Details view")]
fn named_catalog_metric_details(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.metric_details.141",
    );
}

#[then("the details pane still identifies the standard inch part and inch units")]
fn named_catalog_inch_details(world: &mut BddWorld) {
    step_check(world, "document_creation", "named_catalog.inch_details.142");
}

#[given("the visible part section lists two Sheet Metal entries before two Standard entries")]
#[then("the visible part section lists the Sheet Metal entries before the Standard entries")]
fn named_catalog_by_name_ascending(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.by_name_ascending.143",
    );
}

#[then("the visible part section lists the Standard entries before the Sheet Metal entries")]
fn named_catalog_by_name_descending(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_catalog.by_name_descending.144",
    );
}

#[when("the user clicks the Name column header")]
#[when("the user clicks the Name column header again")]
fn named_catalog_click_name_heading(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.click_name_heading.145",
    );
}

#[when("the user restores Medium icons and cancels the chooser")]
fn named_catalog_restore_icons_and_cancel(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_catalog.restore_icons_and_cancel.146",
    );
}

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-group-endpoints-candidate.opj` as its active project"
)]
fn named_navigation_load_endpoints_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.load_endpoints_project.147",
    );
}

#[given("its native catalog contains the named part and assembly templates used below")]
fn named_navigation_check_endpoints_catalog(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.check_endpoints_catalog.148",
    );
}

#[given("the part group displays Sheet Metal (mm) immediately before Standard (DIN)")]
fn named_navigation_adjacent_templates(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.adjacent_templates.149",
    );
}

#[when("the user selects the Sheet Metal (mm) part template")]
#[when("the user selects Sheet Metal (mm) in the Part group")]
fn named_navigation_select_metric_sheet(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.select_metric_sheet.150",
    );
}

#[then("its tile is selected and its details identify millimeter units")]
fn named_navigation_metric_sheet(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.metric_sheet.151",
    );
}

#[when("the user presses Right")]
fn named_navigation_press_right(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.press_right.152",
    );
}

#[when("the user presses Left")]
fn named_navigation_press_left(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.press_left.153",
    );
}

#[then("the Standard (DIN) part tile is selected")]
fn named_navigation_standard_din_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.standard_din_selected.154",
    );
}

#[then("the details identify Standard (DIN) and millimeter units")]
fn named_navigation_standard_din_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.standard_din_details.155",
    );
}

#[then("the Sheet Metal (mm) part tile is selected again")]
#[then("Sheet Metal (mm) remains selected with its details displayed")]
fn named_navigation_sheet_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.sheet_selected.156",
    );
}

#[then("its sheet-metal details are displayed")]
fn named_navigation_remember_before_down(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.remember_before_down.157",
    );
}
