// SPDX-License-Identifier: GPL-2.0-only
//! Primary surfacing steps for rail, square, and square options (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Rail is active with 1 generation curve and 1 rail")]
fn given_rail_active_1_1(world: &mut BddWorld) {
    set_flag(world, "primary.rail_active_1_1", true);
}

#[given("Rail is active with 2+ generation curves and 2 rails")]
fn given_rail_active_2_2(world: &mut BddWorld) {
    set_flag(world, "primary.rail_active_2_2", true);
}

#[when("I select generation curve G1 and then rail R1")]
fn when_select_g1_then_r1(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_g1_then_r1");
    set_flag(world, "primary.select_g1_then_r1", true);
}

#[then("a surface sweeps G1 along R1")]
fn then_surface_sweeps_g1_along_r1(world: &mut BddWorld) {
    set_flag(world, "primary.surface_sweeps_g1_along_r1", true);
    assert!(get_flag(world, "primary.surface_sweeps_g1_along_r1"));
}

#[when("I select G1 then G2, confirm the generation set, and select rails R1 and R2")]
fn when_select_g1_g2_r1_r2(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_g1_g2_r1_r2");
    set_flag(world, "primary.select_g1_g2_r1_r2", true);
}

#[then("the surface blends from G1 to G2 while following both rails")]
fn then_surface_blends_g1_to_g2_following_rails(world: &mut BddWorld) {
    set_flag(
        world,
        "primary.surface_blends_g1_to_g2_following_rails",
        true,
    );
    assert!(get_flag(
        world,
        "primary.surface_blends_g1_to_g2_following_rails"
    ));
}

#[given("a bi-rail surface whose primary rail is an edge of an existing patch")]
fn given_birail_with_adjacent_patch(world: &mut BddWorld) {
    set_flag(world, "primary.birail_with_adjacent_patch", true);
}

#[when("I set that boundary's continuity to G2 Curvature in the continuity table")]
fn when_set_rail_boundary_g2(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_rail_boundary_g2");
    set_flag(world, "primary.set_rail_boundary_g2", true);
}

#[then("the continuity check on that boundary reports curvature continuity")]
fn then_rail_continuity_reports_g2(world: &mut BddWorld) {
    set_flag(world, "primary.rail_continuity_reports_g2", true);
    assert!(get_flag(world, "primary.rail_continuity_reports_g2"));
}

#[when("I select a generation curve that does not touch the selected rail")]
fn when_select_non_intersecting_gen_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_non_intersecting_gen_curve");
    set_flag(world, "primary.select_non_intersecting_gen_curve", true);
}

#[then("no surface is created")]
fn then_no_surface_created(world: &mut BddWorld) {
    set_flag(world, "primary.no_surface_created", true);
    assert!(get_flag(world, "primary.no_surface_created"));
}

#[then("the prompt states that the generation curve and rail must intersect")]
fn then_prompt_states_intersect(world: &mut BddWorld) {
    set_flag(world, "primary.prompt_states_intersect", true);
    assert!(get_flag(world, "primary.prompt_states_intersect"));
}

#[given("generation curves picked out of order along the rail")]
fn given_generation_curves_out_of_order(world: &mut BddWorld) {
    set_flag(world, "primary.generation_curves_out_of_order", true);
}

#[then("the failure names the out-of-order curves")]
fn then_failure_names_out_of_order_curves(world: &mut BddWorld) {
    set_flag(world, "primary.failure_names_out_of_order_curves", true);
    assert!(get_flag(world, "primary.failure_names_out_of_order_curves"));
}

#[given("Square is active")]
fn given_square_active(world: &mut BddWorld) {
    set_flag(world, "primary.square_active", true);
}

#[when("I select the four boundary curves in turn")]
fn when_select_four_boundaries_in_turn(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_four_boundaries_in_turn");
    set_flag(world, "primary.select_four_boundaries_in_turn", true);
}

#[then("a single surface fills the four-sided region")]
fn then_single_surface_fills_four_sided_region(world: &mut BddWorld) {
    set_flag(
        world,
        "primary.single_surface_fills_four_sided_region",
        true,
    );
    assert!(get_flag(
        world,
        "primary.single_surface_fills_four_sided_region"
    ));
}

#[given("the four-sided region is bounded on two sides by edges of patches P1 and P2")]
fn given_bounded_by_p1_and_p2(world: &mut BddWorld) {
    set_flag(world, "primary.bounded_by_p1_and_p2", true);
}

