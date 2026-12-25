// SPDX-License-Identifier: GPL-2.0-only
//! The search field of the browser and the rows that it finds.

use super::{search, tree, view_colors};
use crate::{
    steps::{
        expect,
        shell::live_controls::{await_control, click},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const NO_MATCH: &str = "zzq-nomatch";
const POINTS: [&str; 3] = ["InspectionPointA", "InspectionPointB", "InspectionPointC"];

#[when("the user opens the browser search field")]
#[when("I open the browser search field")]
#[when("the user selects the browser search control")]
#[when("the user opens the drawing browser search field")]
#[when("I open the drawing browser search field")]
#[given("the model browser search field is open")]
#[given("the drawing browser search field is open")]
fn open_field(world: &mut BddWorld) {
    search::open_field(world);
}

/// A floating browser has its controls below the title and not beside a tab.
#[when("the user opens the floating browser search field")]
#[when("I open the floating browser search field")]
fn open_floating_field(world: &mut BddWorld) {
    click(world, "button", "Search");
    let _ = await_control(world, "text", search::FIELD);
}

#[given("the model browser is visible with its search field closed")]
#[given("the model browser is visible with no search field open")]
#[given("the Model search field is closed")]
fn field_starts_closed(world: &mut BddWorld) {
    search::field_is_closed(world);
}

#[then("an empty search field appears beneath the browser header")]
fn field_is_below_tab(world: &mut BddWorld) {
    expect::field_value(world, search::FIELD, "");
    let field = await_control(world, "text", search::FIELD).bounds;
    let tab = await_control(world, "tab", "Model").bounds;
    let [field, tab] = [field, tab].map(|it| it.expect("a place on the screen"));
    assert!(
        field[1] >= tab[1] + tab[3] - 2,
        "expected the field below {tab:?}, got {field:?}"
    );
}

/// The field has no value, thus the text that the user sees in it is the hint.
#[then("the field shows the placeholder \"Type Keyword\"")]
fn field_has_hint(world: &mut BddWorld) {
    expect::field_value(world, search::FIELD, "");
    let field = await_control(world, "text", search::FIELD).bounds;
    view_colors::expect_ink(world, field.expect("a place on the screen"));
}

#[when("the user closes the empty search field")]
#[when("I close the empty search field")]
#[when("the user selects the close control on the empty search field")]
fn close_field(world: &mut BddWorld) {
    search::close_field(world);
}

#[then("the search field is hidden")]
#[then("the browser search field is hidden")]
fn field_is_hidden(world: &mut BddWorld) {
    search::field_is_closed(world);
}

#[when("the user enters a query that matches no browser entry")]
#[when("I enter a query that matches no browser entry")]
#[when("the user enters a query that matches no drawing browser entry")]
#[when("I enter a query that matches no drawing browser entry")]
fn enter_no_match(world: &mut BddWorld) {
    search::write_query(world, NO_MATCH);
}

#[then("the browser tree and solid remain visible")]
fn tree_and_solid_stay(world: &mut BddWorld) {
    whole_tree_is_shown(world);
    expect::solid_visible(world);
}

#[then("the unfiltered browser tree is shown again")]
#[then("the unfiltered model browser tree is shown again")]
fn whole_tree_is_shown(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin", "Features"], true);
    tree::expect_rows(world, &tree::PLANES, true);
}

#[then("the browser shows a no-results message instead of feature rows")]
fn no_feature_is_found(world: &mut BddWorld) {
    expect::text_shown(world, &[search::NO_RESULTS]);
    tree::expect_rows(world, &["Features", "Extrusion", "Origin"], false);
}

#[then("a no-results message is displayed in place of the browser tree")]
#[then("the floating browser displays a no-results message instead of its tree")]
fn no_sheet_row_is_found(world: &mut BddWorld) {
    expect::text_shown(world, &[search::NO_RESULTS]);
    tree::expect_rows(world, &["Drawing Resources", "Sheet"], false);
}

#[then("InspectionPointA, InspectionPointB and InspectionPointC are shown in the browser")]
#[then("the Model tree shows InspectionPointA, InspectionPointB and InspectionPointC")]
#[then("matching work point rows are shown in the browser")]
fn points_are_found(world: &mut BddWorld) {
    tree::expect_rows(world, &POINTS, true);
}

#[then("unrelated visible feature rows are filtered from the browser")]
fn others_are_hidden(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion", "YZ Plane", "Solid Bodies"], false);
}

/// Each row that holds the query has the mark of the search below its text.
#[then("the matching text is highlighted in those rows")]
#[then("the matching text is highlighted")]
#[then("matching text is highlighted")]
#[then("the query is highlighted in the matching tree rows")]
#[then("the Origin text is highlighted")]
fn matches_are_marked(world: &mut BddWorld) {
    let query = await_control(world, "text", search::FIELD).value;
    assert!(!query.is_empty(), "expected a query in the field, got none");
    view_colors::expect_matches(world, &query);
}

#[then("the browser shows Origin as a matching collapsed row")]
fn origin_is_found(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::origin_rows(), false);
}

#[when("the user expands the matching Origin row")]
fn open_found_origin(world: &mut BddWorld) {
    tree::click_arrow(world, "Origin");
}

#[then("its plane, axis and center-point children are displayed")]
fn children_are_shown(world: &mut BddWorld) {
    tree::expect_rows(world, &tree::origin_rows(), true);
}

#[then("the child labels appear dimmed while the search remains active")]
fn children_are_dim(world: &mut BddWorld) {
    let [origin, plane] = ["Origin", "YZ Plane"].map(|it| tree::row(world, it));
    let [bright, dim] = view_colors::brightest_text(world, [&origin, &plane]);
    assert!(
        dim + 40 < bright,
        "expected darker text than {bright}, got {dim}"
    );
}
