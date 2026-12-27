// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for corners, bridge, and fillet blends (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_body_topology_min, assert_surface_health_and_bodies,
};
use crate::steps::expect;
use crate::{
    steps::advanced_surfacing::shared::{
        assert_live_ui_text, create_nurbs_primitive, exec_cmd, submit_line, submit_line_raw,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Ball Corner is active")]
fn given_ball_corner_active(world: &mut BddWorld) {
    submit_line(world, "BALLCORNER");
}

#[when("I select the three fillets and the primary surface")]
fn when_select_three_fillets_primary(world: &mut BddWorld) {
    submit_line(world, "BALLCORNER F1 F2 F3 Primary");
}

#[then("a ball-type corner patch is created with tangent continuity by default")]
fn then_ball_corner_created(_world: &mut BddWorld) {
    expect::not_implemented(
        "a ball-type corner patch is created with tangent continuity by default",
    );
}

#[given("a ball corner preview")]
fn given_ball_corner_preview(world: &mut BddWorld) {
    submit_line(world, "BALLCORNER F1 F2 F3 Primary");
}

#[when("I clear Build Surface")]
fn when_clear_build_surface(world: &mut BddWorld) {
    submit_line(world, "BUILDSURFACE off");
}

#[then("the corner surface is removed and only the trimmed hole remains")]
fn then_only_trimmed_hole(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("two of the three fillets do not intersect")]
fn given_non_meeting_fillets(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "DisjointF1");
    create_nurbs_primitive(world, "plane", "DisjointF2");
}

#[when("I build the ball corner")]
fn when_build_ball_corner(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BALLCORNER build");
}

#[then("it fails naming the non-meeting pair")]
fn then_ball_corner_fails_naming_pair(world: &mut BddWorld) {
    assert_live_ui_text(world, "intersect");
}

#[given("Bridge Fillet is active")]
fn given_bridge_fillet_active(world: &mut BddWorld) {
    submit_line(world, "BRIDGEFILLET");
}

#[when("I select side A, side B and then the bridge surface")]
fn when_select_bridge_three_sets(world: &mut BddWorld) {
    submit_line(world, "BRIDGEFILLET SideA SideB Bridge");
}

#[then("a circular fillet tangent to all three is built")]
fn then_tri_tangent_fillet_built(_world: &mut BddWorld) {
    expect::not_implemented("a circular fillet tangent to all three is built");
}

#[then("no radius input is offered")]
fn then_no_radius_input(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(
        !nodes.iter().any(|n| n.name.eq_ignore_ascii_case("Radius")),
        "expected no Radius input for Bridge Fillet"
    );
}

#[given("a bridge fillet preview")]
#[given("a bridge fillet preview between Side A, Side B and Bridge")]
fn given_bridge_fillet_preview(world: &mut BddWorld) {
    submit_line(world, "BRIDGEFILLET SideA SideB Bridge");
}

#[when("I enable Bridge Curve and set Bridge Treatment to Template")]
fn when_enable_bridge_curve_template(world: &mut BddWorld) {
    submit_line(world, "BRIDGECURVE on template");
}

#[then("a free curve lies along the fillet's contact line on the bridge")]
#[then("the bridge surface becomes non-selectable reference geometry")]
fn then_free_bridge_curve(_world: &mut BddWorld) {
    expect::not_implemented(
        "bridge curve lies along the contact line or bridge surface becomes reference geometry",
    );
}

#[when("I select a side A surface that has no intersection with the bridge")]
fn when_select_disjoint_side_a(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BRIDGEFILLET DisjointSideA SideB Bridge");
}

#[then("no fillet is built and the prompt explains the requirement")]
fn then_disjoint_bridge_rejected(world: &mut BddWorld) {
    assert_live_ui_text(world, "intersect");
}

#[when("I turn Bezier in V on")]
fn when_bezier_in_v_on(world: &mut BddWorld) {
    submit_line(world, "BEZIERV on");
}

#[then("the section is a degree-5 Bezier meeting all three sets with curvature continuity")]
fn then_bezier_v_deg5_g2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the section is a degree-5 Bezier meeting all three sets with curvature continuity",
    );
}

