// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 1) (#4306).

use super::{
    circular_preview::Look,
    circular_tool::INCLUSIONS,
    ops,
    pattern_panel::{self, BASE_POINTS, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool},
};
use crate::{
    steps::{
        expect,
        sketch::pick::{self, Target},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y"
)]
fn given_circ_boundary_4x2(world: &mut BddWorld) {
    tool::start(world, setups::FOUR_BY_TWO_WIDE);
}

#[given("the small circle is selected as Geometry and both direction references are set")]
fn given_assert_small_circle_both_dirs(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 10.0]);
}

#[when("Boundary is activated")]
fn when_boundary_activated(world: &mut BddWorld) {
    ops::click_ui(world, "Boundary");
}

#[then("the prompt is Select an area to fill with the pattern")]
fn then_prompt_select_area(world: &mut BddWorld) {
    expect::status(world, &["Select an area to fill with the pattern"]);
}

#[when("the larger circle outline is clicked")]
fn when_large_circle_clicked(world: &mut BddWorld) {
    pick::click(world, Target::At(setups::LARGE.outline));
}

#[then("its interior is shaded and the inclusion-mode controls become available")]
fn then_interior_shaded(world: &mut BddWorld) {
    tool::is_shaded(world, setups::LARGE);
    expect::widget_enabled(world, &INCLUSIONS, true);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary and leaves Include Geometry active"
)]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y and selects the large circle as Boundary"
)]
fn given_circ_boundary_selected(world: &mut BddWorld) {
    setups::start_in_large_circle(world);
}

#[given("a circular Boundary is selected with Include Geometry active")]
#[given("counts are 4 and 2 with both spacings 10 mm and the circular Boundary selected")]
fn given_assert_boundary_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Geometry");
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 10.0]);
    tool::is_shaded(world, setups::LARGE);
}

#[when("Include using occurrence base points is selected")]
fn when_select_base_points_inclusion(world: &mut BddWorld) {
    pattern_panel::choose_inclusion(world, BASE_POINTS);
}

#[then("Occurrence Base Point becomes active and OK is disabled")]
#[then("the base-point selector is required and OK is unavailable")]
fn then_base_point_active_ok_disabled(world: &mut BddWorld) {
    expect::status(world, &["base point"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the seed circle center is selected")]
#[when("the seed center is selected")]
fn when_select_seed_center(world: &mut BddWorld) {
    pick::click(world, Target::At(ORIGIN));
}

#[then("occurrence point markers appear and OK becomes enabled")]
#[then("green occurrence point markers appear and OK becomes available")]
fn then_occurrence_markers_appear(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    // The two fixtures have different distances.
    let step = expect::number_in_field(world, "Column spacing") / 10.0;
    tool::has_markers(world, ORIGIN, &[ORIGIN, [step, 0.0], [step * 2.0, 0.0]]);
}

#[when("Include Geometry is selected")]
fn when_select_include_geometry(world: &mut BddWorld) {
    pattern_panel::choose_inclusion(world, "Include Geometry");
}

#[then("the sampled lower-row third-column circle is red dashed")]
#[then("the sampled lower-row third-column circle becomes red dashed")]
fn then_third_col_red_dashed(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::LeftOut);
}

#[then("that sampled circle is continuous")]
fn then_third_col_continuous(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[2.0, 0.0]], Look::Copy);
}

#[then("the other outside positions remain red dashed")]
fn then_outside_remain_red_dashed(world: &mut BddWorld) {
    tool::looks(world, ORIGIN, &[[3.0, 0.0], [3.0, 1.0]], Look::LeftOut);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, selects Include Centroids, enables Associative and disables Fitted"
)]
fn given_circ_boundary_centroids_preview(world: &mut BddWorld) {
    setups::start_in_large_circle(world);
    pattern_panel::choose_inclusion(world, "Include Centroids");
}

#[given("Include Centroids is selected with Associative checked and Fitted unchecked")]
fn given_assert_centroids_preview(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Centroids");
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[when("OK is clicked and the browser pattern is reopened using Edit Pattern")]
#[when("OK is clicked and Edit Pattern is reopened")]
#[when("OK is clicked and Edit Pattern reopened")]
fn when_ok_and_reopen_pattern(world: &mut BddWorld) {
    pattern_panel::accept(world);
    pattern_panel::edit_last(world);
}

#[then("counts 4 ul and 2 ul and both spacings 10.000 mm are retained")]
fn then_4_2_10_retained(world: &mut BddWorld) {
    tool::shows(world, 1, [4.0, 10.0]);
    tool::shows(world, 2, [2.0, 10.0]);
}

#[then("the circular boundary is shaded and Include Centroids remains selected")]
fn then_boundary_shaded_centroids_selected(world: &mut BddWorld) {
    tool::is_shaded(world, setups::LARGE);
    expect::radio_chosen(world, "Include Centroids");
}

#[then(
    "the preview shows six continuous small-circle positions including the seed and two red dashed positions"
)]
fn then_six_continuous_two_excluded(world: &mut BddWorld) {
    tool::looks(
        world,
        ORIGIN,
        &[
            ORIGIN,
            [1.0, 0.0],
            [2.0, 0.0],
            [0.0, 1.0],
            [1.0, 1.0],
            [2.0, 1.0],
        ],
        Look::Copy,
    );
    tool::looks(world, ORIGIN, &[[3.0, 0.0], [3.0, 1.0]], Look::LeftOut);
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Centroids, and reopens the pattern editor"
)]
fn given_accept_centroids_reopen(world: &mut BddWorld) {
    setups::start_in_large_circle(world);
    pattern_panel::choose_inclusion(world, "Include Centroids");
    pattern_panel::accept(world);
    pattern_panel::edit(world, 1);
}

#[given("the accepted centroid-filtered pattern is open in Edit Pattern")]
fn given_assert_centroid_edit_open(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], true);
    expect::radio_chosen(world, "Include Centroids");
}
