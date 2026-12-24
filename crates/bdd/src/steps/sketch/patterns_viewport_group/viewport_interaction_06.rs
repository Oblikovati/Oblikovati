// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 6) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the circle is selected instead of the Parallel relation")]
#[then("the circle is selected instead of the ellipse's Horizontal relation")]
#[then("the current selection contains the circle only")]
fn circle_selected_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the complete circle is blue and the rectangle sides return to their unselected color")]
fn circle_blue_rect_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the complete circle is blue and the rectangle sides return to their unselected color",
    );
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
fn circle_and_rect_unselected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the constraint glyphs remain visible")]
fn constraint_glyphs_remain_visible(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
}

#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate ellipse"
)]
fn open_ellipse_circle_fixture(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "a native part fixture contains an editable 2D sketch with an ellipse and a separate dimensioned arc"
)]
fn open_ellipse_arc_fixture(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the ellipse's Horizontal relation is selected instead of the circle")]
#[then("the ellipse relation is selected instead of the radius dimension")]
fn ellipse_horizontal_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ellipse perimeter is blue and the circle returns to its unselected color")]
fn ellipse_blue_circle_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ellipse perimeter is blue and the circle returns to its unselected color",
    );
}

#[then("the circle perimeter is blue and the ellipse returns to its unselected color")]
fn circle_blue_ellipse_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the circle perimeter is blue and the ellipse returns to its unselected color",
    );
}

#[when("the user right-clicks the separate arc's radius dimension leader")]
fn right_click_arc_radius_leader(world: &mut BddWorld) {
    pick::right_click(world, Target::RadiusLeader);
}

#[then("the radius dimension is selected instead of the ellipse relation")]
fn radius_selected_not_ellipse(_world: &mut BddWorld) {
    expect::not_implemented("the radius dimension is selected instead of the ellipse relation");
}

#[then("the dimension annotation is highlighted and the ellipse returns to its unselected color")]
fn dim_highlighted_ellipse_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dimension annotation is highlighted and the ellipse returns to its unselected color",
    );
}

#[given("the arc's radius dimension is selected")]
fn select_arc_radius_dim(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then(
    "the relation glyph is red, the ellipse is blue, and the dimension returns to its ordinary color"
)]
fn ellipse_glyph_red_dim_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the relation glyph is red, the ellipse is blue, and the dimension returns to its ordinary color",
    );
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
fn line_highlighted_green(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the pointer is away from its isolated measured line")]
#[given("the sketch status is Ready and the pointer is away from the measured line endpoint")]
fn pointer_away_from_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the pointer moves away from the line")]
fn pointer_moves_away(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
}

#[then("the line returns to its purple resting appearance")]
fn line_returns_to_purple(_world: &mut BddWorld) {
    expect::not_implemented("the line returns to its purple resting appearance");
}

#[when("the pointer rests over the endpoint")]
fn pointer_rests_over_endpoint(world: &mut BddWorld) {
    pick::hover(world, Target::LineEnd);
}