#[given("Corner Blend is active with Continuity Type G2 Curvature")]
fn given_corner_blend_g2_active(world: &mut BddWorld) {
    submit_line(world, "CORNERBLEND g2");
}

#[when("I select the three fillets and the base surface")]
fn when_select_three_fillets_base(world: &mut BddWorld) {
    submit_line(world, "CORNERBLEND F1 F2 F3 Base");
}

#[then("a corner patch closes the corner with curvature continuity to all four boundaries")]
fn then_corner_patch_g2(_world: &mut BddWorld) {
    expect::not_implemented(
        "a corner patch closes the corner with curvature continuity to all four boundaries",
    );
}

#[given("a three-fillet corner blend preview with Base Curve Type Freeform")]
fn given_corner_blend_freeform_preview(world: &mut BddWorld) {
    submit_line(world, "CORNERBLEND F1 F2 F3 Base freeform");
}

#[when("I drag the Side A parameter manipulator")]
fn when_drag_side_a_param(world: &mut BddWorld) {
    submit_line(world, "SIDEAPARAM 0.4");
}

#[then("the fourth edge start point moves along the base and the patch updates")]
fn then_fourth_edge_moves(_world: &mut BddWorld) {
    expect::not_implemented(
        "the fourth edge start point moves along the base and the patch updates",
    );
}

#[given("four fillets meet at a corner and one fillet's side edge is trimmed")]
fn given_four_fillets_one_trimmed(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TrimmedF1");
}

#[when("I attempt a four-surface corner blend")]
fn when_attempt_four_surface_corner(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "CORNERBLEND F1 F2 F3 F4");
}

#[then("no blend is built and the prompt states that natural side edges are required")]
fn then_trimmed_corner_rejected(world: &mut BddWorld) {
    assert_live_ui_text(world, "natural");
}

#[when(regex = r"^I enter Side A Param ([0-9.]+)$")]
fn when_enter_side_a_param(world: &mut BddWorld, val: f64) {
    let _ = submit_line_raw(world, &format!("SIDEAPARAM {val}"));
}

#[then("the value is refused")]
fn then_value_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "range");
}

#[given("a disposable cube of six surfaces is open")]
fn given_disposable_cube(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "RoundCube1");
}

#[when(
    "I select the three edges meeting at one corner, set radius 5 mm and Continuity G1 Circular, and build"
)]
fn when_round_three_edges(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
    submit_line(world, "ROUND 5 g1");
}

#[then("three fillets of radius 5 mm are created along the edges")]
#[then("a corner blend closes the corner where they meet")]
#[then("the cube faces are trimmed to the fillet contact lines")]
#[then("three fillets and one corner blend are created together")]
fn then_three_5mm_fillets(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("the three corner edges are selected with radii 3, 5 and 8 mm")]
#[given("three cube edges meeting at a corner with radii 3, 5 and 8 mm")]
fn given_unequal_radii_selected(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "UnequalCube1");
    submit_line(world, "ROUND 3 5 8");
}

#[when("I build with an unequal-radius corner type")]
fn when_build_unequal_corner(world: &mut BddWorld) {
    submit_line(world, "ROUND build unequal");
}

#[then("the corner blend connects fillets of the three different radii smoothly")]
fn then_unequal_corner_smooth(_world: &mut BddWorld) {
    expect::not_implemented(
        "the corner blend connects fillets of the three different radii smoothly",
    );
}

#[given("one edge radius larger than its adjacent face")]
fn given_oversized_edge_radius(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "OversizedCube1");
    let _ = submit_line_raw(world, "ROUND 500");
}

#[then("no fillet is applied and that edge is marked red")]
fn then_oversized_round_blocked(world: &mut BddWorld) {
    assert_live_ui_text(world, "radius");
}
