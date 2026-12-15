// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_04` (#4307).

use crate::steps::shell::helpers::{set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the model browser shows an expanded Origin branch and other document entries")]
#[given("the model browser shows an expanded Origin branch")]
#[given("the Origin branch is expanded in the model browser")]
fn given_browser_tree_origin_expanded(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.origin_expanded");
}

#[when("I select the expansion control beside Origin")]
#[when("the user selects the expansion control beside Origin")]
#[when("I select the expansion control beside Origin again")]
#[when("the user selects the expansion control beside Origin again")]
fn when_browser_tree_toggle_origin(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.toggle_origin");
}

#[then("the Origin branch collapses and its child entries are hidden")]
fn then_browser_tree_origin_collapsed(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.origin_collapsed");
}

#[then("the Origin branch expands and its child entries are displayed")]
fn then_browser_tree_origin_open(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.origin_open");
}

#[then("the other document entries remain visible in the browser")]
#[then("the other document entries remain visible")]
fn then_browser_tree_other_entries_remain(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.other_entries_remain",
    );
}

#[then("the sketch remains displayed in the viewport")]
#[then("the sketch remains visible in the viewport")]
#[then("the sketch viewport remains visible")]
fn then_browser_tree_sketch_remains(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.sketch_remains");
}

#[given("the model browser is visible with its search field closed")]
fn given_browser_tree_search_closed(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.search_closed");
}

#[given("the model browser is visible with no search field open")]
fn given_browser_tree_browser_visible_without(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_tree.browser_visible_without_search",
    );
}

#[then("the field shows the placeholder \"Type Keyword\"")]
fn then_browser_tree_search_placeholder(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.search_placeholder");
}

#[then("the browser tree and solid remain visible")]
fn then_browser_tree_tree_and_solid_visible(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.tree_and_solid_visible",
    );
}

#[when("I select the browser search control")]
#[when("the user selects the browser search control")]
fn when_browser_tree_select_search_control(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_tree.select_search_control",
    );
}

#[then("an empty search field appears beneath the browser header")]
fn then_browser_tree_empty_field(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.empty_field");
}

#[then("the model browser tree and sketch viewport remain visible")]
#[then("the browser tree and sketch viewport remain visible")]
fn then_browser_tree_tree_and_viewport(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.tree_and_viewport");
}

#[when("I select the close control on the empty search field")]
#[when("the user selects the close control on the empty search field")]
fn when_browser_tree_close_empty_field(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.close_empty_field");
}

#[when("I select the X Axis entry in the browser")]
#[when("the user selects the X Axis entry in the browser")]
fn when_browser_tree_select_x_axis(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.select_x_axis");
}

#[then("the X Axis entry is highlighted in the browser")]
fn then_browser_tree_x_axis_highlighted(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.x_axis_highlighted");
}

#[when("I open the browser header menu")]
#[when("the user opens the browser header menu")]
fn when_browser_tree_open_header_menu(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.open_header_menu");
}

#[when("I expand Display Preferences")]
#[when("the user expands Display Preferences")]
fn when_browser_tree_expand_preferences(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.expand_preferences");
}

#[given("Auto expand Representations Folder on Open is enabled for the captured session")]
fn given_browser_tree_enable_representation_ex(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_tree.enable_representation_expansion",
    );
}

#[then("Auto expand Representations Folder on Open is checked")]
fn then_browser_tree_representation_expansion(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.representation_expansion_checked",
    );
}

#[then(
    "the submenu offers Hide UCS, Hide Work Features, Hide Notes, Hide Documents and Hide Warnings"
)]
fn then_browser_tree_hide_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.hide_rows");
}

#[then("it offers Show Extended Names and Hide Blue Dot Indicator")]
fn then_browser_tree_name_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.name_rows");
}

#[then("it offers Auto expand Representations Folder on Open and Design View Expansion")]
fn then_browser_tree_folder_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.folder_rows");
}

#[given("Hide Work Features is unchecked in browser Display Preferences")]
fn given_browser_tree_work_features_unchecked(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_tree.work_features_unchecked",
    );
}

#[when("I select Hide Work Features")]
#[when("the user selects Hide Work Features")]
#[when("I select Hide Work Features again")]
#[when("the user selects Hide Work Features again")]
fn when_browser_tree_select_hide_work_feature(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_tree.select_hide_work_features",
    );
}

#[then("the Origin branch is hidden from the browser")]
fn then_browser_tree_origin_hidden(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.origin_hidden");
}

#[then("the sketch entries and sketch viewport remain visible")]
fn then_browser_tree_sketch_entries_remain(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.sketch_entries_remain",
    );
}

#[when("I reopen browser Display Preferences")]
#[when("the user reopens browser Display Preferences")]
fn when_browser_tree_reopen_preferences(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.reopen_preferences");
}

#[then("Hide Work Features is checked")]
fn then_browser_tree_work_features_checked(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.work_features_checked",
    );
}

#[then("the Origin branch returns to the browser in a collapsed state")]
fn then_browser_tree_origin_back_collapsed(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.origin_back_collapsed",
    );
}

#[given("Model and Log occupy one dock tab bar with Log active")]
fn given_dock_search_log_is_active(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "dock_search.log_is_active");
}

#[given("the Model search field is closed")]
fn given_dock_search_tree_search_closed(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "dock_search.tree_search_closed");
}

#[when("the user clicks the search icon in that dock tab bar")]
fn when_dock_search_open_dock_search(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "dock_search.open_dock_search");
}

#[then("Model becomes active and its empty search field has keyboard focus")]
fn then_dock_search_empty_filter_is_focused(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "dock_search.empty_filter_is_focused",
    );
}

#[then("the Find criteria dialog remains closed")]
fn then_dock_search_criteria_dialog_closed(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "dock_search.criteria_dialog_closed",
    );
}

#[when(expr = "the user types {string} without clicking another control")]
fn when_dock_search_type_using_current_focus(world: &mut BddWorld, text: String) {
    set_kv(
        world,
        "workspace_layout.dock_search.type_using_current_focus",
        text,
    );
    step_op(
        world,
        "workspace_layout",
        "dock_search.type_using_current_focus",
    );
}

#[then("the Model tree shows InspectionPointA, InspectionPointB and InspectionPointC")]
fn then_dock_search_model_tree_shows_points(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "dock_search.model_tree_shows_points",
    );
}

#[then("the query is highlighted in the matching tree rows")]
fn then_dock_search_matching_point_prefixes(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "dock_search.matching_point_prefixes_are_highlighted",
    );
}

#[when("the user switches to Log and clicks the dock tab bar search icon again")]
fn when_dock_search_return_to_model_search(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "dock_search.return_to_model_search",
    );
}
