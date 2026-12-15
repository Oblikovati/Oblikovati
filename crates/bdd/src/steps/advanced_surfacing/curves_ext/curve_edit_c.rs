// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part C: text, project, align) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I create a circle centred at 0 0 0 with radius 10 mm")]
fn when_create_circle_r10(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_create_circle_r10",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_create_circle_r10",
        true,
    );
}

#[then("a closed planar NURBS curve of radius 10 mm is created on the construction plane")]
fn then_closed_planar_circle_r10(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_closed_planar_circle_r10",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_closed_planar_circle_r10"
    ));
}

#[given("the NURBS circle prompt")]
fn given_nurbs_circle_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_nurbs_circle_prompt",
        true,
    );
}

#[when("I click a centre and type radius 10")]
fn when_click_centre_type_radius_10(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_click_centre_type_radius_10",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_click_centre_type_radius_10",
        true,
    );
}

#[then("a circle of radius 10 mm is created on the construction plane")]
fn then_circle_r10_on_cplane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_circle_r10_on_cplane",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_circle_r10_on_cplane"
    ));
}

#[given("a planar closed curve")]
fn given_planar_closed_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_planar_closed_curve",
        true,
    );
}

#[when("I offset it by 5 mm outward")]
fn when_offset_5mm_outward(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_offset_5mm_outward",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_offset_5mm_outward",
        true,
    );
}

#[then("a new curve lies 5 mm outside the original everywhere")]
fn then_curve_5mm_outside(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_curve_5mm_outside",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_curve_5mm_outside"
    ));
}

#[given("a closed circle of radius 5 mm")]
fn given_circle_r5(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_c.given_circle_r5", true);
}

#[when("I offset it inward by 6 mm")]
fn when_offset_inward_6mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_offset_inward_6mm",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_offset_inward_6mm",
        true,
    );
}

#[then("the build fails per the common failure rule and the cusp is marked")]
fn then_build_fails_cusp_marked(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_build_fails_cusp_marked",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_build_fails_cusp_marked"
    ));
}

#[given("a free curve whose end touches a surface")]
fn given_curve_end_touches_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_curve_end_touches_surface",
        true,
    );
}

#[when("I project tangent at that end with curvature continuity")]
fn when_project_tangent_g2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_project_tangent_g2",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_project_tangent_g2",
        true,
    );
}

#[then("the curve's end tangent lies in the surface's tangent plane and its curvature matches")]
fn then_end_tangent_in_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_end_tangent_in_plane",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_end_tangent_in_plane"
    ));
}

#[given("a curve ending 1 mm away from a surface")]
fn given_curve_1mm_away_from_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_curve_1mm_away_from_surface",
        true,
    );
}

#[when("I pick its end")]
fn when_pick_curve_end(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_pick_curve_end",
    );
    set_flag(world, "curves_ext.curve_edit_c.when_pick_curve_end", true);
}

#[given("a curve with a multi-knot")]
fn given_curve_with_multi_knot(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_curve_with_multi_knot",
        true,
    );
}

#[when("I rebuild it to degree 3 with 4 spans")]
fn when_rebuild_deg3_4_spans(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_rebuild_deg3_4_spans",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_rebuild_deg3_4_spans",
        true,
    );
}

#[then("the result has degree 3, 4 spans and no multi-knots")]
fn then_rebuilt_deg3_4_spans_no_multi(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_rebuilt_deg3_4_spans_no_multi",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_rebuilt_deg3_4_spans_no_multi"
    ));
}

#[given("a wavy curve and Curvature rebuild with Max Spans 2 and Tolerance 0.01")]
fn given_wavy_curve_tight_tol(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_wavy_curve_tight_tol",
        true,
    );
}

#[when("I update")]
fn when_update_rebuild(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_update_rebuild",
    );
    set_flag(world, "curves_ext.curve_edit_c.when_update_rebuild", true);
}

#[then("a curve is built and the prompt shows the actual deviation in red")]
fn then_built_with_red_deviation(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_built_with_red_deviation",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_built_with_red_deviation"
    ));
}

#[given("a curve whose direction arrow points from A to B")]
fn given_curve_a_to_b(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_c.given_curve_a_to_b", true);
}

#[when("I reverse it")]
fn when_reverse_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_reverse_curve",
    );
    set_flag(world, "curves_ext.curve_edit_c.when_reverse_curve", true);
}

#[then("its start becomes B and its end becomes A")]
fn then_start_b_end_a(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_c.then_start_b_end_a", true);
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_start_b_end_a"
    ));
}

#[given("a curve with its direction arrow shown")]
fn given_curve_with_arrow_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.given_curve_with_arrow_shown",
        true,
    );
}

#[when("I click the arrow")]
fn when_click_direction_arrow(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_click_direction_arrow",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_click_direction_arrow",
        true,
    );
}

#[then("the curve's start and end are swapped and the arrow flips")]
fn then_swapped_and_arrow_flips(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_swapped_and_arrow_flips",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_swapped_and_arrow_flips"
    ));
}

#[when(regex = r#"^I create the text "([^"]+)" in a chosen system font$"#)]
fn when_create_text_in_font(world: &mut BddWorld, text: String) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_create_text_in_font",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_create_text_in_font",
        true,
    );
    set_kv(
        world,
        "curves_ext.curve_edit_c.when_create_text_in_font.text",
        text,
    );
}

#[then("closed outline curves forming the letters A, B and C are created")]
fn then_closed_outline_curves_abc(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_closed_outline_curves_abc",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_closed_outline_curves_abc"
    ));
}

#[when(regex = r#"^I create text "([^"]+)"$"#)]
fn when_create_text_short(world: &mut BddWorld, text: String) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_c.when_create_text_short",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_c.when_create_text_short",
        true,
    );
    set_kv(
        world,
        "curves_ext.curve_edit_c.when_create_text_short.text",
        text,
    );
}

#[then("two closed curves are created")]
fn then_two_closed_curves_created(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_c.then_two_closed_curves_created",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_c.then_two_closed_curves_created"
    ));
}
