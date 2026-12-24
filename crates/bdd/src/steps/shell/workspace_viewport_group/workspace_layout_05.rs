// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_05` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(expr = "Model becomes active with {string} still in the focused search field")]
fn then_dock_search_existing_filter_is_focus(world: &mut BddWorld, query: String) {
    assert_a11y_contains(world, &query);
}

#[given("a drawing with drawing resources and a sheet is open in the MCAD Software")]
#[given("a drawing with border entries in its resources and sheet is open in the MCAD Software")]
#[given("a drawing with browser entries is open in the MCAD Software")]
#[given("a drawing with a border and title block is open in the MCAD Software")]
#[given("a drawing with a sheet and drawing resources is open in the MCAD Software")]
#[given("a drawing with a border resource and a sheet border is open in the MCAD Software")]
#[given("a drawing with a border resource is open in the MCAD Software")]
fn given_drawing_browser_drawing_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("`fixtures/cad/blank-drawing.odd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/blank-drawing.odd` is open in the MCAD Software with drawing resources and a sheet"
)]
#[given(
    "`fixtures/cad/blank-drawing.odd` is open in the MCAD Software with border entries in its resources and sheet"
)]
#[given("`fixtures/cad/blank-drawing.odd` is open in the MCAD Software with browser entries")]
#[given(
    "`fixtures/cad/blank-drawing.odd` is open in the MCAD Software with a border and title block"
)]
#[given(
    "`fixtures/cad/blank-drawing.odd` is open in the MCAD Software with a sheet and drawing resources"
)]
#[given(
    "`fixtures/cad/blank-drawing.odd` is open in the MCAD Software with a border resource and a sheet border"
)]
fn given_drawing_browser_native_drawing_open(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given("the nested title block branch is expanded")]
fn given_drawing_browser_title_block_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("the nested title block branch appears expanded")]
fn then_drawing_browser_title_block_open_check(_world: &mut BddWorld) {
    expect::not_implemented("the nested title block branch appears expanded");
}

#[given("the browser has expanded branches containing nested entries")]
#[given("the drawing browser branches are expanded")]
#[given("the sheet branch is expanded in the drawing browser")]
#[given("the sheet and drawing resources branches are expanded in the browser")]
fn given_drawing_browser_drawing_branches_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I open the drawing browser menu")]
#[when("the user opens the drawing browser menu")]
fn when_drawing_browser_open_drawing_menu(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the drawing resources and sheet remain visible as collapsed branches")]
fn then_drawing_browser_branches_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the drawing resources and sheet remain visible as collapsed branches");
}

#[then("their nested entries are hidden")]
fn then_drawing_browser_nested_hidden(_world: &mut BddWorld) {
    expect::not_implemented("their nested entries are hidden");
}

#[then("the drawing sheet remains visible")]
#[then("the drawing sheet remains displayed")]
fn then_drawing_browser_sheet_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("nested entries under the drawing resources and sheet are displayed")]
fn then_drawing_browser_nested_shown(_world: &mut BddWorld) {
    expect::not_implemented("nested entries under the drawing resources and sheet are displayed");
}

#[when("I open the drawing browser search field")]
#[when("the user opens the drawing browser search field")]
#[when("I open the floating browser search field")]
#[when("the user opens the floating browser search field")]
#[given("the drawing browser search field is open")]
fn when_drawing_browser_open_drawing_search(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("matching border entries are displayed beneath their respective parent branches")]
fn then_drawing_browser_borders_under_parents(_world: &mut BddWorld) {
    expect::not_implemented(
        "matching border entries are displayed beneath their respective parent branches",
    );
}

#[then("matching text is highlighted")]
#[then("the matching text is highlighted")]
fn then_drawing_browser_border_marked(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("unrelated browser entries are hidden")]
fn then_drawing_browser_unrelated_hidden(_world: &mut BddWorld) {
    expect::not_implemented("unrelated browser entries are hidden");
}

#[then("the unfiltered drawing browser tree is displayed")]
#[then("the unfiltered drawing browser tree is displayed in the floating panel")]
fn then_drawing_browser_drawing_tree_back(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the search field is hidden")]
fn then_drawing_browser_drawing_search_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the search field is hidden");
}

#[when("I enter a query that matches no drawing browser entry")]
#[when("the user enters a query that matches no drawing browser entry")]
fn when_drawing_browser_no_drawing_match(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("a no-results message is displayed in place of the browser tree")]
#[then("the floating browser displays a no-results message instead of its tree")]
fn then_drawing_browser_drawing_no_results(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I select the sheet border entry in the drawing browser")]
#[when("the user selects the sheet border entry in the drawing browser")]
fn when_drawing_browser_select_border(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the border entry is highlighted in the browser")]
fn then_drawing_browser_border_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the border entry is highlighted in the browser");
}

#[when("I select the sheet title block entry in the drawing browser")]
#[when("the user selects the sheet title block entry in the drawing browser")]
fn when_drawing_browser_select_title_block(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the title block entry is highlighted in the browser")]
fn then_drawing_browser_title_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the title block entry is highlighted in the browser");
}

#[then("the border entry is no longer highlighted as the active selection")]
fn then_drawing_browser_border_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the border entry is no longer highlighted as the active selection");
}

#[given("the drawing browser floats over the drawing sheet")]
fn given_drawing_browser_drawing_browser_floats(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I drag the drawing browser header to the right edge of the workspace")]
#[when("the user drags the drawing browser header to the right edge of the workspace")]
fn when_drawing_browser_drawing_header_right(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the drawing browser docks on the right")]
fn then_drawing_browser_drawing_docks_right(_world: &mut BddWorld) {
    expect::not_implemented("the drawing browser docks on the right");
}

#[then("its drawing resources and sheet tree remain visible")]
fn then_drawing_browser_drawing_tree_remains(_world: &mut BddWorld) {
    expect::not_implemented("its drawing resources and sheet tree remain visible");
}

#[then("the drawing sheet remains visible to its left")]
fn then_drawing_browser_sheet_to_left(_world: &mut BddWorld) {
    expect::not_implemented("the drawing sheet remains visible to its left");
}

#[when("I drag the drawing browser header to the left edge of the workspace")]
#[when("the user drags the drawing browser header to the left edge of the workspace")]
fn when_drawing_browser_drawing_header_left(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the drawing browser docks on the left")]
fn then_drawing_browser_drawing_docks_left(_world: &mut BddWorld) {
    expect::not_implemented("the drawing browser docks on the left");
}

#[then("the drawing sheet remains visible to its right")]
fn then_drawing_browser_sheet_to_right(_world: &mut BddWorld) {
    expect::not_implemented("the drawing sheet remains visible to its right");
}

#[when("I select the expansion control beside the sheet branch")]
#[when("the user selects the expansion control beside the sheet branch")]
#[when("I select the expansion control beside the sheet branch again")]
#[when("the user selects the expansion control beside the sheet branch again")]
fn when_drawing_browser_toggle_sheet_branch(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the sheet branch collapses and its child entries are hidden")]
fn then_drawing_browser_sheet_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the sheet branch collapses and its child entries are hidden");
}

#[then("the drawing resources branch remains expanded")]
fn then_drawing_browser_resources_expanded(_world: &mut BddWorld) {
    expect::not_implemented("the drawing resources branch remains expanded");
}
