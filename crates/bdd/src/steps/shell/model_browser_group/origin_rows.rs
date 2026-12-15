// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `origin_rows` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the Origin branch is expanded with its origin planes hidden")]
#[given("the Origin branch is expanded and its planes are hidden")]
fn origin_open(world: &mut BddWorld) {
    step_op(world, "mb.origin", "origin_open");
}

#[given("the YZ origin plane is not visible in the viewport")]
#[given("the origin plane is not persistently visible")]
fn yz_hidden(world: &mut BddWorld) {
    step_op(world, "mb.origin", "yz_hidden");
}

#[given("the YZ origin plane is hidden and its browser row is visible")]
fn yz_hidden_oblique(world: &mut BddWorld) {
    step_op(world, "mb.origin", "yz_hidden_oblique");
}

#[when("I select the YZ Plane row")]
#[when("the user selects the YZ Plane row")]
#[when("I select the YZ Plane row in the model browser")]
#[when("the user selects the YZ Plane row in the model browser")]
fn select_yz(world: &mut BddWorld) {
    step_op(world, "mb.origin", "select_yz");
}

#[given("the YZ Plane row is selected and its plane is highlighted")]
fn yz_selected(world: &mut BddWorld) {
    step_op(world, "mb.origin", "yz_selected");
}

#[then("the row is highlighted")]
fn row_lit(world: &mut BddWorld) {
    step_check(world, "mb.origin", "row_lit");
}

#[then("the plane appears as a translucent blue rectangle in the viewport")]
#[then("the YZ plane is highlighted in the viewport")]
fn yz_tinted(world: &mut BddWorld) {
    step_check(world, "mb.origin", "yz_tinted");
}

#[then("the temporary plane highlight disappears")]
fn yz_cleared(world: &mut BddWorld) {
    step_check(world, "mb.origin", "yz_cleared");
}

#[then("the plane highlight disappears and the block remains visible")]
#[then("the plane highlight is cleared and the shaded solid remains visible")]
fn plane_gone_block_stays(world: &mut BddWorld) {
    step_check(world, "mb.origin", "plane_gone_block_stays");
}

#[when("I right-click the YZ Plane row again")]
#[when("the user right-clicks the YZ Plane row again")]
fn right_click_yz(world: &mut BddWorld) {
    step_op(world, "mb.origin", "right_click_yz");
}

#[then("the context menu offers Visibility and New Sketch")]
fn plane_menu(world: &mut BddWorld) {
    step_check(world, "mb.origin", "plane_menu");
}

#[when("I choose Visibility and click empty viewport space")]
#[when("the user chooses Visibility and clicks empty viewport space")]
fn visibility_and_click(world: &mut BddWorld) {
    step_op(world, "mb.origin", "visibility_and_click");
}

#[then("the plane remains visible as a translucent plane beside the block")]
fn plane_stays(world: &mut BddWorld) {
    step_check(world, "mb.origin", "plane_stays");
}

#[then("the plane is hidden and the block remains visible")]
fn plane_hidden(world: &mut BddWorld) {
    step_check(world, "mb.origin", "plane_hidden");
}

#[given("the Origin branch is expanded and the X Axis is hidden")]
fn x_axis_hidden(world: &mut BddWorld) {
    step_op(world, "mb.origin", "x_axis_hidden");
}

#[when("I right-click the X Axis row")]
#[when("the user right-clicks the X Axis row")]
#[when("I right-click the X Axis row again")]
#[when("the user right-clicks the X Axis row again")]
fn right_click_axis(world: &mut BddWorld) {
    step_op(world, "mb.origin", "right_click_axis");
}

#[then("the row is highlighted and the axis is highlighted in blue in the viewport")]
fn axis_lit(world: &mut BddWorld) {
    step_check(world, "mb.origin", "axis_lit");
}

#[then("Visibility is unchecked and Auto Resize is checked in the context menu")]
fn axis_menu_marks(world: &mut BddWorld) {
    step_check(world, "mb.origin", "axis_menu_marks");
}

#[then("the axis remains visible as a line beside the block")]
fn axis_stays(world: &mut BddWorld) {
    step_check(world, "mb.origin", "axis_stays");
}

