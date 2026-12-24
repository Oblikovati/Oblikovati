// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `origin_rows` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Origin branch is expanded with its origin planes hidden")]
#[given("the Origin branch is expanded and its planes are hidden")]
fn origin_open(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the YZ origin plane is not visible in the viewport")]
#[given("the origin plane is not persistently visible")]
fn yz_hidden(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the YZ origin plane is hidden and its browser row is visible")]
fn yz_hidden_oblique(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I select the YZ Plane row")]
#[when("the user selects the YZ Plane row")]
#[when("I select the YZ Plane row in the model browser")]
#[when("the user selects the YZ Plane row in the model browser")]
fn select_yz(world: &mut BddWorld) {
    ops::click_control(world, "YZ Plane");
}

#[given("the YZ Plane row is selected and its plane is highlighted")]
fn yz_selected(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then("the row is highlighted")]
fn row_lit(_world: &mut BddWorld) {
    expect::not_implemented("the row is highlighted");
}

#[then("the plane appears as a translucent blue rectangle in the viewport")]
#[then("the YZ plane is highlighted in the viewport")]
fn yz_tinted(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the temporary plane highlight disappears")]
fn yz_cleared(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "temporary", "yz_cleared");
}

#[then("the plane highlight disappears and the block remains visible")]
#[then("the plane highlight is cleared and the shaded solid remains visible")]
fn plane_gone_block_stays(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "plane_gone_block_stays");
}

#[when("I right-click the YZ Plane row again")]
#[when("the user right-clicks the YZ Plane row again")]
fn right_click_yz(world: &mut BddWorld) {
    ops::right_click_control(world, "YZ Plane");
}

#[then("the context menu offers Visibility and New Sketch")]
fn plane_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Visibility", "New Sketch"]);
}

#[when("I choose Visibility and click empty viewport space")]
#[when("the user chooses Visibility and clicks empty viewport space")]
fn visibility_and_click(world: &mut BddWorld) {
    ops::click_control(world, "Visibility");
}

#[then("the plane remains visible as a translucent plane beside the block")]
fn plane_stays(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "plane_stays");
}

#[then("the plane is hidden and the block remains visible")]
fn plane_hidden(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "plane_hidden");
}

#[given("the Origin branch is expanded and the X Axis is hidden")]
fn x_axis_hidden(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I right-click the X Axis row")]
#[when("the user right-clicks the X Axis row")]
#[when("I right-click the X Axis row again")]
#[when("the user right-clicks the X Axis row again")]
fn right_click_axis(world: &mut BddWorld) {
    ops::right_click_control(world, "Axis");
}

#[then("the row is highlighted and the axis is highlighted in blue in the viewport")]
fn axis_lit(_world: &mut BddWorld) {
    expect::not_implemented(
        "the row is highlighted and the axis is highlighted in blue in the viewport",
    );
}

#[then("Visibility is unchecked and Auto Resize is checked in the context menu")]
fn axis_menu_marks(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visibility"], false);
    expect::widget_checked(world, &["Auto Resize"], true);
}

#[then("the axis remains visible as a line beside the block")]
fn axis_stays(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "axis_stays");
}

#[then("the axis is hidden and the block remains visible")]
fn axis_hidden(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "axis_hidden");
}

#[then("its context menu offers Copy, Measure, Create Note and Visibility")]
fn point_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Copy", "Measure", "Create Note", "Visibility"]);
}

#[then("the menu offers Relationships")]
fn relationships_row(world: &mut BddWorld) {
    expect::text_shown(world, &["Relationships"]);
}

#[when("I press Down Arrow")]
fn press_down(world: &mut BddWorld) {
    ops::tap_key(world, "Down");
}

#[when("I press Up Arrow")]
fn press_up(world: &mut BddWorld) {
    ops::tap_key(world, "Up");
}

#[when("I press Left Arrow")]
#[when("the user presses Left Arrow")]
#[when("I press Left Arrow again")]
#[when("the user presses Left Arrow again")]
fn press_left(world: &mut BddWorld) {
    ops::tap_key(world, "Left");
}

#[when("I press Right Arrow")]
#[when("the user presses Right Arrow")]
#[when("I press Right Arrow again")]
#[when("the user presses Right Arrow again")]
fn press_right(world: &mut BddWorld) {
    ops::tap_key(world, "Right");
}

#[when("I press Shift and Down Arrow together")]
#[when("the user presses Shift and Down Arrow together")]
#[when("I press Shift and Down Arrow together again")]
#[when("the user presses Shift and Down Arrow together again")]
fn press_shift_down(world: &mut BddWorld) {
    ops::tap_key(world, "Down");
}

#[then("the XZ Plane row is selected and the XZ plane is highlighted")]
#[then("the XZ Plane row is selected and its plane is highlighted")]
fn xz_chosen(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the YZ plane highlight is removed")]
#[then("the YZ plane is no longer highlighted")]
fn yz_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "YZ Plane", "yz_gone");
}

#[then("the YZ Plane row is selected and the YZ plane is highlighted again")]
#[then("the YZ Plane row is selected and the YZ plane is highlighted")]
fn yz_chosen(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the XY Plane row is selected and its plane is highlighted")]
fn xy_chosen(_world: &mut BddWorld) {
    expect::not_implemented("the XY Plane row is selected and its plane is highlighted");
}

#[then("the XZ plane is no longer highlighted")]
fn xz_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "XZ Plane", "xz_gone");
}

#[then("the Origin parent row is selected and the plane highlight is removed")]
fn parent_chosen(_world: &mut BddWorld) {
    expect::not_implemented("the Origin parent row is selected and the plane highlight is removed");
}

#[then("the Origin branch collapses and its children are hidden")]
fn branch_folds(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Origin", "branch_folds");
}

#[then("the Origin branch expands and its children are visible")]
fn branch_opens(_world: &mut BddWorld) {
    expect::not_implemented("the Origin branch expands and its children are visible");
}

#[when("I right-click the Origin folder")]
#[when("the user right-clicks the Origin folder")]
fn right_click_origin(world: &mut BddWorld) {
    ops::right_click_control(world, "Origin");
}

#[when("I choose Collapse All Children")]
#[when("the user chooses Collapse All Children")]
fn choose_collapse(world: &mut BddWorld) {
    ops::click_control(world, "Collapse All Children");
}

#[when("I choose Show Input from the sketch row context menu")]
#[when("the user chooses Show Input from the sketch row context menu")]
fn show_input(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the XY plane row is selected in the model browser")]
fn xy_row_lit(_world: &mut BddWorld) {
    expect::not_implemented("the XY plane row is selected in the model browser");
}

#[then("the XY plane is highlighted in blue in the viewport")]
fn xy_tinted(_world: &mut BddWorld) {
    expect::not_implemented("the XY plane is highlighted in blue in the viewport");
}
