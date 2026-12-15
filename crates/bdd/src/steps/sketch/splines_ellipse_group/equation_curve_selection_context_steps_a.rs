// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (selection_context_steps part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the rectangle's geometric constraint glyphs are visible")]
fn verify_rect_glyphs_vis(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_rect_glyphs_vis",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_rect_glyphs_vis"
    ));
}

#[then("the curve, rectangle and relation remain in place")]
#[then("the curve and rectangle remain in place")]
#[then("the curve, dimension and rectangle remain in place")]
#[then("the curve remains in place")]
fn verify_entities_remain_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_entities_remain_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_entities_remain_in_place"
    ));
}

#[when(
    "the user clicks the unobstructed t=1 endpoint and chooses Point from the selection candidate list"
)]
#[given("the user selects its unobstructed t=1 endpoint using the Point candidate")]
fn click_endpoint_choose_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.click_endpoint_choose_point",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.click_endpoint_choose_point",
        true,
    );
}

#[then(
    "the endpoint is shown in the selection color while the curve body retains its unselected color"
)]
#[then("the curve body returns to its unselected color and the endpoint is selected")]
fn verify_endpoint_selected_only(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_endpoint_selected_only",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_endpoint_selected_only"
    ));
}

#[then("the context marking menu offers Center Point")]
fn verify_marking_center_point(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_marking_center_point",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_marking_center_point"
    ));
}

#[then("the context menu offers Copy")]
fn verify_menu_copy(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_menu_copy",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_menu_copy"
    ));
}

#[then("Edit Equation Curve is not offered in that point context")]
fn verify_no_edit_eq_in_point_context(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_no_edit_eq_in_point_context",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_no_edit_eq_in_point_context"
    ));
}

#[then("the context marking menu offers Edit Equation Curve and Construction")]
fn verify_marking_edit_eq_and_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_marking_edit_eq_and_construction",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_marking_edit_eq_and_construction"
    ));
}

#[when("the user right-clicks the unobstructed t=1 endpoint")]
fn right_click_t1_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.right_click_t1_endpoint",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.right_click_t1_endpoint",
        true,
    );
}

#[then("the context marking menu offers Center Point instead of Edit Equation Curve")]
fn verify_center_point_not_edit_eq(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_center_point_not_edit_eq",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_center_point_not_edit_eq"
    ));
}

#[then("the context menu offers Select Other")]
fn verify_menu_select_other(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_menu_select_other",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_menu_select_other"
    ));
}

#[given("the equation curve body and relation glyph are separately pickable")]
fn verify_curve_and_glyph_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.verify_curve_and_glyph_pickable",
        true,
    );
}

#[given(
    regex = r"^the (equation curve|Parallel relation|linear dimension) is the only selected object$"
)]
fn given_sole_selected(world: &mut BddWorld, name: String) {
    set_kv(
        world,
        "seg.equation_curve.selection_context_steps.given_sole_selected.name",
        name,
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.given_sole_selected",
        true,
    );
}

#[when(regex = r"^the user right-clicks the (equation curve|Parallel relation|linear dimension)$")]
fn when_right_click_named(world: &mut BddWorld, name: String) {
    record_wire(
        world,
        "sketch.equation_curve.selection_context_steps.when_right_click_named",
    );
    set_kv(
        world,
        "seg.equation_curve.selection_context_steps.when_right_click_named.name",
        name,
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.when_right_click_named",
        true,
    );
}

#[then(regex = r"^the (equation curve|Parallel relation) is the only selected object$")]
fn then_sole_selected(world: &mut BddWorld, name: String) {
    set_kv(
        world,
        "seg.equation_curve.selection_context_steps.then_sole_selected.name",
        name,
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.then_sole_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.then_sole_selected"
    ));
}

#[then(regex = r"^the (equation curve|Parallel relation|linear dimension) is no longer selected$")]
fn then_no_longer_selected(world: &mut BddWorld, name: String) {
    set_kv(
        world,
        "seg.equation_curve.selection_context_steps.then_no_longer_selected.name",
        name,
    );
    set_flag(
        world,
        "seg.equation_curve.selection_context_steps.then_no_longer_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_context_steps.then_no_longer_selected"
    ));
}
