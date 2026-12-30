// SPDX-License-Identifier: GPL-2.0-only
//! The menus of the rows, and the menu and the display preferences of the browser.

use super::{tree, view_colors};
use crate::{
    steps::{
        expect,
        shell::{
            click_free_space,
            live_controls::{
                await_control, await_menu_row, center, click_menu_row, eventually, expect_mark,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const PREFERENCES: [&str; 3] = [
    "Show Extended Names",
    "Hide Work Features",
    "Design View Expansion",
];
/// A menu starts at the pointer, thus not farther than this from the center of its row.
const NEAR: i16 = 24;

#[when("the user right-clicks the YZ Plane row")]
#[when("the user right-clicks the YZ Plane row again")]
fn menu_of_plane(world: &mut BddWorld) {
    tree::open_menu(world, "YZ Plane");
}

#[when("the user right-clicks the Y Axis row")]
fn menu_of_axis(world: &mut BddWorld) {
    tree::open_menu(world, "Y Axis");
}

#[when("the user right-clicks the Center Point row")]
fn menu_of_point(world: &mut BddWorld) {
    tree::open_menu(world, tree::POINT);
}

#[when("the user right-clicks Origin")]
#[when("the user right-clicks the Origin folder")]
fn menu_of_origin(world: &mut BddWorld) {
    tree::open_menu(world, "Origin");
}

#[when("the user right-clicks Solid Bodies")]
#[when("the user right-clicks the Solid Bodies folder")]
#[when("the user right-clicks the Solid Bodies folder again")]
fn menu_of_bodies(world: &mut BddWorld) {
    tree::open_menu(world, "Solid Bodies");
}

#[when("the user right-clicks the extrusion row")]
#[when("the user right-clicks the extrusion feature in the browser")]
fn menu_of_extrusion(world: &mut BddWorld) {
    tree::open_menu(world, "Extrusion");
}

#[then("a context menu opens beside the plane row")]
#[then("a context menu opens beside the axis row")]
#[then("a context menu opens beside the point row")]
#[then("a context menu opens beside the feature row")]
#[then("a context menu opens beside the sketch row")]
fn menu_is_beside(world: &mut BddWorld, step: &Step) {
    let rows = [
        ("sketch", "Sketch"),
        ("plane", "YZ Plane"),
        ("axis", "Y Axis"),
        ("point", tree::POINT),
        ("feature", "Extrusion"),
    ];
    let named = rows.iter().find(|it| step.value.contains(it.0));
    let row = center(&tree::row(world, named.expect("a kind of row").1));
    let menu = await_control(world, "menu", "Menu").bounds;
    let [x, y, ..] = menu.expect("a menu on the screen");
    let is_near = x.abs_diff(row[0]) < NEAR as u16 && y.abs_diff(row[1]) < NEAR as u16;
    assert!(is_near, "menu: expected it near {row:?}, got {menu:?}");
}

#[then("its context menu offers Expand All Children and collapses All Children")]
#[then("the context menu offers Expand All Children and collapses All Children")]
#[then("its context menu offers Expand All Children and Collapse All Children")]
fn menu_has_folds(world: &mut BddWorld) {
    for row in ["Expand All Children", "Collapse All Children"] {
        let _ = await_menu_row(world, row);
    }
}

#[then("its context menu offers Visibility, Expand All Children and collapses All Children")]
#[then("its context menu offers Visibility, Expand All Children and Collapse All Children")]
fn menu_has_visibility(world: &mut BddWorld) {
    let _ = await_menu_row(world, "Visibility");
    menu_has_folds(world);
}

#[then("Auto-Resize is checked in this session")]
fn resize_is_checked(world: &mut BddWorld) {
    expect_mark(world, "Auto-Resize", true);
}

#[then("Visibility is not checked")]
fn visibility_is_off(world: &mut BddWorld) {
    expect_mark(world, "Visibility", false);
}

#[when("the user chooses Expand All Children")]
fn choose_expand(world: &mut BddWorld) {
    click_menu_row(world, "Expand All Children");
}

#[when("the user chooses Collapse All Children")]
fn choose_collapse(world: &mut BddWorld) {
    click_menu_row(world, "Collapse All Children");
}

#[when("the user right-clicks Origin and chooses Collapse All Children")]
fn collapse_origin(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Origin", "Collapse All Children");
}

#[when("the user right-clicks Solid Bodies and chooses Collapse All Children")]
fn collapse_bodies(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Solid Bodies", "Collapse All Children");
}

#[when("the user right-clicks Solid Bodies and chooses Expand All Children")]
fn expand_bodies(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Solid Bodies", "Expand All Children");
}

#[given("the Solid Bodies folder is collapsed in the model browser")]
fn bodies_start_folded(world: &mut BddWorld) {
    tree::expect_rows(world, &["Solid Bodies"], true);
    body_is_listed(world, false);
}

/// The caption of the folder has the number of bodies, and each body is named Solid.
fn body_is_listed(world: &BddWorld, shown: bool) {
    tree::expect_rows(world, &["Solid"], shown);
}

#[given("the Solid Bodies folder shows the body, its extrusion and nested sketch")]
fn bodies_start_open(world: &mut BddWorld) {
    expand_bodies(world);
    body_has_rows(world);
}

#[then("the folder displays the body row")]
#[then("the body row remains visible under the folder")]
#[then("the body row remains visible beneath the folder")]
fn body_is_shown(world: &mut BddWorld) {
    body_is_listed(world, true);
}

#[then("the body displays its extrusion and underlying sketch as nested rows")]
#[then("the body's extrusion and nested sketch rows are visible again")]
fn body_has_rows(world: &mut BddWorld) {
    body_is_listed(world, true);
    expect_twice(world, true);
}

#[then("the extrusion and sketch rows under the body are hidden")]
#[then("the extrusion and sketch rows beneath that body are hidden")]
fn body_has_no_rows(world: &mut BddWorld) {
    expect_twice(world, false);
}

/// The Features branch has the same rows, thus an open body shows each name two times.
fn expect_twice(world: &BddWorld, twice: bool) {
    eventually("rows below the body", || {
        let counts = ["Extrusion", "Sketch"].map(|it| tree::count_rows(world, it));
        let message = || format!("expected twice = {twice}, got {counts:?}");
        let is_right = counts.iter().all(|it| (*it == 2) == twice);
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then("the row is highlighted and the block edges are highlighted in blue")]
#[then("the extrusion row and the solid edges are highlighted")]
#[then("the extrusion row and solid edges remain highlighted")]
fn feature_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Extrusion", true);
    view_colors::expect_edges(world, true);
}

#[when("the user dismisses the menu and clicks empty viewport space")]
fn close_and_click(world: &mut BddWorld) {
    tree::close_menus(world);
    click_free_space(world);
}

#[then("the context menu and blue edge highlighting disappear")]
fn feature_is_free(world: &mut BddWorld) {
    expect::menu_open(world, false);
    view_colors::expect_edges(world, false);
}

#[when("the user opens the model browser menu and chooses Collapse All")]
fn collapse_all(world: &mut BddWorld) {
    tree::open_browser_menu(world);
    click_menu_row(world, "Collapse All");
}

#[when("the user opens the model browser menu and chooses Expand All")]
fn expand_all(world: &mut BddWorld) {
    tree::open_browser_menu(world);
    click_menu_row(world, "Expand All");
}

#[given("Show Extended Names is disabled in the model browser display preferences")]
#[given("the Hide Work Features display preference is disabled")]
#[given("Hide Work Features is unchecked in browser Display Preferences")]
#[given("Design View Expansion is unchecked in the browser Display Preferences menu")]
fn preference_is_off(world: &mut BddWorld, step: &Step) {
    let named = PREFERENCES.iter().find(|it| step.value.contains(**it));
    tree::open_preferences(world);
    expect_mark(world, named.expect("a known preference"), false);
    tree::close_menus(world);
}

#[when("the user enables Show Extended Names from the browser display preferences")]
#[when("the user enables Hide Work Features in the browser display preferences")]
fn enable_preference(world: &mut BddWorld, step: &Step) {
    let named = PREFERENCES.iter().find(|it| step.value.contains(**it));
    tree::close_menus(world);
    tree::open_preferences(world);
    click_menu_row(world, named.expect("a known preference"));
}

#[when("the user reopens the browser display preferences")]
#[when("the user opens the browser display preferences")]
#[when("the user reopens browser Display Preferences")]
#[when("I reopen the Display Preferences menu")]
#[when("the user reopens the Display Preferences menu")]
fn show_preferences(world: &mut BddWorld) {
    tree::close_menus(world);
    tree::open_preferences(world);
}

#[when("the user chooses Show Extended Names again")]
fn names_again(world: &mut BddWorld) {
    tree::choose_preference(world, PREFERENCES[0]);
}

#[when("the user disables Hide Work Features")]
#[when("the user selects Hide Work Features")]
#[when("the user selects Hide Work Features again")]
fn switch_work_features(world: &mut BddWorld) {
    tree::choose_preference(world, PREFERENCES[1]);
}

/// The step before can leave the menu closed.
#[when("I choose Design View Expansion")]
#[when("the user chooses Design View Expansion")]
#[when("I choose Design View Expansion again")]
#[when("the user chooses Design View Expansion again")]
fn choose_expansion(world: &mut BddWorld) {
    tree::close_menus(world);
    tree::open_preferences(world);
    click_menu_row(world, PREFERENCES[2]);
}

#[then("Design View Expansion is checked")]
fn expansion_is_on(world: &mut BddWorld) {
    expect_mark(world, PREFERENCES[2], true);
}

#[then("Design View Expansion is unchecked")]
fn expansion_is_off(world: &mut BddWorld) {
    expect_mark(world, PREFERENCES[2], false);
}

#[then("the Origin branch is absent from the model browser")]
#[then("the Origin branch is hidden from the browser")]
fn origin_is_absent(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], false);
}

#[then("the extrusion row includes its new-solid operation and 20 mm extent after its name")]
fn name_is_long(world: &mut BddWorld) {
    let name = tree::row(world, "Extrusion").name.to_lowercase();
    let has_all = name.contains("new solid") && name.contains("20");
    assert!(has_all, "expected the operation and 20 mm, got {name:?}");
}

#[then("the extrusion row returns to its shorter name")]
fn name_is_short(world: &mut BddWorld) {
    eventually("short name", || {
        let name = tree::row(world, "Extrusion").name;
        let message = || format!("expected only the name, got {name:?}");
        (!name.contains('(')).then_some(()).ok_or_else(message)
    });
}
