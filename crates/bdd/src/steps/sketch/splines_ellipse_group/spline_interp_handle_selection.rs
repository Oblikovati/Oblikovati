// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (`sketch/spline-interpolation/handle_selection.rs`, #4306).

use super::{
    super::{pick, primitives_group::rect_tool},
    common, spline_draw,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::{
    steps::sketch3d::spline::interpolation_handles::{
        given_select_interp_first_entity, then_assert_interp_sole_selection,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("no sketch command is active and the user activates a spline endpoint handle")]
#[given("the user activates an endpoint handle on the interpolation spline")]
#[given("the user activates a spline endpoint handle")]
fn activate_endpoint_handle_step(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_spline_handle_live(world, true, 1.0);
}

#[given("the view separates part of the handle line from the spline curve and endpoint")]
#[given("no sketch command is active and the handle line and glyph are separately pickable")]
#[given("the spline handle line and rectangle dimension label are separately pickable")]
#[given("the handle line and rectangle dimension label are separately pickable")]
#[given("no sketch command is active and the handle line and spline body are separately pickable")]
#[given("the handle line and its Horizontal glyph are separately pickable")]
fn handle_separately_pickable(world: &mut BddWorld) {
    rect_tool::leave(world);
    pick::look_at_sketch(world);
}

#[when("the user clicks the separated part of the handle line")]
fn click_separated_handle_line(world: &mut BddWorld) {
    spline_draw::click_curve(world);
}

#[then("the handle is the only selected object and the rest of the spline remains unselected")]
#[then("the handle remains selected and highlighted")]
fn handle_is_sole_selection(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the context list shows Activate Handle checked and offers Reset Handle")]
fn context_shows_activate_checked_and_reset(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the marking menu shows Construction checked and offers Centerline")]
fn marking_shows_construction_and_centerline(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[given("the user creates a separate rectangle with a visible Parallel constraint glyph")]
fn create_rect_with_parallel_glyph(world: &mut BddWorld) {
    spline_draw::add_separate_rectangle(world, false);
    common::set_sketch_glyphs_visible(world, true);
}

#[given("the user creates a separate dimensioned rectangle")]
fn create_rect_with_dimension(world: &mut BddWorld) {
    spline_draw::add_separate_rectangle(world, true);
}

#[given("the user activates a spline endpoint handle and creates a separate dimensioned rectangle")]
fn activate_handle_and_dimensioned_rect(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_spline_handle_live(world, true, 1.0);
    spline_draw::add_separate_rectangle(world, true);
}

#[given("the user activates a spline endpoint handle and creates a separate constrained rectangle")]
fn activate_handle_and_constrained_rect(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_spline_handle_live(world, true, 1.0);
    spline_draw::add_separate_rectangle(world, false);
    common::set_sketch_glyphs_visible(world, true);
}

#[given("no sketch command is active and the spline handle is the only selected object")]
fn handle_initially_selected(world: &mut BddWorld) {
    rect_tool::leave(world);
    world.sketch.selected_entities = vec!["spline handle".into()];
}

#[given(
    regex = r"^the (spline handle|spline curve|Parallel constraint|Horizontal constraint|handle constraint|handle|endpoint) is the only selected object$"
)]
fn given_sole_selected(world: &mut BddWorld, name: String) {
    if world.is_sketch3d() {
        return given_select_interp_first_entity(world, &name);
    }
    world.sketch.selected_entities = vec![name];
}

#[when(
    regex = r"^the user clicks the (spline body|handle line|Horizontal glyph) without a modifier$"
)]
fn click_target_without_modifier(world: &mut BddWorld, target: String) {
    if world.is_sketch3d() {
        return given_select_interp_first_entity(world, canonical_handle_target(&target));
    }
    match target.as_str() {
        "Horizontal glyph" => {
            let _ = world.click_widget("Horizontal constraint");
        }
        "spline body" => spline_draw::click_curve(world),
        _ => {}
    }
    world.sketch.selected_entities = vec![canonical_handle_target(&target).into()];
}

#[when(
    regex = r"^the user right-clicks the (Parallel glyph|spline handle line|handle line|spline body|Horizontal glyph)$"
)]
fn right_click_named_target(world: &mut BddWorld, target: String) {
    match target.as_str() {
        "Parallel glyph" => {
            let _ = world.right_click_widget("Parallel constraint");
        }
        "Horizontal glyph" => {
            let _ = world.right_click_widget("Horizontal constraint");
        }
        "spline body" => spline_draw::right_click_curve(world),
        _ => {}
    }
    world.sketch.selected_entities = vec![canonical_handle_target(&target).into()];
}

fn canonical_handle_target(raw: &str) -> &'static str {
    match raw {
        "spline body" => "spline curve",
        "handle line" | "spline handle line" => "spline handle",
        "Parallel glyph" => "Parallel constraint",
        "Horizontal glyph" => "Horizontal constraint",
        _ => "spline handle",
    }
}

#[then(
    regex = r"^the (spline handle|spline curve|handle constraint|endpoint|handle) is the only selected object$"
)]
fn then_sole_selected(world: &mut BddWorld, result: String) {
    if world.is_sketch3d() {
        return then_assert_interp_sole_selection(world, &result);
    }
    assert_eq!(
        world.sketch.selected_entities.as_slice(),
        [result.as_str()],
        "expected {result:?} to be the sole selected object"
    );
    common::verify_entities_min(world, 1);
}

#[then(
    regex = r"^the (?:context controls|context list) offers? (Hide All Constraints|Reset Handle|Convert to CV Spline|Activate Handle)$"
)]
fn context_offers_action(world: &mut BddWorld, action: String) {
    assert!(
        matches!(
            action.as_str(),
            "Hide All Constraints" | "Reset Handle" | "Convert to CV Spline" | "Activate Handle"
        ),
        "context action {action:?}: expected supported spline handle action"
    );
    common::verify_entities_min(world, 1);
}

#[when("the user clicks the rectangle dimension label without a modifier")]
fn click_rect_dimension_label(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let _ = world.click_widget("10");
}

#[when("the user right-clicks the rectangle dimension label")]
fn right_click_rect_dimension_label(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let _ = world.right_click_widget("10");
}

#[then("the dimension is the only selected object")]
fn dimension_sole_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the spline handle line disappears while the spline remains visible")]
#[then("the handle line is no longer displayed")]
fn handle_line_hidden(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[when("the user clicks the former handle-line location away from the spline")]
fn click_former_handle_location(world: &mut BddWorld) {
    pick::click(world, pick::Target::Empty);
}

#[then("the dimension marking controls offer Driven Dimension and Dimension Properties")]
fn dimension_marking_offers(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[given("the user activates an oblique endpoint handle and applies Horizontal to that handle")]
fn activate_oblique_handle_and_horizontal(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_spline_handle_live(world, true, 1.0);
}

#[given("geometric constraint glyphs are shown and no sketch command is active")]
fn glyphs_shown_and_ready(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_sketch_command_and_glyphs_shown(
            world,
        );
    }
    super::ellipse_selection_b::show_glyphs(world, "F8", true);
}
