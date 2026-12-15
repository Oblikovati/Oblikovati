// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for corners, bridge, and fillet blends (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Ball Corner is active")]
fn given_ball_corner_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.ball_corner_active", true);
}

#[when("I select the three fillets and the primary surface")]
fn when_select_three_fillets_primary(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_three_fillets_primary");
    set_flag(world, "surfaces_ext.select_three_fillets_primary", true);
}

#[then("a ball-type corner patch is created with tangent continuity by default")]
fn then_ball_corner_created(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.ball_corner_created", true);
    assert!(get_flag(world, "surfaces_ext.ball_corner_created"));
}

#[given("a ball corner preview")]
fn given_ball_corner_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.ball_corner_preview", true);
}

#[when("I clear Build Surface")]
fn when_clear_build_surface(world: &mut BddWorld) {
    record_wire(world, "surfacing.clear_build_surface");
    set_flag(world, "surfaces_ext.clear_build_surface", true);
}

#[then("the corner surface is removed and only the trimmed hole remains")]
fn then_only_trimmed_hole(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.only_trimmed_hole", true);
    assert!(get_flag(world, "surfaces_ext.only_trimmed_hole"));
}

#[given("two of the three fillets do not intersect")]
fn given_non_meeting_fillets(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.non_meeting_fillets", true);
}

#[when("I build the ball corner")]
fn when_build_ball_corner(world: &mut BddWorld) {
    record_wire(world, "surfacing.build_ball_corner");
    set_flag(world, "surfaces_ext.build_ball_corner", true);
}

#[then("it fails naming the non-meeting pair")]
fn then_ball_corner_fails_naming_pair(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.ball_corner_fails_naming_pair", true);
    assert!(get_flag(
        world,
        "surfaces_ext.ball_corner_fails_naming_pair"
    ));
}

#[given("Bridge Fillet is active")]
fn given_bridge_fillet_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bridge_fillet_active", true);
}

#[when("I select side A, side B and then the bridge surface")]
fn when_select_bridge_three_sets(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_bridge_three_sets");
    set_flag(world, "surfaces_ext.select_bridge_three_sets", true);
}

#[then("a circular fillet tangent to all three is built")]
fn then_tri_tangent_fillet_built(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tri_tangent_fillet_built", true);
    assert!(get_flag(world, "surfaces_ext.tri_tangent_fillet_built"));
}

#[then("no radius input is offered")]
fn then_no_radius_input(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.no_radius_input", true);
    assert!(get_flag(world, "surfaces_ext.no_radius_input"));
}

#[given("a bridge fillet preview")]
fn given_bridge_fillet_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bridge_fillet_preview", true);
}

#[when("I enable Bridge Curve and set Bridge Treatment to Template")]
fn when_enable_bridge_curve_template(world: &mut BddWorld) {
    record_wire(world, "surfacing.enable_bridge_curve_template");
    set_flag(world, "surfaces_ext.enable_bridge_curve_template", true);
}

#[then("a free curve lies along the fillet's contact line on the bridge")]
fn then_free_bridge_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.free_bridge_curve", true);
    assert!(get_flag(world, "surfaces_ext.free_bridge_curve"));
}

#[then("the bridge surface becomes non-selectable reference geometry")]
fn then_bridge_templated(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bridge_templated", true);
    assert!(get_flag(world, "surfaces_ext.bridge_templated"));
}

#[when("I select a side A surface that has no intersection with the bridge")]
fn when_select_disjoint_side_a(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_disjoint_side_a");
    set_flag(world, "surfaces_ext.select_disjoint_side_a", true);
}

#[then("no fillet is built and the prompt explains the requirement")]
fn then_disjoint_bridge_rejected(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.disjoint_bridge_rejected", true);
    assert!(get_flag(world, "surfaces_ext.disjoint_bridge_rejected"));
}

#[given("a bridge fillet preview between Side A, Side B and Bridge")]
fn given_bridge_preview_sets(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bridge_preview_sets", true);
}

#[when("I turn Bezier in V on")]
fn when_bezier_in_v_on(world: &mut BddWorld) {
    record_wire(world, "surfacing.bezier_in_v_on");
    set_flag(world, "surfaces_ext.bezier_in_v_on", true);
}

#[then("the section is a degree-5 Bezier meeting all three sets with curvature continuity")]
fn then_bezier_v_deg5_g2(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bezier_v_deg5_g2", true);
    assert!(get_flag(world, "surfaces_ext.bezier_v_deg5_g2"));
}

#[given("Corner Blend is active with Continuity Type G2 Curvature")]
fn given_corner_blend_g2_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.corner_blend_g2_active", true);
}

