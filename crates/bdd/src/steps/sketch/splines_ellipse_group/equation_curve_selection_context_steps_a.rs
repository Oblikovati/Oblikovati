// SPDX-License-Identifier: GPL-2.0-only
//! The menu of an equation curve and of its end (equation-curve-24 to -29) (#4306, #4430).

use super::super::{dimensions_group::annotation, format_text_group::curve_format, pick};
use super::{
    equation_pick::{self, RELATION, SIZE},
    equation_tool,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

#[then("the rectangle's geometric constraint glyphs are visible")]
fn rectangle_glyphs_shown(world: &mut BddWorld) {
    expect::constraint_glyphs(world, true);
}

#[then("the curve, rectangle and relation remain in place")]
#[then("the curve and rectangle remain in place")]
#[then("the curve, dimension and rectangle remain in place")]
#[then("the curve remains in place")]
fn curve_remains_in_place(world: &mut BddWorld) {
    equation_tool::is_at(world, 0);
}

#[when(
    "the user clicks the unobstructed t=1 endpoint and chooses Point from the selection candidate list"
)]
#[given("the user selects its unobstructed t=1 endpoint using the Point candidate")]
fn choose_point_at_end(world: &mut BddWorld) {
    equation_pick::choose_at_end(world, "Point");
}

#[then(
    "the endpoint is shown in the selection color while the curve body retains its unselected color"
)]
#[then("the curve body returns to its unselected color and the endpoint is selected")]
fn only_end_is_selected(world: &mut BddWorld) {
    equation_pick::end_is_selected(world);
    equation_pick::has_selection_color(world, false);
}

#[then("the context marking menu offers Center Point")]
fn menu_has_center_point(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Center Point");
}

#[then("the context menu offers Copy")]
fn menu_has_copy(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Copy");
}

#[then("Edit Equation Curve is not offered in that point context")]
fn menu_has_no_editor(world: &mut BddWorld) {
    curve_format::row_is_absent(world, "Edit Equation Curve");
}

#[then("the context marking menu offers Edit Equation Curve and Construction")]
fn menu_has_editor_and_construction(world: &mut BddWorld) {
    for row in ["Edit Equation Curve", "Construction"] {
        curve_format::row_is_offered(world, row);
    }
}

#[when("the user right-clicks the unobstructed t=1 endpoint")]
fn right_click_end(world: &mut BddWorld) {
    let at = equation_pick::end(world);
    curve_format::open_menu(world, at);
}

#[then("the context marking menu offers Center Point instead of Edit Equation Curve")]
fn menu_is_for_the_point(world: &mut BddWorld) {
    menu_has_center_point(world);
    menu_has_no_editor(world);
}

#[then("the context menu offers Select Other")]
fn menu_has_select_other(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Select Other");
}

#[given("the equation curve body and relation glyph are separately pickable")]
fn curve_and_glyph_are_pickable(world: &mut BddWorld) {
    expect::text_shown(world, &[RELATION]);
    expect::sketch_has(world, "equationCurve", 1);
}

#[given(
    regex = r"^the (equation curve|Parallel relation|linear dimension) is the only selected object$"
)]
fn select_only(world: &mut BddWorld, name: String) {
    match name.as_str() {
        "equation curve" => equation_pick::select(world),
        "Parallel relation" => pick::click_glyph(world, RELATION, None),
        _ => annotation::click(world, SIZE),
    }
    is_only_selected(world, name);
}

#[when(regex = r"^the user right-clicks the (equation curve|Parallel relation|linear dimension)$")]
fn right_click_named(world: &mut BddWorld, name: String) {
    match name.as_str() {
        "equation curve" => {
            let at = equation_pick::body(world);
            curve_format::open_menu(world, at);
        }
        "Parallel relation" => pick::right_click_glyph(world, RELATION, None),
        _ => annotation::right_click(world, SIZE),
    }
}

/// The colors of a relation and of a dimension are in the steps that name them.
#[then(regex = r"^the (equation curve|Parallel relation) is the only selected object$")]
fn is_only_selected(world: &mut BddWorld, name: String) {
    expect::selected(world, 1);
    match name.as_str() {
        "equation curve" => equation_pick::has_selection_color(world, true),
        "Parallel relation" => expect::widget_checked(world, &[RELATION], true),
        _ => equation_pick::has_selection_color(world, false),
    }
}

#[then(regex = r"^the (equation curve|Parallel relation|linear dimension) is no longer selected$")]
fn is_not_selected(world: &mut BddWorld, name: String) {
    expect::selected(world, 1);
    match name.as_str() {
        "equation curve" => equation_pick::has_selection_color(world, false),
        "Parallel relation" => expect::widget_checked(world, &[RELATION], false),
        _ => equation_pick::has_selection_color(world, true),
    }
}
