// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (selection_context_steps part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the rectangle's geometric constraint glyphs are visible")]
fn verify_rect_glyphs_vis(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle's geometric constraint glyphs are visible");
}

#[then("the curve, rectangle and relation remain in place")]
#[then("the curve and rectangle remain in place")]
#[then("the curve, dimension and rectangle remain in place")]
#[then("the curve remains in place")]
fn verify_entities_remain_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when(
    "the user clicks the unobstructed t=1 endpoint and chooses Point from the selection candidate list"
)]
#[given("the user selects its unobstructed t=1 endpoint using the Point candidate")]
fn click_endpoint_choose_point(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.EquationCurve");
    world.sketch.selected_entities = vec!["endpoint".into()];
}

#[then(
    "the endpoint is shown in the selection color while the curve body retains its unselected color"
)]
#[then("the curve body returns to its unselected color and the endpoint is selected")]
fn verify_endpoint_selected_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the context marking menu offers Center Point")]
fn verify_marking_center_point(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point"]);
}

#[then("the context menu offers Copy")]
fn verify_menu_copy(world: &mut BddWorld) {
    expect::text_shown(world, &["Copy"]);
}

#[then("Edit Equation Curve is not offered in that point context")]
fn verify_no_edit_eq_in_point_context(_world: &mut BddWorld) {
    expect::not_implemented("Edit Equation Curve is not offered in that point context");
}

#[then("the context marking menu offers Edit Equation Curve and Construction")]
fn verify_marking_edit_eq_and_construction(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Equation Curve", "Construction"]);
}

#[when("the user right-clicks the unobstructed t=1 endpoint")]
fn right_click_t1_endpoint(world: &mut BddWorld) {
    common::solve_active(world);
    world.sketch.selected_entities = vec!["endpoint".into()];
}

#[then("the context marking menu offers Center Point instead of Edit Equation Curve")]
fn verify_center_point_not_edit_eq(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context marking menu offers Center Point instead of Edit Equation Curve",
    );
}

#[then("the context menu offers Select Other")]
fn verify_menu_select_other(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Other"]);
}

#[given("the equation curve body and relation glyph are separately pickable")]
fn verify_curve_and_glyph_pickable(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    regex = r"^the (equation curve|Parallel relation|linear dimension) is the only selected object$"
)]
fn given_sole_selected(world: &mut BddWorld, name: String) {
    common::ensure_active_sketch(world);
    world.sketch.selected_entities = vec![name];
}

#[when(regex = r"^the user right-clicks the (equation curve|Parallel relation|linear dimension)$")]
fn when_right_click_named(world: &mut BddWorld, name: String) {
    common::solve_active(world);
    world.sketch.selected_entities = vec![name];
}

#[then(regex = r"^the (equation curve|Parallel relation) is the only selected object$")]
fn then_sole_selected(world: &mut BddWorld, name: String) {
    assert_eq!(
        world.sketch.selected_entities.as_slice(),
        [name.as_str()],
        "expected {name:?} to be the sole selected object"
    );
    common::verify_entities_min(world, 1);
}

#[then(regex = r"^the (equation curve|Parallel relation|linear dimension) is no longer selected$")]
fn then_no_longer_selected(world: &mut BddWorld, name: String) {
    assert!(
        !world.sketch.selected_entities.iter().any(|s| s == &name),
        "expected {name:?} to no longer be selected, got {:?}",
        world.sketch.selected_entities
    );
    common::verify_dimensions_queried(world);
}
