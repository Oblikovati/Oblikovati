// SPDX-License-Identifier: GPL-2.0-only
//! The browser of a drawing: its resources, its sheets, and what the search leaves of them.

use super::{layout, tree, view_colors};
use crate::{
    steps::{
        expect,
        shell::{live_controls::eventually, shared as ops},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const DRAWING: &str = "fixtures/cad/blank-drawing.odd";
const DRAWING_NAMES: [&str; 2] = ["blank-drawing", "Blank drawing"];
const RESOURCES: &str = "Drawing Resources";
const SHEET: &str = "Sheet:1";
const BORDER: &str = "Default Border";
const TITLE: &str = "Title Block";
const FIELDS: &str = "Field Text";
/// This row is only below the resources, thus it tells if they are open.
const FORMATS: &str = "Sheet Formats";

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
#[given("a drawing with drawing resources and a sheet is open in the MCAD Software")]
#[given("a drawing with browser entries is open in the MCAD Software")]
#[given("a drawing with a border and title block is open in the MCAD Software")]
#[given("a drawing with a sheet and drawing resources is open in the MCAD Software")]
#[given("a drawing with a border resource and a sheet border is open in the MCAD Software")]
#[given("a drawing with a border resource is open in the MCAD Software")]
#[given("a drawing with border entries in its resources and sheet is open in the MCAD Software")]
fn open_drawing(world: &mut BddWorld) {
    ops::open_fixture_live(world, DRAWING);
    if let Ok(tab) = crate::steps::shell::live_controls::control(world, "tab", "Model")
        && !tab.checked
    {
        crate::steps::shell::live_controls::click(world, "tab", "Model");
    }
    tree_is_shown(world);
}

#[given("the drawing browser is visible")]
#[then("it displays the drawing resources and sheet tree")]
#[then("the drawing resources and sheet tree are displayed")]
#[then("the browser displays drawing resources and the sheet tree")]
#[then("its drawing resources and sheet tree remain visible")]
#[then("the unfiltered drawing browser tree is displayed")]
#[then("the unfiltered drawing browser tree is displayed in the floating panel")]
#[then("the unfiltered tree is restored")]
fn tree_is_shown(world: &mut BddWorld) {
    tree::expect_rows(world, &[RESOURCES, SHEET], true);
}

#[given("the drawing browser branches are expanded")]
#[given("the browser has expanded branches containing nested entries")]
#[given("the sheet and drawing resources branches are expanded in the browser")]
fn branches_start_open(world: &mut BddWorld) {
    resources_start_open(world);
    sheet_starts_open(world);
}

fn resources_start_open(world: &mut BddWorld) {
    tree::set_open(world, [RESOURCES, FORMATS], true);
}

#[given("the sheet branch is expanded in the drawing browser")]
fn sheet_starts_open(world: &mut BddWorld) {
    tree::set_open(world, [SHEET, TITLE], true);
}

#[given("the nested title block branch is expanded")]
fn title_starts_open(world: &mut BddWorld) {
    tree::set_open(world, [TITLE, FIELDS], true);
}

#[then("the nested title block branch appears expanded")]
fn title_is_open(world: &mut BddWorld) {
    tree::expect_rows(world, &[TITLE, FIELDS], true);
}

#[when("the user opens the drawing browser menu")]
#[when("I open the drawing browser menu")]
fn open_menu(world: &mut BddWorld) {
    tree::open_browser_menu(world);
}

#[then("the drawing resources and sheet remain visible as collapsed branches")]
#[then("their nested entries are hidden")]
fn branches_are_folded(world: &mut BddWorld) {
    tree_is_shown(world);
    tree::expect_rows(world, &[FORMATS, BORDER, TITLE], false);
}

#[then("nested entries under the drawing resources and sheet are displayed")]
fn branches_are_open(world: &mut BddWorld) {
    tree::expect_rows(world, &[FORMATS, BORDER, TITLE], true);
}

#[then("the drawing sheet remains visible")]
#[then("the drawing sheet remains displayed")]
#[then("the drawing remains visible in the remaining workspace")]
#[then("the drawing remains visible behind the browser")]
#[then("the drawing sheet remains visible behind the browser")]
#[then("the drawing sheet remains visible to its left")]
#[then("the drawing sheet remains visible to its right")]
fn sheet_is_shown(world: &mut BddWorld) {
    expect_sheet(world);
}

/// The drawing in front is the one of these scenarios.
pub(in crate::steps) fn has_blank_drawing(world: &BddWorld) -> bool {
    // The list has the name of the file or the display name that the file contains.
    let is_blank = |name: &str| DRAWING_NAMES.iter().any(|it| name.starts_with(it));
    let open = ops::list_documents(world);
    open.iter().any(|it| it.active && is_blank(&it.name))
}

/// The view shows the light sheet of the active drawing.
pub(in crate::steps) fn expect_sheet(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
    let view = layout::view_place(world);
    view_colors::expect_paper(world, view);
}

#[then("matching border entries are displayed beneath their respective parent branches")]
#[then("the filtered tree shows the matching sheet border")]
#[then("the filtered tree shows the matching border resource under its parent branches")]
fn borders_are_found(world: &mut BddWorld) {
    tree_is_shown(world);
    expect_borders(world, 2);
}

/// The resources and the sheet each have a border.
fn expect_borders(world: &BddWorld, wanted: usize) {
    eventually("rows of the borders", || {
        let count = tree::count_rows(world, BORDER);
        let message = || format!("expected {wanted}, got {count}");
        (count == wanted).then_some(()).ok_or_else(message)
    });
}

#[then("unrelated browser entries are hidden")]
fn others_are_hidden(world: &mut BddWorld) {
    tree::expect_rows(world, &[FORMATS, TITLE, FIELDS], false);
}

/// The row of the sheet is below the row of the resources, thus it is the last one.
#[when("the user selects the sheet border entry in the drawing browser")]
#[when("I select the sheet border entry in the drawing browser")]
fn choose_border(world: &mut BddWorld) {
    tree::choose(world, BORDER);
}

#[then("the border entry is highlighted in the browser")]
fn border_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, BORDER, true);
}