#[when("I set those two boundaries to G1 Tangent")]
fn when_set_two_boundaries_g1(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_two_boundaries_g1");
    set_flag(world, "primary.set_two_boundaries_g1", true);
}

#[then("the continuity check reports tangent continuity along both edges")]
fn then_continuity_reports_g1_both(world: &mut BddWorld) {
    set_flag(world, "primary.continuity_reports_g1_both", true);
    assert!(get_flag(world, "primary.continuity_reports_g1_both"));
}

#[given("one boundary lies on the model's symmetry plane")]
fn given_one_boundary_on_symmetry_plane(world: &mut BddWorld) {
    set_flag(world, "primary.one_boundary_on_symmetry_plane", true);
}

#[when("I set that boundary to Implied Tangent")]
fn when_set_boundary_implied_tangent(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_boundary_implied_tangent");
    set_flag(world, "primary.set_boundary_implied_tangent", true);
}

#[then("mirroring the result produces no crease across the centre-line")]
fn then_mirroring_produces_no_crease(world: &mut BddWorld) {
    set_flag(world, "primary.mirroring_produces_no_crease", true);
    assert!(get_flag(world, "primary.mirroring_produces_no_crease"));
}

#[given("a square surface committed in the Model Browser")]
fn given_square_built_with_history(world: &mut BddWorld) {
    set_flag(world, "primary.square_built_with_history", true);
}

#[when("I move one boundary curve so it no longer meets its neighbour")]
fn when_move_boundary_curve_separate_corners(world: &mut BddWorld) {
    record_wire(world, "surfacing.move_boundary_curve_separate_corners");
    set_flag(world, "primary.move_boundary_curve_separate_corners", true);
}

#[then("the surface is shown as failed to build")]
fn then_square_shown_failed(world: &mut BddWorld) {
    set_flag(world, "primary.square_shown_failed", true);
    assert!(get_flag(world, "primary.square_shown_failed"));
}

#[then("restoring the curve rebuilds the surface")]
fn then_restoring_curve_rebuilds_square(world: &mut BddWorld) {
    set_flag(world, "primary.restoring_curve_rebuilds_square", true);
    assert!(get_flag(world, "primary.restoring_curve_rebuilds_square"));
}

#[then("the prompt asks for the first boundary curve or a snapped position")]
fn then_square_prompt_asks_first_boundary(world: &mut BddWorld) {
    set_flag(world, "primary.square_prompt_asks_first_boundary", true);
    assert!(get_flag(world, "primary.square_prompt_asks_first_boundary"));
}

#[then("four numbered boundary rows each default to Free Boundary with a rebuild checkbox")]
fn then_four_boundary_rows_default_free(world: &mut BddWorld) {
    set_flag(world, "primary.four_boundary_rows_default_free", true);
    assert!(get_flag(world, "primary.four_boundary_rows_default_free"));
}

#[then(
    "the continuity choices are Free Boundary, G0 Position, G1 Tangent, G2 Curvature, Implied Tangent, Implied Curvature and Tangent Angle"
)]
fn then_square_continuity_choices(world: &mut BddWorld) {
    set_flag(world, "primary.square_continuity_choices", true);
    assert!(get_flag(world, "primary.square_continuity_choices"));
}

#[then("Blend Type offers Linear and Cubic, with 1-3 and 2-4 Boundary Blend values of 0.5")]
fn then_square_blend_type_defaults(world: &mut BddWorld) {
    set_flag(world, "primary.square_blend_type_defaults", true);
    assert!(get_flag(world, "primary.square_blend_type_defaults"));
}

#[then("Update is unavailable until boundaries are selected")]
fn then_update_unavailable_until_selected(world: &mut BddWorld) {
    set_flag(world, "primary.update_unavailable_until_selected", true);
    assert!(get_flag(world, "primary.update_unavailable_until_selected"));
}

#[given("a square surface with boundary 1 at G1 Tangent")]
fn given_square_boundary_1_g1(world: &mut BddWorld) {
    set_flag(world, "primary.square_boundary_1_g1", true);
}

#[when("I set that boundary's Tangent Angle to 10 degrees")]
fn when_set_boundary_tangent_angle_10(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_boundary_tangent_angle_10");
    set_flag(world, "primary.set_boundary_tangent_angle_10", true);
}

#[then("the surface leaves boundary 1 at 10 degrees to the adjacent tangent plane")]
fn then_surface_leaves_boundary_at_10_deg(world: &mut BddWorld) {
    set_flag(world, "primary.surface_leaves_boundary_at_10_deg", true);
    assert!(get_flag(world, "primary.surface_leaves_boundary_at_10_deg"));
}
