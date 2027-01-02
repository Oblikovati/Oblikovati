// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::{block_tool, ops};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{panel_checks, trace, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Geometry Properties shows Varies... color and disabled Varies... scale")]
fn then_properties_shows_varies(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], true);
    expect::text_shown(world, &["Varies..."]);
    expect::field_enabled(world, "Scale value", false);
}

#[then("Line Type and Line Weight are Default and Apply is disabled")]
fn then_type_weight_default_apply_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["Line Type", "Line Weight", "Default"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user select Cyan and click Apply")]
fn when_select_cyan_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Line Color");
    ops::click_ui(world, "Cyan");
    ops::click_ui(world, "Apply");
}

#[then("the dialog stays open with Apply disabled")]
fn then_dialog_stays_open_apply_disabled(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], true);
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user click Cancel and reopen Properties on the definition")]
fn when_cancel_and_reopen_definition_properties(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    block_tool::open_definition_properties(world);
}

#[then("Line Color is Cyan")]
fn then_line_color_cyan(world: &mut BddWorld) {
    expect::text_shown(world, &["Cyan"]);
}

#[then("Scale is checked with enabled 1,00")]
fn then_scale_checked_enabled_one(world: &mut BddWorld) {
    expect::widget_checked(world, &["Scale"], true);
    panel_checks::number_is(world, "Scale value", 1.0);
    expect::field_enabled(world, "Scale value", true);
}

#[then("the placed block is still visibly red in the parent sketch view")]
fn then_placed_block_still_red(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
}

#[when("the user click Cancel, press Ctrl+Z and reopen definition Properties")]
fn when_cancel_undo_reopen_properties(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    ops::undo(world);
    block_tool::open_definition_properties(world);
}

#[then("color and disabled scale show Varies... again")]
fn then_color_and_scale_varies_again(world: &mut BddWorld) {
    expect::text_shown(world, &["Varies..."]);
    expect::field_enabled(world, "Scale value", false);
}

#[then("the restored mixed properties dialog closes")]
fn then_mixed_properties_dialog_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry Properties"], false);
}

#[given("the user selects Tangent Circle, exits the command and opens Block1 in Edit Block")]
fn given_tangent_circle_then_edit_block(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Circle.Tangent");
    ops::tap_key(world, "Escape");
    block_tool::edit_block(world);
}

#[when("the user invoke the current Circle command and attempt a center click")]
fn when_invoke_current_circle_and_click_center(world: &mut BddWorld) {
    // The sketch of the block has other curves than the sketch that was open before it.
    trace::note_start(world);
    ops::click_ui(world, "Circle");
    pick::click(world, Target::At(block_tool::INNER_CENTER));
}

#[then("the command requests a first line and no circle is created by that click")]
fn then_requests_first_line_no_circle(world: &mut BddWorld) {
    expect::status(world, &["first line"]);
    trace::is_unchanged(world);
}

#[when("the user press Escape and choose Circle then Center Point")]
fn when_escape_and_choose_center_point_circle(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    ops::invoke_command(world, "Sketch.Circle");
}

#[when("the user click a center and circumference point inside the block")]
fn when_click_center_and_circumference(world: &mut BddWorld) {
    block_tool::draw_inner_circle(world);
}

#[when("the user press Escape and Finish")]
fn when_escape_and_finish(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    ops::click_ui(world, "Finish Edit Block");
}

#[then("the added circle remains in the block editing result")]
fn then_added_circle_remains_in_block(world: &mut BddWorld) {
    // The definition keeps the circle, thus only the color of the selected block shows it.
    tree::choose(world, "Block1:1");
    let circle = Target::At(block_tool::INNER_EDGE);
    pick::target_has_selection_color(world, circle, true);
}