#[when("the user selects the sheet title block entry in the drawing browser")]
#[when("I select the sheet title block entry in the drawing browser")]
fn choose_title(world: &mut BddWorld) {
    tree::choose(world, TITLE);
}

#[then("the title block entry is highlighted in the browser")]
fn title_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, TITLE, true);
}

#[then("the border entry is no longer highlighted as the active selection")]
fn border_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, BORDER, false);
}

#[when("the user selects the expansion control beside the sheet branch")]
#[when("I select the expansion control beside the sheet branch")]
#[when("the user selects the expansion control beside the sheet branch again")]
#[when("I select the expansion control beside the sheet branch again")]
fn fold_sheet(world: &mut BddWorld) {
    tree::click_arrow(world, SHEET);
}

#[then("the sheet branch collapses and its child entries are hidden")]
fn sheet_is_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &[SHEET], true);
    tree::expect_rows(world, &[TITLE], false);
    expect_borders(world, 1);
}

#[then("the sheet branch expands and its child entries are displayed")]
fn sheet_is_open(world: &mut BddWorld) {
    tree::expect_rows(world, &[SHEET, TITLE], true);
    expect_borders(world, 2);
}

#[then("the drawing resources branch remains expanded")]
fn resources_stay_open(world: &mut BddWorld) {
    tree::expect_rows(world, &[RESOURCES, FORMATS], true);
}

#[given("the drawing resources branch is collapsed in the browser")]
fn resources_start_folded(world: &mut BddWorld) {
    tree::set_open(world, [RESOURCES, FORMATS], false);
}

#[then("the drawing resources branch is collapsed in the browser")]
fn resources_are_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &[RESOURCES], true);
    tree::expect_rows(world, &[FORMATS], false);
}
