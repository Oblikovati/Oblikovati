// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::{block_props_tool as props, explode_block_p1::ON_LINE, ops, placed_block};
use crate::{
    steps::{
        expect,
        sketch::{panel_checks, view_colors::CYAN},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user cancel and reopen instance Properties")]
fn cancel_and_reopen_instance_props(world: &mut BddWorld) {
    props::cancel(world);
    props::open(world, "Block1:1");
}

#[then("its color field still shows Default")]
fn instance_color_still_default(world: &mut BddWorld) {
    expect::field_value(world, props::COLOR, "Default");
}

#[then("Dashed, 0.61 mm and Scale off remain displayed")]
fn dashed_061_scale_off_remain(world: &mut BddWorld) {
    props::shows(world, ["Default", "Dashed", "0.61 mm"]);
    props::has_scale(world, false, 1.0);
}

#[when("the user cancel and click empty canvas")]
fn cancel_and_click_empty_canvas(world: &mut BddWorld) {
    props::cancel(world);
    placed_block::clear_selection(world);
}

/// The line is at the same place in the block and after Explode.
#[then("the line remains visibly cyan")]
fn line_remains_visibly_cyan(world: &mut BddWorld) {
    placed_block::places_show(world, &[ON_LINE], CYAN);
}

#[when("the user open Properties from its context menu")]
fn open_props_from_context_menu(world: &mut BddWorld) {
    props::open(world, "Block1:1");
}

#[then("Geometry Properties shows Red Line Color and Default Line Type and Line Weight")]
fn props_shows_red_default_default(world: &mut BddWorld) {
    props::shows(world, ["Red", "Default", "Default"]);
}

#[given("Scale is unchecked with disabled 1,00 value")]
#[then("Scale is unchecked with its 1.00 value disabled")]
#[then("Scale remains unchecked with disabled 1,00 value")]
#[then("Scale is unchecked with disabled 1,00 value")]
fn scale_unchecked_100(world: &mut BddWorld) {
    props::has_scale(world, false, 1.0);
}

#[when("the user open the Line Color list")]
fn open_line_color_list(world: &mut BddWorld) {
    ops::click_ui(world, props::COLOR);
}

#[when("the user select Dashed line type and check Scale")]
fn select_dashed_check_scale(world: &mut BddWorld) {
    props::choose(world, props::LINE_TYPE, "Dashed");
    ops::click_ui(world, "Scale");
    props::has_scale(world, true, 1.0);
}

#[when("the user open Geometry Properties for Block1:2, select Dashed line type and check Scale")]
fn open_block1_2_dashed_scale(world: &mut BddWorld) {
    props::open(world, "Block1:2");
    select_dashed_check_scale(world);
}

#[when("the user enter 0 and click Apply")]
fn enter_0_and_apply(world: &mut BddWorld) {
    props::type_scale(world, "0");
    props::press(world, "Apply");
}

#[then("no validation message appears and Scale remains checked with 0,00")]
#[then("Scale remains checked and displays 0,00")]
fn no_warning_scale_checked_0(world: &mut BddWorld) {
    props::has_scale(world, true, 0.0);
    expect::panel_open(world, &["Warning"], false);
}

#[when("the user focus Scale and select its entire value")]
fn focus_and_select_scale_step(world: &mut BddWorld) {
    ops::click_ui(world, props::SCALE);
    ops::press_ctrl(world, 'a');
}

#[when("the user presses minus and 1 as separate keys")]
fn press_minus_and_1(world: &mut BddWorld) {
    for key in ["-", "1"] {
        world.type_text(key).expect("press one key");
    }
}

#[then("-1 is displayed in red")]
fn minus_one_in_red(world: &mut BddWorld) {
    panel_checks::number_is(world, props::SCALE, -1.0);
    expect::red_text(world, props::SCALE);
}

/// The Warning window is above the other one, and both have OK.
#[when("the user dismiss the warning with OK")]
fn dismiss_warning_ok(world: &mut BddWorld) {
    props::press_above(world, "OK");
    expect::panel_open(world, &["Warning"], false);
}

/// The next step types one digit: it replaces this value only when the value is selected.
#[then("-1 is selected for correction and Apply remains enabled")]
fn minus_one_selected_apply_enabled(world: &mut BddWorld) {
    panel_checks::number_is(world, props::SCALE, -1.0);
    expect::widget_enabled(world, &["Apply"], true);
}

#[when("the user type 1, uncheck Scale and click Apply")]
fn type_1_uncheck_scale_apply(world: &mut BddWorld) {
    world.type_text("1").expect("type 1");
    panel_checks::number_is(world, props::SCALE, 1.0);
    ops::click_ui(world, "Scale");
    props::press(world, "Apply");
}

#[then("the value input and Apply become enabled")]
fn value_input_and_apply_enabled(world: &mut BddWorld) {
    expect::field_enabled(world, props::SCALE, true);
    expect::widget_enabled(world, &["Apply"], true);
}

#[when("the user focus Scale, select the full value and type 0")]
fn focus_select_type_0(world: &mut BddWorld) {
    props::type_scale(world, "0");
}

#[then("no validation message appears and Apply becomes disabled")]
fn no_warning_apply_disabled(world: &mut BddWorld) {
    expect::panel_open(world, &["Warning"], false);
    props::is_applied(world);
}

#[then("the dialog remains open with 0 displayed")]
fn dialog_open_with_0(world: &mut BddWorld) {
    expect::panel_open(world, &[props::TITLE], true);
    panel_checks::number_is(world, props::SCALE, 0.0);
}
