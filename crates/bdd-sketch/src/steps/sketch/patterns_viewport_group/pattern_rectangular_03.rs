// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 3) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool},
};
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::annotation, shared_asserts::assert_entity_kind_count, trace,
            transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Rectangular Pattern, selects the circle and horizontal Direction 1, and sets count 2 and spacing 10 mm"
)]
fn given_open_circle_dir1_2_10(world: &mut BddWorld) {
    tool::start(world, setups::TWO);
}

#[given("the user have selected a seed circle and Direction 1 with count 2 and spacing 10 mm")]
fn given_selected_seed_dir1_2_10(world: &mut BddWorld) {
    tool::shows(world, 1, [2.0, 10.0]);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Copy);
}

#[when("the user replace Direction 1 count with zero and leave the field")]
fn when_replace_dir1_count_zero(world: &mut BddWorld) {
    ops::set_field(world, "Columns", "0");
}

#[then("the count text is red and additional preview circles disappear")]
fn then_count_red_no_preview(world: &mut BddWorld) {
    ops::value_is_red(world, "Columns", true);
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::Nothing);
}

#[when("the user dismiss the modal")]
fn when_dismiss_modal(world: &mut BddWorld) {
    setups::dismiss_warning(world);
}

#[then("the pattern dialog remains open with invalid count selected")]
fn then_dialog_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    ops::value_is_red(world, "Columns", true);
}

#[when("the user replace that selection with 3")]
fn when_replace_selection_3(world: &mut BddWorld) {
    ops::set_field(world, "Columns", "3");
}

#[then("a valid three-occurrence preview returns without reselecting the seed or direction")]
fn then_three_occ_preview(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[1.0, 0.0], [2.0, 0.0]], Look::Copy);
    expect::widget_enabled(world, &["OK"], true);
}

#[given(
    regex = r"^the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at spacings 10 and 5 mm(?: with Associative on and Fitted off,)? and accepts the pattern(?: in this session)?$"
)]
fn given_create_3x2_10_5(world: &mut BddWorld) {
    tool::create(world, setups::THREE_BY_TWO);
}

#[given("the associative three by two pattern is committed with spacing 10 mm and 5 mm")]
#[given("the accepted circle pattern shows six circles and its browser pattern entry")]
#[given("the recorded rectangular pattern has Direction 1 count 3 at spacing 10 mm")]
fn given_assert_3x2_committed(world: &mut BddWorld) {
    assert_entity_kind_count(world, "circle", 6);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
    annotation::shown(world, &["10", "5"]);
}

#[given("Direction 2 has count 2 at spacing 5 mm")]
fn given_dir2_count_2_spacing_5(world: &mut BddWorld) {
    tool::has_circle(world, [0.0, 0.5]);
    assert_entity_kind_count(world, "circle", 6);
}

#[when("the user right-click its browser entry and choose Edit Pattern")]
fn when_right_click_edit_pattern(world: &mut BddWorld) {
    pattern_panel::edit(world, 1);
}

#[then("the retained counts and spacing appear")]
fn then_retained_3_2_10_5(world: &mut BddWorld) {
    tool::shows(world, 1, [3.0, 10.0]);
    tool::shows(world, 2, [2.0, 5.0]);
}

#[when("the user change Direction 1 count to 4 and leave the field")]
fn when_change_dir1_count_4(world: &mut BddWorld) {
    ops::set_field(world, "Columns", "4");
    tool::looks(world, ORIGIN, &[[3.0, 0.0]], Look::Copy);
}

#[then("the committed six-circle pattern and its browser entry remain")]
fn then_six_circle_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    assert_entity_kind_count(world, "circle", 6);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
}

#[then("the pattern entry and five copied circles disappear")]
fn then_pattern_and_five_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    assert_entity_kind_count(world, "circle", 1);
    expect::browser_rows(world, &["Rectangular Pattern1"], false);
}

#[then("the pattern entry and six circles including the seed return")]
fn then_pattern_and_six_return(world: &mut BddWorld) {
    trace::came_back(world);
    assert_entity_kind_count(world, "circle", 6);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at distances 10 and 5 mm, enables Associative and leaves Fitted off"
)]
fn given_open_3x2_10_5_preview(world: &mut BddWorld) {
    tool::start(world, setups::THREE_BY_TWO);
}

#[given("the selected seed has counts 3 and 2 and entered distances 10 mm and 5 mm")]
#[given("Associative is checked and Fitted is unchecked")]
fn given_noop_preview_state(world: &mut BddWorld) {
    tool::shows(world, 1, [3.0, 10.0]);
    tool::shows(world, 2, [2.0, 5.0]);
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[when("the user enable Fitted")]
fn when_enable_fitted(world: &mut BddWorld) {
    set_option(world, "Fitted", true);
}

#[then("first-direction preview positions redistribute over the entered total span")]
fn then_fitted_redistributes(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[0.5, 0.0], [1.0, 0.0]], Look::Copy);
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::Nothing);
}

#[then("the entered counts and distances remain unchanged")]
fn then_counts_distances_unchanged(world: &mut BddWorld) {
    tool::shows(world, 1, [3.0, 10.0]);
    tool::shows(world, 2, [2.0, 5.0]);
}

#[when("the user activate Suppress and select an additional preview occurrence")]
fn when_activate_suppress_and_pick(world: &mut BddWorld) {
    ops::click_ui(world, "Suppress");
    tool::click_copy(world, ORIGIN, [1.0, 0.0]);
}

#[then("that occurrence is represented by a suppressed outline")]
fn then_suppressed_outline_present(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[1.0, 0.0]], Look::LeftOut);
}
