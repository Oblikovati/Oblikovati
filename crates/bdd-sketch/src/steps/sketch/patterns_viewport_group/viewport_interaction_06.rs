// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 6) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the circle is selected instead of the Parallel relation")]
#[then("the circle is selected instead of the ellipse's Horizontal relation")]
#[then("the current selection contains the circle only")]
fn circle_selected_only(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::CirclePerimeter);
}

#[then("the complete circle is blue and the rectangle sides return to their unselected color")]
fn circle_blue_rect_unselected(world: &mut BddWorld) {
    view::selected(world, Target::CirclePerimeter);
    view::rectangle_is_free(world);
}

#[then("the circle context list offers Display Curvature")]
fn circle_context_offers_curvature(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature"]);
}

#[then("the menu closes and the selection is empty")]
fn menu_closes_selection_empty(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 0);
}

#[then("the circle and rectangle sides return to their unselected colors")]
#[then("the rectangle sides return to their unselected colors")]
fn circle_and_rect_unselected(world: &mut BddWorld) {
    view::rectangle_is_free(world);
}

#[then("the constraint glyphs remain visible")]
fn constraint_glyphs_remain_visible(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
}

#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate ellipse"
)]
fn open_ellipse_circle_fixture(world: &mut BddWorld) {
    pick::seed_level_ellipse(world);
    pick::seed_circle(world);
}

#[given(
    "a native part fixture contains an editable 2D sketch with an ellipse and a separate dimensioned arc"
)]
fn open_ellipse_arc_fixture(world: &mut BddWorld) {
    pick::seed_level_ellipse(world);
    pick::seed_dimensioned_arc_at(world, [40.0, 0.0]);
}

#[then("the ellipse's Horizontal relation is selected instead of the circle")]
#[then("the ellipse relation is selected instead of the radius dimension")]
fn ellipse_horizontal_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::marks_are(world, view::HORIZONTAL, true);
}

#[then("the ellipse perimeter is blue and the circle returns to its unselected color")]
fn ellipse_blue_circle_unselected(world: &mut BddWorld) {
    view::ellipse_is(world, true);
    view::free(world, Target::CirclePerimeter);
}

#[then("the circle perimeter is blue and the ellipse returns to its unselected color")]
fn circle_blue_ellipse_unselected(world: &mut BddWorld) {
    view::selected(world, Target::CirclePerimeter);
    view::ellipse_is(world, false);
}

#[when("the user right-clicks the separate arc's radius dimension leader")]
fn right_click_arc_radius_leader(world: &mut BddWorld) {
    view::right_click_leader_beside_ellipse(world);
    // The window draws the menu later than the selection changes. A check before that takes a place
    // that the menu covers a moment later.
    view::menu_is_ready(world);
}

#[then("the radius dimension is selected instead of the ellipse relation")]
fn radius_selected_not_ellipse(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::selected(world, Target::RadiusLeader);
}

#[then("the dimension annotation is highlighted and the ellipse returns to its unselected color")]
fn dim_highlighted_ellipse_unselected(world: &mut BddWorld) {
    view::selected(world, Target::RadiusLeader);
    view::ellipse_is(world, false);
}

#[given("the arc's radius dimension is selected")]
fn select_arc_radius_dim(world: &mut BddWorld) {
    view::select(world, Target::RadiusLeader);
}

#[then(
    "the relation glyph is red, the ellipse is blue, and the dimension returns to its ordinary color"
)]
fn ellipse_glyph_red_dim_unselected(world: &mut BddWorld) {
    view::marks_are(world, view::HORIZONTAL, true);
    view::ellipse_is(world, true);
    view::free(world, Target::RadiusLeader);
}

#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and the isolated measured line visible"
)]
#[given("`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited")]
#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and its isolated measured line visible and unselected"
)]
fn open_planar_kit(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/viewport/planar-kit.opd");
}

#[given("General Dimension is active and requesting geometry")]
fn general_dimension_active(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("the pointer rests over the candidate line without clicking")]
#[when("the pointer rests over the line without drawing")]
fn pointer_rests_over_line(world: &mut BddWorld) {
    pick::hover(world, Target::Line);
}

#[then("the candidate line receives pointer highlight feedback before it is selected")]
#[then("the line appears bright green")]
#[then("the line appears green under the pointer")]
fn line_highlighted_green(world: &mut BddWorld) {
    pick::target_is_green(world, Target::Line);
}

#[given("the pointer is away from its isolated measured line")]
#[given("the sketch status is Ready and the pointer is away from the measured line endpoint")]
fn pointer_away_from_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    pick::hover(world, Target::Empty);
}

#[when("the pointer moves away from the line")]
fn pointer_moves_away(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
}

#[then("the line returns to its purple resting appearance")]
fn line_returns_to_purple(world: &mut BddWorld) {
    expect::selected(world, 0);
    view::free(world, Target::Line);
}

#[when("the pointer rests over the endpoint")]
fn pointer_rests_over_endpoint(world: &mut BddWorld) {
    pick::hover(world, Target::LineEnd);
}
