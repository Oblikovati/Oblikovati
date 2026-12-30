// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 12) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, BASE_POINTS, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool},
};
use crate::{
    steps::{expect, sketch::trace},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("its five added circles and browser entry disappear and return")]
fn then_five_added_disappear_and_return(world: &mut BddWorld) {
    trace::came_back(world);
    trace::has_new(world, "circle", 5);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary"
)]
fn given_six_boundary_6_11_no_bp(world: &mut BddWorld) {
    tool::start(world, setups::SIX);
    tool::add_boundary(world, setups::LOWER);
}

#[given("the fresh circle seed with Direction 1 and a closed circle boundary selected")]
fn given_assert_six_boundary_open(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    tool::is_shaded(world, setups::LOWER);
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion and selects the seed center"
)]
fn given_six_boundary_6_11_with_bp(world: &mut BddWorld) {
    setups::start_six(world, setups::LOWER);
}

#[given("six occurrences at 11 mm with a circle boundary and seed-center base point")]
#[given("the count-six base-point preview with Associative on and Fitted off")]
fn given_assert_six_bp_preview(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    expect::radio_chosen(world, BASE_POINTS);
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[then("the final circle is red and dashed where it crosses the boundary")]
fn then_final_circle_red_dashed(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &setups::six_steps(5, 5), Look::LeftOut);
}

#[when("Include using occurrence base points is restored")]
fn when_restore_base_points(world: &mut BddWorld) {
    pattern_panel::choose_inclusion(world, BASE_POINTS);
}

#[then("the final circle is continuous and the center markers return")]
fn then_final_continuous_markers_return(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &setups::six_steps(5, 5), Look::Copy);
    tool::has_markers(world, ORIGIN, &setups::six_steps(1, 5));
}

#[then("count 6 ul and distance 11.000 mm are shown")]
#[then("count 6 ul, distance 11.000 mm and base-point inclusion remain shown")]
#[then("Direction 1 shows count 6 ul and distance 11.000 mm")]
fn then_6_ul_11_mm_shown(world: &mut BddWorld) {
    tool::shows(world, 1, [6.0, 11.0]);
    expect::radio_chosen(world, BASE_POINTS);
}

#[then("Include using occurrence base points remains selected with the lower boundary shaded")]
fn then_bp_selected_lower_shaded(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
    tool::is_shaded(world, setups::LOWER);
}

#[then("six occurrence point markers are visible")]
fn then_six_markers_visible(world: &mut BddWorld) {
    tool::has_markers(world, ORIGIN, &setups::six_steps(1, 5));
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion, selects the seed center, accepts the pattern and reopens its editor"
)]
fn given_six_boundary_accept_reopen(world: &mut BddWorld) {
    setups::start_six(world, setups::LOWER);
    pattern_panel::accept(world);
    pattern_panel::edit(world, 1);
}

#[given("the reopened base-point pattern")]
fn given_assert_reopened_bp(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    expect::radio_chosen(world, BASE_POINTS);
}

#[when("the selected boundary is activated and its outline clicked")]
fn when_selected_boundary_clicked_again(world: &mut BddWorld) {
    tool::add_boundary(world, setups::LOWER);
}

#[then("the lower boundary remains shaded")]
fn then_lower_remains_shaded(world: &mut BddWorld) {
    tool::is_shaded(world, setups::LOWER);
}

#[when("Boundary is activated and the earlier upper circle outline clicked")]
fn when_add_upper_circle_boundary(world: &mut BddWorld) {
    tool::add_boundary(world, setups::UPPER);
}

#[then("both circles appear shaded")]
fn then_both_circles_shaded(world: &mut BddWorld) {
    tool::is_shaded(world, setups::LOWER);
    tool::is_shaded(world, setups::UPPER);
}

#[then("the dialog closes without accepting that selection trial")]
fn then_closes_without_accepting(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    pattern_panel::edit(world, 1);
    setups::only_lower_is_shaded(world);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary and cancels the edit"
)]
fn given_p1_p2_p3_cancel_extra_boundary(world: &mut BddWorld) {
    setups::cancel_upper_boundary(world);
}

#[given("the accepted six-occurrence base-point pattern after the cancelled edit")]
fn given_assert_p3_present(world: &mut BddWorld) {
    expect::browser_rows(world, &["Rectangular Pattern3"], true);
    expect::panel_open(world, &[RECTANGULAR], false);
}

#[then("Pattern3 and five additional circles disappear while the seed and boundary remain")]
fn then_p3_disappears(world: &mut BddWorld) {
    trace::went_away(world);
    expect::browser_rows(world, &["Rectangular Pattern3"], false);
    tool::looks(world, ORIGIN, &setups::six_steps(1, 4), Look::Nothing);
    let (_, radius) = tool::circle_near(world, [2.75, 0.0]);
    assert!(
        radius > 2.0,
        "sketch: expected the boundary, got the radius {radius} cm"
    );
}

#[then("Pattern3 and six small circles including the seed return")]
fn then_p3_returns(world: &mut BddWorld) {
    trace::came_back(world);
    expect::browser_rows(world, &["Rectangular Pattern3"], true);
    tool::looks(world, ORIGIN, &setups::six_steps(1, 5), Look::Copy);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary, cancels the edit, then undoes and redoes the creation"
)]
fn given_p3_cancel_then_undo_redo(world: &mut BddWorld) {
    setups::cancel_upper_boundary(world);
    ops::undo(world);
    ops::redo(world);
}

#[given(
    "the additional upper-circle boundary selection was cancelled before creation Undo and Redo"
)]
fn given_assert_p3_after_undo_redo(world: &mut BddWorld) {
    trace::came_back(world);
    expect::browser_rows(world, &["Rectangular Pattern3"], true);
}
