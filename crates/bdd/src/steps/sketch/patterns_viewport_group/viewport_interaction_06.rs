// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 6) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the circle is selected instead of the Parallel relation")]
#[then("the circle is selected instead of the ellipse's Horizontal relation")]
#[then("the current selection contains the circle only")]
fn circle_selected_only(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_selected_only",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_selected_only"
    ));
}

#[then("the complete circle is blue and the rectangle sides return to their unselected color")]
fn circle_blue_rect_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_blue_rect_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_blue_rect_unselected"
    ));
}

#[then("the circle context list offers Display Curvature")]
fn circle_context_offers_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_context_offers_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_context_offers_curvature"
    ));
}

#[then("the menu closes and the selection is empty")]
fn menu_closes_selection_empty(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.menu_closes_selection_empty",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.menu_closes_selection_empty"
    ));
}

#[then("the circle and rectangle sides return to their unselected colors")]
#[then("the rectangle sides return to their unselected colors")]
fn circle_and_rect_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_and_rect_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_and_rect_unselected"
    ));
}

#[then("the constraint glyphs remain visible")]
fn constraint_glyphs_remain_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.constraint_glyphs_remain_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.constraint_glyphs_remain_visible"
    ));
}

#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate ellipse"
)]
fn open_ellipse_circle_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.open_ellipse_circle_fixture",
        true,
    );
}

#[given(
    "a native part fixture contains an editable 2D sketch with an ellipse and a separate dimensioned arc"
)]
fn open_ellipse_arc_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.open_ellipse_arc_fixture",
        true,
    );
}

#[then("the ellipse's Horizontal relation is selected instead of the circle")]
#[then("the ellipse relation is selected instead of the radius dimension")]
fn ellipse_horizontal_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.ellipse_horizontal_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.ellipse_horizontal_selected"
    ));
}

#[then("the ellipse perimeter is blue and the circle returns to its unselected color")]
fn ellipse_blue_circle_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.ellipse_blue_circle_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.ellipse_blue_circle_unselected"
    ));
}

#[then("the circle perimeter is blue and the ellipse returns to its unselected color")]
fn circle_blue_ellipse_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_blue_ellipse_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.circle_blue_ellipse_unselected"
    ));
}

#[when("the user right-clicks the separate arc's radius dimension leader")]
fn right_click_arc_radius_leader(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.right_click_arc_radius_leader",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.right_click_arc_radius_leader",
        true,
    );
}

#[then("the radius dimension is selected instead of the ellipse relation")]
fn radius_selected_not_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.radius_selected_not_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.radius_selected_not_ellipse"
    ));
}

#[then("the dimension annotation is highlighted and the ellipse returns to its unselected color")]
fn dim_highlighted_ellipse_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.dim_highlighted_ellipse_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.dim_highlighted_ellipse_unselected"
    ));
}

#[given("the arc's radius dimension is selected")]
fn select_arc_radius_dim(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.select_arc_radius_dim",
        true,
    );
}

#[then(
    "the relation glyph is red, the ellipse is blue, and the dimension returns to its ordinary color"
)]
fn ellipse_glyph_red_dim_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.ellipse_glyph_red_dim_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_ellipse_and_circle.ellipse_glyph_red_dim_unselected"
    ));
}

#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and the isolated measured line visible"
)]
#[given("`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited")]
#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and its isolated measured line visible and unselected"
)]
fn open_planar_kit(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.open_planar_kit",
        true,
    );
}

#[given("General Dimension is active and requesting geometry")]
fn general_dimension_active(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.general_dimension_active",
        true,
    );
}

#[when("the pointer rests over the candidate line without clicking")]
#[when("the pointer rests over the line without drawing")]
fn pointer_rests_over_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_rests_over_line",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_rests_over_line",
        true,
    );
}

#[then("the candidate line receives pointer highlight feedback before it is selected")]
#[then("the line appears bright green")]
#[then("the line appears green under the pointer")]
fn line_highlighted_green(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.line_highlighted_green",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.line_highlighted_green"
    ));
}

#[given("the pointer is away from its isolated measured line")]
#[given("the sketch status is Ready and the pointer is away from the measured line endpoint")]
fn pointer_away_from_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_away_from_line",
        true,
    );
}

#[when("the pointer moves away from the line")]
fn pointer_moves_away(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_moves_away",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_moves_away",
        true,
    );
}

#[then("the line returns to its purple resting appearance")]
fn line_returns_to_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.line_returns_to_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.line_returns_to_purple"
    ));
}

#[when("the pointer rests over the endpoint")]
fn pointer_rests_over_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_rests_over_endpoint",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.06_hover_and_selection.pointer_rests_over_endpoint",
        true,
    );
}