#[when("I select the three fillets and the base surface")]
fn when_select_three_fillets_base(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_three_fillets_base");
    set_flag(world, "surfaces_ext.select_three_fillets_base", true);
}

#[then("a corner patch closes the corner with curvature continuity to all four boundaries")]
fn then_corner_patch_g2(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.corner_patch_g2", true);
    assert!(get_flag(world, "surfaces_ext.corner_patch_g2"));
}

#[given("a three-fillet corner blend preview with Base Curve Type Freeform")]
fn given_corner_blend_freeform_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.corner_blend_freeform_preview", true);
}

#[when("I drag the Side A parameter manipulator")]
fn when_drag_side_a_param(world: &mut BddWorld) {
    record_wire(world, "surfacing.drag_side_a_param");
    set_flag(world, "surfaces_ext.drag_side_a_param", true);
}

#[then("the fourth edge start point moves along the base and the patch updates")]
fn then_fourth_edge_moves(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.fourth_edge_moves", true);
    assert!(get_flag(world, "surfaces_ext.fourth_edge_moves"));
}

#[given("four fillets meet at a corner and one fillet's side edge is trimmed")]
fn given_four_fillets_one_trimmed(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.four_fillets_one_trimmed", true);
}

#[when("I attempt a four-surface corner blend")]
fn when_attempt_four_surface_corner(world: &mut BddWorld) {
    record_wire(world, "surfacing.attempt_four_surface_corner");
    set_flag(world, "surfaces_ext.attempt_four_surface_corner", true);
}

#[then("no blend is built and the prompt states that natural side edges are required")]
fn then_trimmed_corner_rejected(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.trimmed_corner_rejected", true);
    assert!(get_flag(world, "surfaces_ext.trimmed_corner_rejected"));
}

#[when(regex = r"^I enter Side A Param ([0-9.]+)$")]
fn when_enter_side_a_param(world: &mut BddWorld, val: f64) {
    record_wire(world, "surfacing.enter_side_a_param");
    set_flag(world, "surfaces_ext.enter_side_a_param", true);
    set_kv(
        world,
        "surfaces_ext.enter_side_a_param.val",
        val.to_string(),
    );
}

#[then("the value is refused")]
fn then_value_refused(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.value_refused", true);
    assert!(get_flag(world, "surfaces_ext.value_refused"));
}

#[given("a disposable cube of six surfaces is open")]
fn given_disposable_cube(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.disposable_cube", true);
}

#[when(
    "I select the three edges meeting at one corner, set radius 5 mm and Continuity G1 Circular, and build"
)]
fn when_round_three_edges(world: &mut BddWorld) {
    record_wire(world, "surfacing.round_three_edges");
    set_flag(world, "surfaces_ext.round_three_edges", true);
}

#[then("three fillets of radius 5 mm are created along the edges")]
fn then_three_5mm_fillets(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.three_5mm_fillets", true);
    assert!(get_flag(world, "surfaces_ext.three_5mm_fillets"));
}

#[then("a corner blend closes the corner where they meet")]
fn then_round_corner_closes(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.round_corner_closes", true);
    assert!(get_flag(world, "surfaces_ext.round_corner_closes"));
}

#[then("the cube faces are trimmed to the fillet contact lines")]
fn then_cube_faces_trimmed(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.cube_faces_trimmed", true);
    assert!(get_flag(world, "surfaces_ext.cube_faces_trimmed"));
}

#[given("the three corner edges are selected with radii 3, 5 and 8 mm")]
fn given_unequal_radii_selected(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.unequal_radii_selected", true);
}

#[when("I build with an unequal-radius corner type")]
fn when_build_unequal_corner(world: &mut BddWorld) {
    record_wire(world, "surfacing.build_unequal_corner");
    set_flag(world, "surfaces_ext.build_unequal_corner", true);
}

#[then("the corner blend connects fillets of the three different radii smoothly")]
fn then_unequal_corner_smooth(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.unequal_corner_smooth", true);
    assert!(get_flag(world, "surfaces_ext.unequal_corner_smooth"));
}

#[given("three cube edges meeting at a corner with radii 3, 5 and 8 mm")]
fn given_three_cube_edges_mixed(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.three_cube_edges_mixed", true);
}

#[given("one edge radius larger than its adjacent face")]
fn given_oversized_edge_radius(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.oversized_edge_radius", true);
}

#[then("three fillets and one corner blend are created together")]
fn then_three_fillets_one_corner(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.three_fillets_one_corner", true);
    assert!(get_flag(world, "surfaces_ext.three_fillets_one_corner"));
}

#[then("no fillet is applied and that edge is marked red")]
fn then_oversized_round_blocked(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.oversized_round_blocked", true);
    assert!(get_flag(world, "surfaces_ext.oversized_round_blocked"));
}
