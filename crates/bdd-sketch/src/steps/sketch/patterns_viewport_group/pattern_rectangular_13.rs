// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 13) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool, Axis},
};
use crate::{
    steps::{
        expect,
        sketch::{
            pick::{self, Target},
            trace,
            transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const MENU_ROWS: [&str; 6] = [
    "Cancel",
    "OK",
    "Home View",
    "Continue",
    "Previous View",
    "How To",
];

#[when("Pattern3 is reopened")]
fn when_reopen_p3(world: &mut BddWorld) {
    pattern_panel::edit(world, 3);
}

#[then("only its original lower boundary is shaded")]
fn then_only_lower_shaded(world: &mut BddWorld) {
    setups::only_lower_is_shaded(world);
}

#[when("Boundary is activated and the canvas context menu opened")]
fn when_boundary_and_context_menu(world: &mut BddWorld) {
    ops::click_ui(world, "Boundary");
    pick::right_click(world, Target::At(setups::LOWER.beside));
}

#[then("the menu offers Cancel, OK, Home View, Continue, Previous View and How To")]
fn then_context_menu_offers_items(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &MENU_ROWS);
}

#[then("Cancel OK Home View Continue Previous View and How To are visible")]
fn then_context_menu_offers_items_2(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &MENU_ROWS);
}

#[when("Continue is chosen")]
#[when("Continue is clicked")]
fn when_continue_chosen(world: &mut BddWorld) {
    ops::click_ui(world, "Continue");
}

#[then("the menu closes and the dialog retains its shaded boundary")]
#[then("the menu closes with the selected boundary still shaded")]
fn then_menu_closes_retains_boundary(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::panel_open(world, &[RECTANGULAR], true);
    // The symmetric fixture has its boundary around another center.
    let (_, radius) = tool::circle_near(world, [1.0, -0.3]);
    let is_wide = radius > 2.9;
    tool::is_shaded(world, [setups::LOWER, setups::WIDE][usize::from(is_wide)]);
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, accepts it and reopens Pattern3"
)]
fn given_sym_p3_reopen(world: &mut BddWorld) {
    setups::edit_bounded_six(world);
}

#[given("Pattern3 has six one-direction occurrences at spacing 11 mm with a circular boundary")]
fn given_assert_sym_p3_open(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    tool::looks(world, ORIGIN, &setups::six_steps(1, 3), Look::Copy);
    tool::looks(world, ORIGIN, &setups::six_steps(4, 5), Look::LeftOut);
}

#[when("the Direction 1 Symmetric control is enabled")]
fn when_enable_dir1_symmetric(world: &mut BddWorld) {
    set_option(world, "Direction 1 Symmetric", true);
}

#[then("its preview extends to both sides of the seed without changing count or spacing")]
fn then_sym_extends_both_sides(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    tool::looks(world, ORIGIN, &setups::six_steps(-1, 1), Look::Copy);
}

#[then("one left occurrence is red and dashed while five are continuous")]
#[then("the earlier one-excluded five-included preview returns")]
fn then_one_excluded_five_included(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &setups::six_steps(-1, 3), Look::Copy);
    tool::looks(world, ORIGIN, &setups::six_steps(-2, -2), Look::LeftOut);
}

#[when("OK is clicked then Undo and Redo are used")]
fn when_ok_undo_redo(world: &mut BddWorld) {
    trace::note_start(world);
    pattern_panel::accept(world);
    trace::is_changed(world);
    ops::undo(world);
    trace::is_unchanged(world);
    ops::redo(world);
}

#[then("the prior one-sided layout and accepted symmetric layout return in sequence")]
fn then_symmetric_layout_returned(world: &mut BddWorld) {
    trace::is_changed(world);
    tool::looks(world, ORIGIN, &setups::six_steps(-1, 3), Look::Copy);
}

#[then("Symmetric remains selected with count 6 ul and spacing 11.000 mm")]
fn then_sym_6_11_retained(world: &mut BddWorld) {
    expect::widget_checked(world, &["Direction 1 Symmetric"], true);
    tool::shows(world, 1, [6.0, 11.0]);
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, accepts and reopens Pattern3"
)]
fn given_sym_dir1_accepted_reopened(world: &mut BddWorld) {
    setups::edit_symmetric_six(world);
}

#[given("the reopened six-occurrence symmetric Direction 1")]
#[given("Direction 1 is symmetric with count 6 and spacing 11 mm")]
fn given_assert_sym_dir1_open(world: &mut BddWorld) {
    expect::widget_checked(world, &["Direction 1 Symmetric"], true);
    tool::shows(world, 1, [6.0, 11.0]);
}

#[when("Direction 1 Reverse is clicked")]
#[when("Reverse is clicked again")]
fn when_dir1_reverse(world: &mut BddWorld) {
    let clicked = world.click_widget_with_role("Direction 1 Reverse", "check box");
    clicked.expect("click Reverse of Direction 1");
}

#[then("the preview extent shifts and two left positions become red and dashed")]
fn then_two_left_excluded(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &setups::six_steps(-3, -2), Look::LeftOut);
}

#[then("four positions remain continuous")]
fn then_four_continuous(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[ORIGIN], Look::Copy);
    tool::looks(world, ORIGIN, &setups::six_steps(-1, 2), Look::Copy);
}

#[when("an oblique line is selected for Direction 2 and its count changed to 3")]
fn when_select_oblique_dir2_3(world: &mut BddWorld) {
    tool::pick_direction(world, 2, Axis::Oblique);
    ops::set_field(world, "Rows", "3");
}

#[when("Direction 2 Symmetric is enabled at spacing 10 mm")]
fn when_dir2_sym_10(world: &mut BddWorld) {
    set_option(world, "Direction 2 Symmetric", true);
    tool::shows(world, 2, [3.0, 10.0]);
}

#[then("preview rows appear above and below the seed row")]
fn then_rows_above_and_below(world: &mut BddWorld) {
    setups::three_rows_are_shown(world);
}

#[when("options are expanded")]
fn when_options_expanded(world: &mut BddWorld) {
    expect::text_shown(world, &["Associative", "Fitted"]);
}

#[then("both Symmetric controls remain selected")]
fn then_both_sym_selected(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["Direction 1 Symmetric", "Direction 2 Symmetric"],
        true,
    );
}
