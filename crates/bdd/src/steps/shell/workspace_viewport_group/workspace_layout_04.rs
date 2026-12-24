// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_04` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the model browser shows an expanded Origin branch and other document entries")]
#[given("the model browser shows an expanded Origin branch")]
#[given("the Origin branch is expanded in the model browser")]
fn given_browser_tree_origin_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I select the expansion control beside Origin")]
#[when("the user selects the expansion control beside Origin")]
#[when("I select the expansion control beside Origin again")]
#[when("the user selects the expansion control beside Origin again")]
fn when_browser_tree_toggle_origin(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the Origin branch collapses and its child entries are hidden")]
fn then_browser_tree_origin_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the Origin branch collapses and its child entries are hidden");
}

#[then("the Origin branch expands and its child entries are displayed")]
fn then_browser_tree_origin_open(_world: &mut BddWorld) {
    expect::not_implemented("the Origin branch expands and its child entries are displayed");
}

#[then("the other document entries remain visible in the browser")]
#[then("the other document entries remain visible")]
fn then_browser_tree_other_entries_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the sketch remains displayed in the viewport")]
#[then("the sketch remains visible in the viewport")]
#[then("the sketch viewport remains visible")]
fn then_browser_tree_sketch_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the model browser is visible with its search field closed")]
fn given_browser_tree_search_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the model browser is visible with no search field open")]
fn given_browser_tree_browser_visible_without(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("the field shows the placeholder \"Type Keyword\"")]
fn then_browser_tree_search_placeholder(_world: &mut BddWorld) {
    expect::not_implemented("the field shows the placeholder \"Type Keyword\"");
}

#[then("the browser tree and solid remain visible")]
fn then_browser_tree_tree_and_solid_visible(_world: &mut BddWorld) {
    expect::not_implemented("the browser tree and solid remain visible");
}

#[when("I select the browser search control")]
#[when("the user selects the browser search control")]
fn when_browser_tree_select_search_control(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("an empty search field appears beneath the browser header")]
fn then_browser_tree_empty_field(_world: &mut BddWorld) {
    expect::not_implemented("an empty search field appears beneath the browser header");
}

#[then("the model browser tree and sketch viewport remain visible")]
#[then("the browser tree and sketch viewport remain visible")]
fn then_browser_tree_tree_and_viewport(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I select the close control on the empty search field")]
#[when("the user selects the close control on the empty search field")]
fn when_browser_tree_close_empty_field(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I select the X Axis entry in the browser")]
#[when("the user selects the X Axis entry in the browser")]
fn when_browser_tree_select_x_axis(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the X Axis entry is highlighted in the browser")]
fn then_browser_tree_x_axis_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the X Axis entry is highlighted in the browser");
}

#[when("I open the browser header menu")]
#[when("the user opens the browser header menu")]
fn when_browser_tree_open_header_menu(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I expand Display Preferences")]
#[when("the user expands Display Preferences")]
fn when_browser_tree_expand_preferences(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[given("Auto expand Representations Folder on Open is enabled for the captured session")]
fn given_browser_tree_enable_representation_ex(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("Auto expand Representations Folder on Open is checked")]
fn then_browser_tree_representation_expansion(_world: &mut BddWorld) {
    expect::not_implemented("Auto expand Representations Folder on Open is checked");
}

#[then(
    "the submenu offers Hide UCS, Hide Work Features, Hide Notes, Hide Documents and Hide Warnings"
)]
fn then_browser_tree_hide_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Hide UCS",
            "Hide Work Features",
            "Hide Notes",
            "Hide Documents",
            "Hide Warnings",
        ],
    );
}

#[then("it offers Show Extended Names and Hide Blue Dot Indicator")]
fn then_browser_tree_name_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Show Extended Names", "Hide Blue Dot Indicator"]);
}

#[then("it offers Auto expand Representations Folder on Open and Design View Expansion")]
fn then_browser_tree_folder_rows(_world: &mut BddWorld) {
    expect::not_implemented(
        "it offers Auto expand Representations Folder on Open and Design View Expansion",
    );
}

#[given("Hide Work Features is unchecked in browser Display Preferences")]
fn given_browser_tree_work_features_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I select Hide Work Features")]
#[when("the user selects Hide Work Features")]
#[when("I select Hide Work Features again")]
#[when("the user selects Hide Work Features again")]
fn when_browser_tree_select_hide_work_feature(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the Origin branch is hidden from the browser")]
fn then_browser_tree_origin_hidden(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], false);
}

#[then("the sketch entries and sketch viewport remain visible")]
fn then_browser_tree_sketch_entries_remain(_world: &mut BddWorld) {
    expect::not_implemented("the sketch entries and sketch viewport remain visible");
}

#[when("I reopen browser Display Preferences")]
#[when("the user reopens browser Display Preferences")]
fn when_browser_tree_reopen_preferences(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("Hide Work Features is checked")]
fn then_browser_tree_work_features_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Hide Work Features"], true);
}

#[then("the Origin branch returns to the browser in a collapsed state")]
fn then_browser_tree_origin_back_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the Origin branch returns to the browser in a collapsed state");
}

#[given("Model and Log occupy one dock tab bar with Log active")]
fn given_dock_search_log_is_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the Model search field is closed")]
fn given_dock_search_tree_search_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("the user clicks the search icon in that dock tab bar")]
fn when_dock_search_open_dock_search(world: &mut BddWorld) {
    roundtrip_workspace_layout(world);
}

#[then("Model becomes active and its empty search field has keyboard focus")]
fn then_dock_search_empty_filter_is_focused(_world: &mut BddWorld) {
    expect::not_implemented("Model becomes active and its empty search field has keyboard focus");
}

#[then("the Find criteria dialog remains closed")]
fn then_dock_search_criteria_dialog_closed(_world: &mut BddWorld) {
    expect::not_implemented("the Find criteria dialog remains closed");
}

#[when(expr = "the user types {string} without clicking another control")]
fn when_dock_search_type_using_current_focus(world: &mut BddWorld, text: String) {
    type_live_text(world, &text);
}

#[then("the Model tree shows InspectionPointA, InspectionPointB and InspectionPointC")]
fn then_dock_search_model_tree_shows_points(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Model tree shows InspectionPointA, InspectionPointB and InspectionPointC",
    );
}

#[then("the query is highlighted in the matching tree rows")]
fn then_dock_search_matching_point_prefixes(_world: &mut BddWorld) {
    expect::not_implemented("the query is highlighted in the matching tree rows");
}

#[when("the user switches to Log and clicks the dock tab bar search icon again")]
fn when_dock_search_return_to_model_search(world: &mut BddWorld) {
    roundtrip_workspace_layout(world);
}
