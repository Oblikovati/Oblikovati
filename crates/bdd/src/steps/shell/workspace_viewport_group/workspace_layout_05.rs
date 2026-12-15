// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_05` (#4307).

use crate::steps::shell::helpers::{set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(expr = "Model becomes active with {string} still in the focused search field")]
fn then_dock_search_existing_filter_is_focus(world: &mut BddWorld, query: String) {
    set_kv(
        world,
        "workspace_layout.dock_search.existing_filter_is_focused",
        query,
    );
    step_check(
        world,
        "workspace_layout",
        "dock_search.existing_filter_is_focused",
    );
}

#[given("a drawing with drawing resources and a sheet is open in the MCAD Software")]
#[given("a drawing with border entries in its resources and sheet is open in the MCAD Software")]
#[given("a drawing with browser entries is open in the MCAD Software")]
#[given("a drawing with a border and title block is open in the MCAD Software")]
#[given("a drawing with a sheet and drawing resources is open in the MCAD Software")]
#[given("a drawing with a border resource and a sheet border is open in the MCAD Software")]
#[given("a drawing with a border resource is open in the MCAD Software")]
fn given_drawing_browser_drawing_open(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "drawing_browser.drawing_open");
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
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.native_drawing_open",
    );
}

#[given("the nested title block branch is expanded")]
fn given_drawing_browser_title_block_open(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.title_block_open",
    );
}

#[then("the nested title block branch appears expanded")]
fn then_drawing_browser_title_block_open_check(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.title_block_open_check",
    );
}

#[given("the browser has expanded branches containing nested entries")]
#[given("the drawing browser branches are expanded")]
#[given("the sheet branch is expanded in the drawing browser")]
#[given("the sheet and drawing resources branches are expanded in the browser")]
fn given_drawing_browser_drawing_branches_open(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.drawing_branches_open",
    );
}

#[when("I open the drawing browser menu")]
#[when("the user opens the drawing browser menu")]
fn when_drawing_browser_open_drawing_menu(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.open_drawing_menu",
    );
}

#[then("the drawing resources and sheet remain visible as collapsed branches")]
fn then_drawing_browser_branches_collapsed(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.branches_collapsed",
    );
}

#[then("their nested entries are hidden")]
fn then_drawing_browser_nested_hidden(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.nested_hidden");
}

#[then("the drawing sheet remains visible")]
#[then("the drawing sheet remains displayed")]
fn then_drawing_browser_sheet_visible(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.sheet_visible");
}

#[then("nested entries under the drawing resources and sheet are displayed")]
fn then_drawing_browser_nested_shown(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.nested_shown");
}

#[when("I open the drawing browser search field")]
#[when("the user opens the drawing browser search field")]
#[when("I open the floating browser search field")]
#[when("the user opens the floating browser search field")]
#[given("the drawing browser search field is open")]
fn when_drawing_browser_open_drawing_search(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.open_drawing_search",
    );
}

#[then("matching border entries are displayed beneath their respective parent branches")]
fn then_drawing_browser_borders_under_parents(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.borders_under_parents",
    );
}

#[then("matching text is highlighted")]
#[then("the matching text is highlighted")]
fn then_drawing_browser_border_marked(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.border_marked");
}

#[then("unrelated browser entries are hidden")]
fn then_drawing_browser_unrelated_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.unrelated_hidden",
    );
}

#[then("the unfiltered drawing browser tree is displayed")]
#[then("the unfiltered drawing browser tree is displayed in the floating panel")]
fn then_drawing_browser_drawing_tree_back(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.drawing_tree_back",
    );
}

#[then("the search field is hidden")]
fn then_drawing_browser_drawing_search_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.drawing_search_hidden",
    );
}

#[when("I enter a query that matches no drawing browser entry")]
#[when("the user enters a query that matches no drawing browser entry")]
fn when_drawing_browser_no_drawing_match(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.no_drawing_match",
    );
}

#[then("a no-results message is displayed in place of the browser tree")]
#[then("the floating browser displays a no-results message instead of its tree")]
fn then_drawing_browser_drawing_no_results(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.drawing_no_results",
    );
}

#[when("I select the sheet border entry in the drawing browser")]
#[when("the user selects the sheet border entry in the drawing browser")]
fn when_drawing_browser_select_border(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "drawing_browser.select_border");
}

#[then("the border entry is highlighted in the browser")]
fn then_drawing_browser_border_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.border_highlighted",
    );
}

#[when("I select the sheet title block entry in the drawing browser")]
#[when("the user selects the sheet title block entry in the drawing browser")]
fn when_drawing_browser_select_title_block(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.select_title_block",
    );
}

#[then("the title block entry is highlighted in the browser")]
fn then_drawing_browser_title_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.title_highlighted",
    );
}

#[then("the border entry is no longer highlighted as the active selection")]
fn then_drawing_browser_border_cleared(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.border_cleared");
}

#[given("the drawing browser floats over the drawing sheet")]
fn given_drawing_browser_drawing_browser_floats(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.drawing_browser_floats",
    );
}

#[when("I drag the drawing browser header to the right edge of the workspace")]
#[when("the user drags the drawing browser header to the right edge of the workspace")]
fn when_drawing_browser_drawing_header_right(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.drawing_header_right",
    );
}

#[then("the drawing browser docks on the right")]
fn then_drawing_browser_drawing_docks_right(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.drawing_docks_right",
    );
}

#[then("its drawing resources and sheet tree remain visible")]
fn then_drawing_browser_drawing_tree_remains(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.drawing_tree_remains",
    );
}

#[then("the drawing sheet remains visible to its left")]
fn then_drawing_browser_sheet_to_left(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.sheet_to_left");
}

#[when("I drag the drawing browser header to the left edge of the workspace")]
#[when("the user drags the drawing browser header to the left edge of the workspace")]
fn when_drawing_browser_drawing_header_left(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.drawing_header_left",
    );
}

#[then("the drawing browser docks on the left")]
fn then_drawing_browser_drawing_docks_left(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.drawing_docks_left",
    );
}

#[then("the drawing sheet remains visible to its right")]
fn then_drawing_browser_sheet_to_right(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.sheet_to_right");
}

#[when("I select the expansion control beside the sheet branch")]
#[when("the user selects the expansion control beside the sheet branch")]
#[when("I select the expansion control beside the sheet branch again")]
#[when("the user selects the expansion control beside the sheet branch again")]
fn when_drawing_browser_toggle_sheet_branch(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "drawing_browser.toggle_sheet_branch",
    );
}

#[then("the sheet branch collapses and its child entries are hidden")]
fn then_drawing_browser_sheet_collapsed(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "drawing_browser.sheet_collapsed");
}

#[then("the drawing resources branch remains expanded")]
fn then_drawing_browser_resources_expanded(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "drawing_browser.resources_expanded",
    );
}
