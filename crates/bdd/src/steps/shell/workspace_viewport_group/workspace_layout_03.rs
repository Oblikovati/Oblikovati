// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_03` (#4307).

use crate::steps::shell::helpers::{set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part with origin axes and planes is active in the MCAD Software")]
fn given_browser_search_axe_part_with_origin(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.part_with_origin",
    );
}

#[given("the browser search field contains \"axis\"")]
fn given_browser_search_axe_field_contains_axis(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.field_contains_axis",
    );
}

#[given("X Axis, Y Axis and Z Axis are displayed under Origin")]
fn given_browser_search_axe_filtered_axes_present(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.filtered_axes_present",
    );
}

#[when(regex = r#"^the user selects all search text and replaces it with "([^"]*)"$"#)]
fn when_browser_search_axe_replace_search(world: &mut BddWorld, query: String) {
    set_kv(
        world,
        "workspace_layout.browser_search_axes.replace_search",
        query,
    );
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.replace_search",
    );
}

#[then("the browser displays a no-results message instead of the axis rows")]
fn then_browser_search_axe_no_matching_axes(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.no_matching_axes",
    );
}

#[then("the browser displays YZ Plane, XZ Plane and XY Plane under Origin")]
fn then_browser_search_axe_matching_planes(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.matching_planes",
    );
}

#[when("the user clears the query and closes the empty search field")]
fn when_browser_search_axe_clear_query_and_close(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.clear_query_and_close",
    );
}

#[then("the browser shows Origin as a matching collapsed row")]
fn then_browser_search_axe_matching_origin_collapse(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.matching_origin_collapsed",
    );
}

#[then("the Origin text is highlighted")]
fn then_browser_search_axe_origin_match_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.origin_match_highlighted",
    );
}

#[when("the user expands the matching Origin row")]
fn when_browser_search_axe_expand_origin_match(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.expand_origin_match",
    );
}

#[then("its plane, axis and center-point children are displayed")]
#[then("the Origin children are visible")]
fn then_browser_search_axe_origin_children(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.origin_children",
    );
}

#[then("the child labels appear dimmed while the search remains active")]
fn then_browser_search_axe_origin_children_dimmed(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.origin_children_dimmed",
    );
}

#[when("the user selects X Axis in the filtered results")]
fn when_browser_search_axe_select_filtered_axis(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.select_filtered_axis",
    );
}

#[then("the X Axis row is highlighted")]
fn then_browser_search_axe_axis_row_selected(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.axis_row_selected",
    );
}

#[then("its corresponding axis is highlighted in the viewport")]
fn then_browser_search_axe_axis_visible(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.axis_visible",
    );
}

#[when("the user clears the search using the search close control")]
#[when("the user activates the search close control again")]
fn when_browser_search_axe_use_search_close(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.use_search_close",
    );
}

#[then("X Axis remains selected and highlighted in the viewport")]
fn then_browser_search_axe_axis_selection_retained(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.axis_selection_retained",
    );
}

#[then("the search field closes")]
fn then_browser_search_axe_search_field_closed(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.search_field_closed",
    );
}

#[then("the axis highlight disappears from the viewport")]
fn then_browser_search_axe_axis_no_longer_visible(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.axis_no_longer_visible",
    );
}

#[given("a part with nested model browser branches is open in the MCAD Software")]
fn given_browser_tree_nested_part(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.nested_part");
}

#[given("some browser branches are expanded")]
fn given_browser_tree_branches_expanded(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.branches_expanded");
}

#[when("I open the model browser menu")]
#[when("the user opens the model browser menu")]
fn when_browser_tree_open_browser_menu(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.open_browser_menu");
}

#[when("I choose Collapse All")]
#[when("the user chooses Collapse All")]
fn when_browser_tree_collapse_all(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.collapse_all");
}

#[when("I choose Expand All")]
#[when("the user chooses Expand All")]
fn when_browser_tree_expand_all(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.expand_all");
}

#[then("the expanded branches collapse to their parent rows")]
fn then_browser_tree_collapsed(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.collapsed");
}

#[then("nested browser rows are displayed")]
fn then_browser_tree_nested_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.nested_rows");
}

#[then("the model remains displayed in the viewport")]
fn then_browser_tree_model_displayed(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.model_displayed");
}

#[given("a part with multiple work points and other features is open in the MCAD Software")]
#[given("a populated part is open in the MCAD Software")]
fn given_browser_tree_populated_part(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.populated_part");
}

#[given("the model browser is visible")]
fn given_browser_tree_browser_visible(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.browser_visible");
}

#[when("I open the browser search field")]
#[when("the user opens the browser search field")]
#[when("the user opens browser search")]
#[given("the model browser search field is open")]
fn when_browser_tree_open_search(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.open_search");
}

#[when(expr = "I enter {string}")]
fn when_browser_tree_enter_query(world: &mut BddWorld, query: String) {
    set_kv(world, "workspace_layout.browser_tree.enter_query", query);
    step_op(world, "workspace_layout", "browser_tree.enter_query");
}

#[then("matching work point rows are shown in the browser")]
fn then_browser_tree_work_point_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.work_point_rows");
}

#[then("the matching text is highlighted in those rows")]
fn then_browser_tree_matches_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_tree.matches_highlighted",
    );
}

#[then("unrelated visible feature rows are filtered from the browser")]
fn then_browser_tree_unrelated_filtered(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.unrelated_filtered");
}

#[when("I close the empty search field")]
#[when("the user closes the empty search field")]
fn when_browser_tree_press_search_close(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.press_search_close");
}

#[then("the unfiltered browser tree is shown again")]
#[then("the unfiltered model browser tree is shown again")]
fn then_browser_tree_unfiltered(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.unfiltered");
}

#[then("the browser search field is hidden")]
fn then_browser_tree_search_hidden(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.search_hidden");
}

#[when("I enter a query that matches no browser entry")]
#[when("the user enters a query that matches no browser entry")]
fn when_browser_tree_enter_no_match(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_tree.enter_no_match");
}

#[then("the browser shows a no-results message instead of feature rows")]
fn then_browser_tree_no_results(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_tree.no_results");
}

#[given("a part document is open in the MCAD Software with a sketch being edited")]
fn given_browser_tree_part_with_sketch_under_e(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_tree.part_with_sketch_under_edit",
    );
}
