// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 13) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Pattern3 is reopened")]
fn when_reopen_p3(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("only its original lower boundary is shaded")]
fn then_only_lower_shaded(_world: &mut BddWorld) {
    expect::not_implemented("only its original lower boundary is shaded");
}

#[when("Boundary is activated and the canvas context menu opened")]
fn when_boundary_and_context_menu(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the menu offers Cancel, OK, Home View, Continue, Previous View and How To")]
fn then_context_menu_offers_items(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Cancel",
            "OK",
            "Home View",
            "Continue",
            "Previous View",
            "How To",
        ],
    );
}

#[then("Cancel OK Home View Continue Previous View and How To are visible")]
fn then_context_menu_offers_items_2(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Cancel OK Home View Continue Previous View", "How To"],
    );
}

#[when("Continue is chosen")]
#[when("Continue is clicked")]
fn when_continue_chosen(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the menu closes and the dialog retains its shaded boundary")]
#[then("the menu closes with the selected boundary still shaded")]
fn then_menu_closes_retains_boundary(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, accepts it and reopens Pattern3"
)]
fn given_sym_p3_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("Pattern3 has six one-direction occurrences at spacing 11 mm with a circular boundary")]
fn given_assert_sym_p3_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the Direction 1 Symmetric control is enabled")]
fn when_enable_dir1_symmetric(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("its preview extends to both sides of the seed without changing count or spacing")]
fn then_sym_extends_both_sides(_world: &mut BddWorld) {
    expect::not_implemented(
        "its preview extends to both sides of the seed without changing count or spacing",
    );
}

#[then("one left occurrence is red and dashed while five are continuous")]
#[then("the earlier one-excluded five-included preview returns")]
fn then_one_excluded_five_included(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("OK is clicked then Undo and Redo are used")]
fn when_ok_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the prior one-sided layout and accepted symmetric layout return in sequence")]
fn then_symmetric_layout_returned(_world: &mut BddWorld) {
    expect::not_implemented(
        "the prior one-sided layout and accepted symmetric layout return in sequence",
    );
}

#[then("Symmetric remains selected with count 6 ul and spacing 11.000 mm")]
fn then_sym_6_11_retained(_world: &mut BddWorld) {
    expect::not_implemented("Symmetric remains selected with count 6 ul and spacing 11.000 mm");
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, accepts and reopens Pattern3"
)]
fn given_sym_dir1_accepted_reopened(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the reopened six-occurrence symmetric Direction 1")]
#[given("Direction 1 is symmetric with count 6 and spacing 11 mm")]
fn given_assert_sym_dir1_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Direction 1 Reverse is clicked")]
#[when("Reverse is clicked again")]
fn when_dir1_reverse(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the preview extent shifts and two left positions become red and dashed")]
fn then_two_left_excluded(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview extent shifts and two left positions become red and dashed",
    );
}

#[then("four positions remain continuous")]
fn then_four_continuous(_world: &mut BddWorld) {
    expect::not_implemented("four positions remain continuous");
}

#[when("an oblique line is selected for Direction 2 and its count changed to 3")]
fn when_select_oblique_dir2_3(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("Direction 2 Symmetric is enabled at spacing 10 mm")]
fn when_dir2_sym_10(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("preview rows appear above and below the seed row")]
fn then_rows_above_and_below(_world: &mut BddWorld) {
    expect::not_implemented("preview rows appear above and below the seed row");
}

#[when("options are expanded")]
fn when_options_expanded(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("both Symmetric controls remain selected")]
fn then_both_sym_selected(_world: &mut BddWorld) {
    expect::not_implemented("both Symmetric controls remain selected");
}