#[then("the axis is hidden and the block remains visible")]
fn axis_hidden(world: &mut BddWorld) {
    step_check(world, "mb.origin", "axis_hidden");
}

#[then("its context menu offers Copy, Measure, Create Note and Visibility")]
fn point_rows(world: &mut BddWorld) {
    step_check(world, "mb.origin", "point_rows");
}

#[then("the menu offers Relationships")]
fn relationships_row(world: &mut BddWorld) {
    step_check(world, "mb.origin", "relationships_row");
}

#[when("I press Down Arrow")]
fn press_down(world: &mut BddWorld) {
    step_op(world, "mb.origin", "press_down");
}

#[when("I press Up Arrow")]
fn press_up(world: &mut BddWorld) {
    step_op(world, "mb.origin", "press_up");
}

#[when("I press Left Arrow")]
#[when("the user presses Left Arrow")]
#[when("I press Left Arrow again")]
#[when("the user presses Left Arrow again")]
fn press_left(world: &mut BddWorld) {
    step_op(world, "mb.origin", "press_left");
}

#[when("I press Right Arrow")]
#[when("the user presses Right Arrow")]
#[when("I press Right Arrow again")]
#[when("the user presses Right Arrow again")]
fn press_right(world: &mut BddWorld) {
    step_op(world, "mb.origin", "press_right");
}

#[when("I press Shift and Down Arrow together")]
#[when("the user presses Shift and Down Arrow together")]
#[when("I press Shift and Down Arrow together again")]
#[when("the user presses Shift and Down Arrow together again")]
fn press_shift_down(world: &mut BddWorld) {
    step_op(world, "mb.origin", "press_shift_down");
}

#[then("the XZ Plane row is selected and the XZ plane is highlighted")]
#[then("the XZ Plane row is selected and its plane is highlighted")]
fn xz_chosen(world: &mut BddWorld) {
    step_check(world, "mb.origin", "xz_chosen");
}

#[then("the YZ plane highlight is removed")]
#[then("the YZ plane is no longer highlighted")]
fn yz_gone(world: &mut BddWorld) {
    step_check(world, "mb.origin", "yz_gone");
}

#[then("the YZ Plane row is selected and the YZ plane is highlighted again")]
#[then("the YZ Plane row is selected and the YZ plane is highlighted")]
fn yz_chosen(world: &mut BddWorld) {
    step_check(world, "mb.origin", "yz_chosen");
}

#[then("the XY Plane row is selected and its plane is highlighted")]
fn xy_chosen(world: &mut BddWorld) {
    step_check(world, "mb.origin", "xy_chosen");
}

#[then("the XZ plane is no longer highlighted")]
fn xz_gone(world: &mut BddWorld) {
    step_check(world, "mb.origin", "xz_gone");
}

#[then("the Origin parent row is selected and the plane highlight is removed")]
fn parent_chosen(world: &mut BddWorld) {
    step_check(world, "mb.origin", "parent_chosen");
}

#[then("the Origin branch collapses and its children are hidden")]
fn branch_folds(world: &mut BddWorld) {
    step_check(world, "mb.origin", "branch_folds");
}

#[then("the Origin branch expands and its children are visible")]
fn branch_opens(world: &mut BddWorld) {
    step_check(world, "mb.origin", "branch_opens");
}

#[when("I right-click the Origin folder")]
#[when("the user right-clicks the Origin folder")]
fn right_click_origin(world: &mut BddWorld) {
    step_op(world, "mb.origin", "right_click_origin");
}

#[when("I choose Collapse All Children")]
#[when("the user chooses Collapse All Children")]
fn choose_collapse(world: &mut BddWorld) {
    step_op(world, "mb.origin", "choose_collapse");
}

#[when("I choose Show Input from the sketch row context menu")]
#[when("the user chooses Show Input from the sketch row context menu")]
fn show_input(world: &mut BddWorld) {
    step_op(world, "mb.origin", "show_input");
}

#[then("the XY plane row is selected in the model browser")]
fn xy_row_lit(world: &mut BddWorld) {
    step_check(world, "mb.origin", "xy_row_lit");
}

#[then("the XY plane is highlighted in blue in the viewport")]
fn xy_tinted(world: &mut BddWorld) {
    step_check(world, "mb.origin", "xy_tinted");
}
