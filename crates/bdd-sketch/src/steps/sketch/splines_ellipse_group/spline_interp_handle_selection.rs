// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (`sketch/spline-interpolation/handle_selection.rs`, #4306).

use super::{
    super::{
        dimensions_group::annotation, format_text_group::curve_format, pick,
        primitives_group::rect_tool,
    },
    common, handle_pick, spline_draw,
};
use crate::steps::expect;
use crate::{
    steps::sketch3d::spline::interpolation_handles::{
        given_select_interp_first_entity, then_assert_interp_sole_selection,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The size of a view that has room for a menu beside the curve, in centimeters.
const WIDE_VIEW: f64 = 7.0;
/// The distance from the middle of this view up to the curve, as a part of its size.
const CURVE_ABOVE: f64 = 0.3;

#[given("no sketch command is active and the user activates a spline endpoint handle")]
#[given("the user activates an endpoint handle on the interpolation spline")]
#[given("the user activates a spline endpoint handle")]
fn activate_endpoint_handle_step(world: &mut BddWorld) {
    rect_tool::leave(world);
    common::set_spline_handle_live(world, true, 1.0);
}

/// The curve is in the upper part of a wide view. The menu of an empty place is in the middle and in
/// the lower part, and in a near view it covers each place that tells the color of the curve.
#[given("the view separates part of the handle line from the spline curve and endpoint")]
fn handle_has_free_part(world: &mut BddWorld) {
    rect_tool::leave(world);
    let points = spline_draw::spline_points_cm(world);
    let ends = [points.first(), points.last()].map(|end| *end.expect("a fit point"));
    let middle = [0, 1].map(|axis| (ends[0][axis] + ends[1][axis]) / 2.0);
    let below = [middle[0], middle[1] - WIDE_VIEW * CURVE_ABOVE];
    pick::look_at_area(world, below, WIDE_VIEW);
}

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
    handle_pick::click(world, "spline handle");
}

#[then("the handle is the only selected object and the rest of the spline remains unselected")]
#[then("the handle remains selected and highlighted")]
fn handle_is_sole_selection(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return then_assert_interp_sole_selection(world, "handle");
    }
    handle_pick::is_only_selection(world, "spline handle");
}

#[then("the context list shows Activate Handle checked and offers Reset Handle")]
fn context_shows_activate_checked_and_reset(world: &mut BddWorld) {
    curve_format::row_is_checked(world, "Activate Handle");
    curve_format::row_is_offered(world, "Reset Handle");
}

#[then("the marking menu shows Construction checked and offers Centerline")]
fn marking_shows_construction_and_centerline(world: &mut BddWorld) {
    curve_format::row_is_checked(world, "Construction");
    curve_format::row_is_offered(world, "Centerline");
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
    handle_pick::select(world, "spline handle");
}

#[given(
    regex = r"^the (spline handle|spline curve|Parallel constraint|Horizontal constraint|handle constraint|handle|endpoint) is the only selected object$"
)]
fn given_sole_selected(world: &mut BddWorld, name: String) {
    if world.is_sketch3d() {
        return given_select_interp_first_entity(world, &name);
    }
    handle_pick::select(world, &name);
}

#[when(
    regex = r"^the user clicks the (spline body|handle line|Horizontal glyph) without a modifier$"
)]
fn click_target_without_modifier(world: &mut BddWorld, target: String) {
    if world.is_sketch3d() {
        return given_select_interp_first_entity(world, canonical_handle_target(&target));
    }
    handle_pick::click(world, canonical_handle_target(&target));
}

#[when(
    regex = r"^the user right-clicks the (Parallel glyph|spline handle line|handle line|spline body|Horizontal glyph)$"
)]
fn right_click_named_target(world: &mut BddWorld, target: String) {
    if world.is_sketch3d() {
        right_click_sketch3d_spline_target(world, &target);
        return;
    }
    handle_pick::right_click(world, canonical_handle_target(&target));
}

fn right_click_sketch3d_spline_target(world: &mut BddWorld, target: &str) {
    use oblikovati_api::{
        types::{Point, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, Vector},
        wire::SetCameraArgs,
    };
    let aim = |world: &mut BddWorld, eye: [f64; 3], at: [f64; 3], tag: &str| {
        let args = SetCameraArgs {
            eye: Point {
                x: eye[0],
                y: eye[1],
                z: eye[2],
            },
            target: Point {
                x: at[0],
                y: at[1],
                z: at[2],
            },
            up: Vector {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            fov: 45.0_f64.to_radians(),
            ..Default::default()
        };
        let _ = world
            .client()
            .expect("wire client")
            .view()
            .set_camera(&args)
            .expect("view.setCamera");
        crate::steps::shell::capture_and_verify_vulkan_frame(world, tag);
    };
    match target {
        "spline body" => {
            let sid = crate::steps::sketch3d::shared_live::active_sketch3d_index(world);
            let is_cv = crate::steps::sketch3d::shared_live::sketch3d_entities(world, sid)
                .iter()
                .any(|e| e.kind == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref());
            let pt = if is_cv {
                [2.25, 0.5, 0.0]
            } else {
                // Quadratic Lagrange point at t = 0.25 through [0,0], [2,1.5], [4,0] cm — on the
                // curve away from the fit points so right-click hits Curve rather than Point.
                [1.0, 1.125, 0.0]
            };
            aim(
                world,
                [pt[0], pt[1], pt[2] + 15.0],
                pt,
                "spline-body-rclick",
            );
        }
        "handle line" | "spline handle line" => {
            aim(
                world,
                [5.0, 0.0, 0.6],
                [0.0, 0.0, 0.6],
                "spline-handle-rclick",
            );
        }
        _ => {}
    }
    crate::steps::sketch3d::shared_live::right_click_viewport_offset(world, 0, 0);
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
    handle_pick::is_only_selection(world, &result);
}

#[then(
    regex = r"^the (?:context controls|context list) offers? (Hide All Constraints|Reset Handle|Convert to CV Spline|Activate Handle)$"
)]
fn context_offers_action(world: &mut BddWorld, action: String) {
    curve_format::row_is_offered(world, &action);
}

#[when("the user clicks the rectangle dimension label without a modifier")]
fn click_rect_dimension_label(world: &mut BddWorld) {
    annotation::click(world, "10");
}

#[when("the user right-clicks the rectangle dimension label")]
fn right_click_rect_dimension_label(world: &mut BddWorld) {
    annotation::right_click(world, "10");
}

#[then("the dimension is the only selected object")]
fn dimension_sole_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the spline handle line disappears while the spline remains visible")]
#[then("the handle line is no longer displayed")]
fn handle_line_hidden(world: &mut BddWorld) {
    handle_pick::is_drawn(world, false);
}

#[when("the user clicks the former handle-line location away from the spline")]
fn click_former_handle_location(world: &mut BddWorld) {
    handle_pick::click(world, "spline handle");
}

#[then("the dimension marking controls offer Driven Dimension and Dimension Properties")]
fn dimension_marking_offers(world: &mut BddWorld) {
    for row in ["Driven Dimension", "Dimension Properties"] {
        curve_format::row_is_offered(world, row);
    }
}

#[given("the user activates an oblique endpoint handle and applies Horizontal to that handle")]
fn activate_oblique_handle_and_horizontal(world: &mut BddWorld) {
    activate_endpoint_handle_step(world);
    handle_pick::make_horizontal(world);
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
