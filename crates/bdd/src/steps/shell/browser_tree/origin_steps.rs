// SPDX-License-Identifier: GPL-2.0-only
//! The menus of the origin rows, and the arrow keys that move between them.

use super::{tree, view_colors};
use crate::{
    steps::{
        expect,
        shell::{
            click_free_space,
            live_controls::{await_control, click, expect_mark},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The menu is the only place where the window tells if an origin item stays in the view.
fn expect_visibility(world: &mut BddWorld, row: &str, on: bool) {
    tree::open_menu(world, row);
    expect_mark(world, "Visibility", on);
    tree::close_menus(world);
}

#[given("the Origin branch is expanded with its origin planes hidden")]
#[given("the Origin branch is expanded and its planes are hidden")]
#[given("the YZ origin plane is not visible in the viewport")]
#[given("the origin plane is not persistently visible")]
#[given("the YZ origin plane is hidden and its browser row is visible")]
fn plane_starts_hidden(world: &mut BddWorld) {
    tree::expect_rows(world, &tree::origin_rows(), true);
    expect_visibility(world, "YZ Plane", false);
    click_free_space(world);
}

#[given("the Origin branch is expanded and the X Axis is hidden")]
fn axis_starts_hidden(world: &mut BddWorld) {
    tree::expect_rows(world, &tree::origin_rows(), true);
    expect_visibility(world, "X Axis", false);
    click_free_space(world);
}

#[when("I select the YZ Plane row")]
#[when("I select the YZ Plane row in the model browser")]
fn choose_plane(world: &mut BddWorld) {
    tree::choose(world, "YZ Plane");
}

#[then("the plane highlight is cleared and the shaded solid remains visible")]
fn only_solid_stays(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", false);
    view_colors::expect_blue(world, false);
    expect::solid_visible(world);
}

#[when("I right-click the YZ Plane row again")]
fn menu_of_plane(world: &mut BddWorld) {
    tree::open_menu(world, "YZ Plane");
}

#[then("the context menu offers Visibility and New Sketch")]
fn plane_menu(world: &mut BddWorld) {
    for row in ["Visibility", "New Sketch"] {
        let _ = await_control(world, "list item", row);
    }
}

#[when("I choose Visibility and click empty viewport space")]
#[when("the user chooses Visibility and clicks empty viewport space")]
fn visibility_and_click(world: &mut BddWorld) {
    click(world, "list item", "Visibility");
    click_free_space(world);
}

#[then("the plane remains visible as a translucent plane beside the block")]
fn plane_stays(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", false);
    expect_visibility(world, "YZ Plane", true);
    expect::solid_visible(world);
}

#[then("the plane is hidden and the block remains visible")]
fn plane_is_hidden(world: &mut BddWorld) {
    expect_visibility(world, "YZ Plane", false);
    expect::solid_visible(world);
}

#[when("I right-click the X Axis row")]
#[when("the user right-clicks the X Axis row")]
#[when("I right-click the X Axis row again")]
#[when("the user right-clicks the X Axis row again")]
fn menu_of_axis(world: &mut BddWorld) {
    tree::open_menu(world, "X Axis");
}

#[then("the row is highlighted and the axis is highlighted in blue in the viewport")]
fn axis_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "X Axis", true);
    view_colors::expect_blue(world, true);
}

#[then("Visibility is unchecked and Auto Resize is checked in the context menu")]
fn axis_marks(world: &mut BddWorld) {
    expect_mark(world, "Visibility", false);
    expect_mark(world, "Auto-Resize", true);
}

#[then("the axis remains visible as a line beside the block")]
fn axis_stays(world: &mut BddWorld) {
    expect_visibility(world, "X Axis", true);
    expect::solid_visible(world);
}

#[then("the axis is hidden and the block remains visible")]
fn axis_is_hidden(world: &mut BddWorld) {
    expect_visibility(world, "X Axis", false);
    expect::solid_visible(world);
}

#[then("its context menu offers Copy, Measure, Create Note and Visibility")]
fn point_menu(world: &mut BddWorld) {
    for row in ["Copy", "Measure", "Create Note", "Visibility"] {
        let _ = await_control(world, "list item", row);
    }
}

#[then("the menu offers Relationships")]
fn menu_has_relationships(world: &mut BddWorld) {
    let _ = await_control(world, "list item", "Relationships");
}

fn press(world: &mut BddWorld, key: &str) {
    world.tap_key(key).expect("press an arrow key");
}

#[when("I press Down Arrow")]
fn press_down(world: &mut BddWorld) {
    press(world, "Down");
}

#[when("I press Up Arrow")]
fn press_up(world: &mut BddWorld) {
    press(world, "Up");
}

#[when("I press Left Arrow")]
#[when("the user presses Left Arrow")]
#[when("I press Left Arrow again")]
#[when("the user presses Left Arrow again")]
fn press_left(world: &mut BddWorld) {
    press(world, "Left");
}

#[when("I press Right Arrow")]
#[when("the user presses Right Arrow")]
#[when("I press Right Arrow again")]
#[when("the user presses Right Arrow again")]
fn press_right(world: &mut BddWorld) {
    press(world, "Right");
}

#[then("the XZ Plane row is selected and the XZ plane is highlighted")]
fn next_plane_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "XZ Plane", true);
    view_colors::expect_blue(world, true);
}

#[then("the YZ plane highlight is removed")]
fn plane_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", false);
}

#[then("the YZ Plane row is selected and the YZ plane is highlighted again")]
#[then("the YZ Plane row is selected and the YZ plane is highlighted")]
fn plane_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "YZ Plane", true);
    view_colors::expect_blue(world, true);
}

#[then("the Origin parent row is selected and the plane highlight is removed")]
fn folder_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Origin", true);
    view_colors::expect_blue(world, false);
}

#[then("the Origin branch collapses and its children are hidden")]
fn branch_folds(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::origin_rows(), false);
}

#[then("the Origin branch expands and its children are visible")]
fn branch_opens(world: &mut BddWorld) {
    tree::expect_rows(world, &tree::origin_rows(), true);
}

#[when("I right-click the Origin folder")]
fn menu_of_origin(world: &mut BddWorld) {
    tree::open_menu(world, "Origin");
}

#[when("I choose Collapse All Children")]
fn choose_collapse(world: &mut BddWorld) {
    click(world, "list item", "Collapse All Children");
}

#[when("I choose Show Input from the sketch row context menu")]
#[when("the user chooses Show Input from the sketch row context menu")]
fn show_input(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch", "Show Input");
}

#[then("the XY plane row is selected in the model browser")]
fn input_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "XY Plane", true);
}

#[then("the XY plane is highlighted in blue in the viewport")]
fn input_is_blue(world: &mut BddWorld) {
    view_colors::expect_blue(world, true);
}
