// SPDX-License-Identifier: GPL-2.0-only
//! The browser menu, and the display preferences while a sketch is open.

use super::tree;
use crate::{
    steps::shell::live_controls::{click_menu_row, expect_mark},
    world::BddWorld,
};
use cucumber::{given, then, when};

const REPRESENTATIONS: &str = "Auto expand Representations Folder on Open";

#[when("the user opens the model browser menu")]
#[when("I open the model browser menu")]
#[when("the user opens the browser header menu")]
fn open_menu(world: &mut BddWorld) {
    tree::open_browser_menu(world);
}

#[when("the user chooses Collapse All")]
#[when("I choose Collapse All")]
fn collapse_all(world: &mut BddWorld) {
    click_menu_row(world, "Collapse All");
}

#[when("the user chooses Expand All")]
#[when("I choose Expand All")]
fn expand_all(world: &mut BddWorld) {
    click_menu_row(world, "Expand All");
}

#[given("some browser branches are expanded")]
fn some_branches_are_open(world: &mut BddWorld) {
    if let Ok(model_tab) = crate::steps::shell::live_controls::control(world, "tab", "Model")
        && !model_tab.checked
    {
        crate::steps::shell::live_controls::click(world, "tab", "Model");
    }
    // A query of the scenario before filters the tree of the next document too.
    super::search::start_closed(world);
    if world.find_widget("YZ Plane").is_err() {
        open_menu(world);
        expand_all(world);
    }
    nested_rows_are_shown(world);
}

#[then("nested browser rows are displayed")]
fn nested_rows_are_shown(world: &mut BddWorld) {
    tree::expect_rows(world, &["YZ Plane", "Extrusion", "Sketch"], true);
}

#[then("the expanded branches collapse to their parent rows")]
fn branches_are_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin", "Features"], true);
    tree::expect_rows(world, &["YZ Plane", "Extrusion", "Sketch"], false);
}

#[given("Auto expand Representations Folder on Open is enabled for the captured session")]
fn representations_open(world: &mut BddWorld) {
    tree::open_preferences(world);
    expect_mark(world, REPRESENTATIONS, true);
    tree::close_menus(world);
}

#[then("Auto expand Representations Folder on Open is checked")]
fn representations_are_on(world: &mut BddWorld) {
    expect_mark(world, REPRESENTATIONS, true);
}

#[when("the user expands Display Preferences")]
fn open_preferences(world: &mut BddWorld) {
    click_menu_row(world, "Display Preferences");
    tree::expect_menu(world, &["Show Extended Names"]);
}

#[then(
    "the submenu offers Hide UCS, Hide Work Features, Hide Notes, Hide Documents and Hide Warnings"
)]
fn rows_that_hide(world: &mut BddWorld) {
    let rows = [
        "Hide UCS",
        "Hide Work Features",
        "Hide Notes",
        "Hide Documents",
        "Hide Warnings",
    ];
    tree::expect_menu(world, &rows);
}

#[then("it offers Show Extended Names and Hide Blue Dot Indicator")]
fn rows_for_names(world: &mut BddWorld) {
    tree::expect_menu(world, &["Show Extended Names", "Hide Blue Dot Indicator"]);
}

#[then("it offers Auto expand Representations Folder on Open and Design View Expansion")]
fn rows_for_folders(world: &mut BddWorld) {
    tree::expect_menu(world, &[REPRESENTATIONS, "Design View Expansion"]);
}

#[then("Hide Work Features is checked")]
fn work_features_are_off(world: &mut BddWorld) {
    expect_mark(world, "Hide Work Features", true);
}

#[given("the model browser shows an expanded Origin branch and other document entries")]
#[given("the model browser shows an expanded Origin branch")]
#[then("the Origin branch expands and its child entries are displayed")]
fn origin_is_open(world: &mut BddWorld) {
    tree::expect_rows(world, &tree::origin_rows(), true);
    other_rows_stay(world);
}

#[when("the user selects the expansion control beside Origin")]
#[when("the user selects the expansion control beside Origin again")]
fn fold_origin(world: &mut BddWorld) {
    tree::click_arrow(world, "Origin");
}

#[then("the Origin branch collapses and its child entries are hidden")]
fn origin_is_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::origin_rows(), false);
}

#[then("the other document entries remain visible in the browser")]
#[then("the other document entries remain visible")]
fn other_rows_stay(world: &mut BddWorld) {
    tree::expect_rows(world, &["Solid Bodies", "Features"], true);
}

#[when("the user selects the X Axis entry in the browser")]
fn choose_axis(world: &mut BddWorld) {
    tree::choose(world, "X Axis");
}

#[then("the X Axis entry is highlighted in the browser")]
fn axis_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "X Axis", true);
}
