// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_03` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part with origin axes and planes is active in the MCAD Software")]
fn given_browser_search_axe_part_with_origin(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the browser search field contains \"axis\"")]
fn given_browser_search_axe_field_contains_axis(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("X Axis, Y Axis and Z Axis are displayed under Origin")]
fn given_browser_search_axe_filtered_axes_present(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when(regex = r#"^the user selects all search text and replaces it with "([^"]*)"$"#)]
fn when_browser_search_axe_replace_search(world: &mut BddWorld, query: String) {
    type_live_text(world, &query);
}

#[then("the browser displays a no-results message instead of the axis rows")]
fn then_browser_search_axe_no_matching_axes(_world: &mut BddWorld) {
    expect::not_implemented("the browser displays a no-results message instead of the axis rows");
}

#[then("the browser displays YZ Plane, XZ Plane and XY Plane under Origin")]
fn then_browser_search_axe_matching_planes(_world: &mut BddWorld) {
    expect::not_implemented("the browser displays YZ Plane, XZ Plane and XY Plane under Origin");
}

#[when("the user clears the query and closes the empty search field")]
fn when_browser_search_axe_clear_query_and_close(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the browser shows Origin as a matching collapsed row")]
fn then_browser_search_axe_matching_origin_collapse(_world: &mut BddWorld) {
    expect::not_implemented("the browser shows Origin as a matching collapsed row");
}

#[then("the Origin text is highlighted")]
fn then_browser_search_axe_origin_match_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the Origin text is highlighted");
}

#[when("the user expands the matching Origin row")]
fn when_browser_search_axe_expand_origin_match(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("its plane, axis and center-point children are displayed")]
#[then("the Origin children are visible")]
fn then_browser_search_axe_origin_children(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the child labels appear dimmed while the search remains active")]
fn then_browser_search_axe_origin_children_dimmed(_world: &mut BddWorld) {
    expect::not_implemented("the child labels appear dimmed while the search remains active");
}

#[when("the user selects X Axis in the filtered results")]
fn when_browser_search_axe_select_filtered_axis(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the X Axis row is highlighted")]
fn then_browser_search_axe_axis_row_selected(_world: &mut BddWorld) {
    expect::not_implemented("the X Axis row is highlighted");
}

#[then("its corresponding axis is highlighted in the viewport")]
fn then_browser_search_axe_axis_visible(_world: &mut BddWorld) {
    expect::not_implemented("its corresponding axis is highlighted in the viewport");
}

#[when("the user clears the search using the search close control")]
#[when("the user activates the search close control again")]
fn when_browser_search_axe_use_search_close(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("X Axis remains selected and highlighted in the viewport")]
fn then_browser_search_axe_axis_selection_retained(_world: &mut BddWorld) {
    expect::not_implemented("X Axis remains selected and highlighted in the viewport");
}

#[then("the search field closes")]
fn then_browser_search_axe_search_field_closed(_world: &mut BddWorld) {
    expect::not_implemented("the search field closes");
}

#[then("the axis highlight disappears from the viewport")]
fn then_browser_search_axe_axis_no_longer_visible(_world: &mut BddWorld) {
    expect::not_implemented("the axis highlight disappears from the viewport");
}

#[given("a part with nested model browser branches is open in the MCAD Software")]
fn given_browser_tree_nested_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("some browser branches are expanded")]
fn given_browser_tree_branches_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I open the model browser menu")]
#[when("the user opens the model browser menu")]
fn when_browser_tree_open_browser_menu(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I choose Collapse All")]
#[when("the user chooses Collapse All")]
fn when_browser_tree_collapse_all(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I choose Expand All")]
#[when("the user chooses Expand All")]
fn when_browser_tree_expand_all(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the expanded branches collapse to their parent rows")]
fn then_browser_tree_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the expanded branches collapse to their parent rows");
}

#[then("nested browser rows are displayed")]
fn then_browser_tree_nested_rows(_world: &mut BddWorld) {
    expect::not_implemented("nested browser rows are displayed");
}

#[then("the model remains displayed in the viewport")]
fn then_browser_tree_model_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the model remains displayed in the viewport");
}

#[given("a part with multiple work points and other features is open in the MCAD Software")]
#[given("a populated part is open in the MCAD Software")]
fn given_browser_tree_populated_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the model browser is visible")]
fn given_browser_tree_browser_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I open the browser search field")]
#[when("the user opens the browser search field")]
#[when("the user opens browser search")]
#[given("the model browser search field is open")]
fn when_browser_tree_open_search(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when(expr = "I enter {string}")]
fn when_browser_tree_enter_query(world: &mut BddWorld, query: String) {
    type_live_text(world, &query);
}

#[then("matching work point rows are shown in the browser")]
fn then_browser_tree_work_point_rows(_world: &mut BddWorld) {
    expect::not_implemented("matching work point rows are shown in the browser");
}

#[then("the matching text is highlighted in those rows")]
fn then_browser_tree_matches_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the matching text is highlighted in those rows");
}

#[then("unrelated visible feature rows are filtered from the browser")]
fn then_browser_tree_unrelated_filtered(_world: &mut BddWorld) {
    expect::not_implemented("unrelated visible feature rows are filtered from the browser");
}

#[when("I close the empty search field")]
#[when("the user closes the empty search field")]
fn when_browser_tree_press_search_close(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the unfiltered browser tree is shown again")]
#[then("the unfiltered model browser tree is shown again")]
fn then_browser_tree_unfiltered(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the browser search field is hidden")]
fn then_browser_tree_search_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the browser search field is hidden");
}

#[when("I enter a query that matches no browser entry")]
#[when("the user enters a query that matches no browser entry")]
fn when_browser_tree_enter_no_match(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the browser shows a no-results message instead of feature rows")]
fn then_browser_tree_no_results(_world: &mut BddWorld) {
    expect::not_implemented("the browser shows a no-results message instead of feature rows");
}

#[given("a part document is open in the MCAD Software with a sketch being edited")]
fn given_browser_tree_part_with_sketch_under_e(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}
