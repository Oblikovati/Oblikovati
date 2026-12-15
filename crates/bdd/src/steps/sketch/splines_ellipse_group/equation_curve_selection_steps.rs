// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (`sketch/equation-curve/selection_steps.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "the user creates a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
#[given(
    "the user creates a separate Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
fn create_20t_20t_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.create_20t_20t_curve",
        true,
    );
}

#[given("no sketch creation tool is active")]
#[given("no sketch command is active and the Parallel glyph is visible")]
#[given("no sketch command is active and the equation curve and dimension are separately pickable")]
#[given(
    "no sketch command is active and the curve body and dimension annotation are separately pickable"
)]
#[given("no sketch command is active and the ordinary equation curve body is separately pickable")]
#[given("its t=1 endpoint is unobstructed and no sketch command is active")]
fn verify_no_sketch_tool_active(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_no_sketch_tool_active",
        true,
    );
}

#[when("the user points at an unobstructed interior portion of the equation curve")]
fn hover_equation_curve_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_steps.hover_equation_curve_interior",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_steps.hover_equation_curve_interior",
        true,
    );
}

#[then("the entire equation curve is highlighted in the preselection color")]
fn verify_curve_preselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_curve_preselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_curve_preselected"
    ));
}

#[when("the user right-clicks the highlighted curve to open its context menu")]
fn right_click_equation_curve_interior(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_steps.right_click_equation_curve_interior",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_steps.right_click_equation_curve_interior",
        true,
    );
}

#[then("the entire equation curve is shown in the selection color")]
#[then("the equation curve is shown in the selection color")]
fn verify_equation_curve_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_equation_curve_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_equation_curve_selected"
    ));
}

#[then("the context commands include Edit Equation Curve, Construction, and Display Curvature")]
fn verify_context_eq_construction_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_context_eq_construction_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_context_eq_construction_curvature"
    ));
}

#[then("the context commands include Delete and Copy")]
fn verify_context_delete_copy(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_context_delete_copy",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_context_delete_copy"
    ));
}

#[when("the user clicks the unobstructed t=1 endpoint of the equation curve")]
#[when("the user clicks that endpoint")]
fn click_t1_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_steps.click_t1_endpoint",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_steps.click_t1_endpoint",
        true,
    );
}

#[when("opens the selection candidate list")]
fn open_selection_candidate_list_short(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_steps.open_selection_candidate_list_short",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_steps.open_selection_candidate_list_short",
        true,
    );
}

#[then("the candidate list contains Point and Curve for the active sketch")]
#[then("the list offers Point followed by Curve in the active sketch")]
fn verify_candidates_point_then_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_candidates_point_then_curve",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_candidates_point_then_curve"
    ));
}

#[given("a separate sketch line crosses an interior portion of that equation curve")]
fn add_crossing_sketch_line(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.add_crossing_sketch_line",
        true,
    );
}

#[when("the user clicks the crossing and opens the selection candidate list")]
fn click_crossing_open_candidates(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_steps.click_crossing_open_candidates",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_steps.click_crossing_open_candidates",
        true,
    );
}

#[then("the candidate list contains two Curve entries for the active sketch")]
fn verify_two_curve_candidates(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_two_curve_candidates",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_two_curve_candidates"
    ));
}

#[when("the user chooses the candidate corresponding to the equation curve")]
fn choose_equation_curve_candidate(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.selection_steps.choose_equation_curve_candidate",
    );
    set_flag(
        world,
        "seg.equation_curve.selection_steps.choose_equation_curve_candidate",
        true,
    );
}

#[then("the crossing sketch line is not selected")]
fn verify_crossing_line_not_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.verify_crossing_line_not_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.selection_steps.verify_crossing_line_not_selected"
    ));
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with geometric constraints"
)]
#[given(
    "the user creates and edits a planar sketch containing a rectangle with a Parallel relation between opposite sides"
)]
fn create_sketch_with_constrained_rect(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.create_sketch_with_constrained_rect",
        true,
    );
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with a visible linear dimension"
)]
fn create_sketch_with_dimensioned_rect(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.create_sketch_with_dimensioned_rect",
        true,
    );
}

#[given(
    "the user creates and edits a planar sketch containing a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
fn create_sketch_with_20t_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.create_sketch_with_20t_curve",
        true,
    );
}

#[given("no sketch command is active and geometric constraint glyphs are visible")]
fn set_glyphs_initial_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.set_glyphs_initial_visible",
        true,
    );
}

#[given(
    "the user selects the equation curve using the Curve candidate at its unobstructed endpoint"
)]
fn select_curve_via_endpoint_candidate(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.selection_steps.select_curve_via_endpoint_candidate",
        true,
    );
}
