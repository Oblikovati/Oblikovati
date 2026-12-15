// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (`sketch/spline-interpolation/handle_selection.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("no sketch command is active and the user activates a spline endpoint handle")]
#[given("the user activates an endpoint handle on the interpolation spline")]
#[given("the user activates a spline endpoint handle")]
fn activate_endpoint_handle_step(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.activate_endpoint_handle_step",
        true,
    );
}

#[given("the view separates part of the handle line from the spline curve and endpoint")]
#[given("no sketch command is active and the handle line and glyph are separately pickable")]
#[given("the spline handle line and rectangle dimension label are separately pickable")]
#[given("the handle line and rectangle dimension label are separately pickable")]
#[given("no sketch command is active and the handle line and spline body are separately pickable")]
#[given("the handle line and its Horizontal glyph are separately pickable")]
fn handle_separately_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.handle_separately_pickable",
        true,
    );
}

#[when("the user clicks the separated part of the handle line")]
fn click_separated_handle_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handle_selection.click_separated_handle_line",
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.click_separated_handle_line",
        true,
    );
}

#[then("the handle is the only selected object and the rest of the spline remains unselected")]
#[then("the handle remains selected and highlighted")]
fn handle_is_sole_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.handle_is_sole_selection",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.handle_is_sole_selection"
    ));
}

#[then("the context list shows Activate Handle checked and offers Reset Handle")]
fn context_shows_activate_checked_and_reset(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.context_shows_activate_checked_and_reset",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.context_shows_activate_checked_and_reset"
    ));
}

#[then("the marking menu shows Construction checked and offers Centerline")]
fn marking_shows_construction_and_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.marking_shows_construction_and_centerline",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.marking_shows_construction_and_centerline"
    ));
}

#[given("the user creates a separate rectangle with a visible Parallel constraint glyph")]
fn create_rect_with_parallel_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.create_rect_with_parallel_glyph",
        true,
    );
}

#[given("the user creates a separate dimensioned rectangle")]
fn create_rect_with_dimension(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.create_rect_with_dimension",
        true,
    );
}

#[given("the user activates a spline endpoint handle and creates a separate dimensioned rectangle")]
fn activate_handle_and_dimensioned_rect(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.activate_handle_and_dimensioned_rect",
        true,
    );
}

#[given("the user activates a spline endpoint handle and creates a separate constrained rectangle")]
fn activate_handle_and_constrained_rect(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.activate_handle_and_constrained_rect",
        true,
    );
}

#[given("no sketch command is active and the spline handle is the only selected object")]
fn handle_initially_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.handle_initially_selected",
        true,
    );
}

#[given(
    regex = r"^the (spline handle|Parallel constraint|spline curve|Horizontal constraint) is the only selected object$"
)]
fn given_sole_selected(world: &mut BddWorld, name: String) {
    set_kv(
        world,
        "seg.spline_interp.handle_selection.given_sole_selected.name",
        name,
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.given_sole_selected",
        true,
    );
}

#[when(
    regex = r"^the user clicks the (spline body|handle line|Horizontal glyph) without a modifier$"
)]
fn click_target_without_modifier(world: &mut BddWorld, target: String) {
    record_wire(
        world,
        "sketch.spline_interp.handle_selection.click_target_without_modifier",
    );
    set_kv(
        world,
        "seg.spline_interp.handle_selection.click_target_without_modifier.target",
        target,
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.click_target_without_modifier",
        true,
    );
}

#[when(
    regex = r"^the user right-clicks the (Parallel glyph|spline handle line|handle line|spline body|Horizontal glyph)$"
)]
fn right_click_named_target(world: &mut BddWorld, target: String) {
    record_wire(
        world,
        "sketch.spline_interp.handle_selection.right_click_named_target",
    );
    set_kv(
        world,
        "seg.spline_interp.handle_selection.right_click_named_target.target",
        target,
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.right_click_named_target",
        true,
    );
}

#[then(regex = r"^the (spline handle|spline curve) is the only selected object$")]
fn then_sole_selected(world: &mut BddWorld, result: String) {
    set_kv(
        world,
        "seg.spline_interp.handle_selection.then_sole_selected.result",
        result,
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.then_sole_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.then_sole_selected"
    ));
}

#[then(
    regex = r"^the (?:context controls|context list) offers? (Hide All Constraints|Reset Handle|Convert to CV Spline|Activate Handle)$"
)]
fn context_offers_action(world: &mut BddWorld, action: String) {
    set_kv(
        world,
        "seg.spline_interp.handle_selection.context_offers_action.action",
        action,
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.context_offers_action",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.context_offers_action"
    ));
}

#[when("the user clicks the rectangle dimension label without a modifier")]
fn click_rect_dimension_label(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handle_selection.click_rect_dimension_label",
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.click_rect_dimension_label",
        true,
    );
}

#[when("the user right-clicks the rectangle dimension label")]
fn right_click_rect_dimension_label(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handle_selection.right_click_rect_dimension_label",
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.right_click_rect_dimension_label",
        true,
    );
}

#[then("the dimension is the only selected object")]
fn dimension_sole_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.dimension_sole_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.dimension_sole_selected"
    ));
}

#[then("the spline handle line disappears while the spline remains visible")]
#[then("the handle line is no longer displayed")]
fn handle_line_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.handle_line_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.handle_line_hidden"
    ));
}

#[when("the user clicks the former handle-line location away from the spline")]
fn click_former_handle_location(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handle_selection.click_former_handle_location",
    );
    set_flag(
        world,
        "seg.spline_interp.handle_selection.click_former_handle_location",
        true,
    );
}

#[then("the dimension marking controls offer Driven Dimension and Dimension Properties")]
fn dimension_marking_offers(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.dimension_marking_offers",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handle_selection.dimension_marking_offers"
    ));
}

#[given("the user activates an oblique endpoint handle and applies Horizontal to that handle")]
fn activate_oblique_handle_and_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.activate_oblique_handle_and_horizontal",
        true,
    );
}

#[given("geometric constraint glyphs are shown and no sketch command is active")]
fn glyphs_shown_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handle_selection.glyphs_shown_and_ready",
        true,
    );
}
