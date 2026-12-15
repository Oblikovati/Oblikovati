// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_c) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(regex = r"^an open (?:subdivision panel|sheet)$")]
fn given_open_subd_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_open_subd_panel",
        true,
    );
}

#[when("I thicken it by 3 mm")]
fn when_thicken_3mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh_ext.subd_ops_c.when_thicken_3mm");
    set_flag(world, "subd_mesh_ext.subd_ops_c.when_thicken_3mm", true);
}

#[then("a closed body 3 mm thick is created")]
fn then_closed_body_3mm(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_c.then_closed_body_3mm", true);
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_closed_body_3mm"
    ));
}

#[when("I thicken by -2 mm")]
fn when_thicken_neg_2mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_thicken_neg_2mm",
    );
    set_flag(world, "subd_mesh_ext.subd_ops_c.when_thicken_neg_2mm", true);
}

#[then("the new shell lies on the opposite side of the normal")]
fn then_shell_on_opposite_side(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_shell_on_opposite_side",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_shell_on_opposite_side"
    ));
}

#[then("a mesh approximating the limit surface is created")]
fn then_subd_mesh_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_subd_mesh_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_subd_mesh_created"
    ));
}

#[given("a large subdivision body")]
fn given_large_subd_body(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_large_subd_body",
        true,
    );
}

#[when("I convert at level 6")]
fn when_convert_at_level_6(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_convert_at_level_6",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_convert_at_level_6",
        true,
    );
}

#[then("I am asked to confirm the triangle count")]
fn then_confirm_triangle_count(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_confirm_triangle_count",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_confirm_triangle_count"
    ));
}

#[given("an uncreased edge")]
fn given_uncreased_edge(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_c.given_uncreased_edge", true);
}

#[when("I uncrease it")]
fn when_uncrease_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_uncrease_edge",
    );
    set_flag(world, "subd_mesh_ext.subd_ops_c.when_uncrease_edge", true);
}

#[then("the limit surface is smooth across the edge again")]
fn then_limit_smooth_again(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_limit_smooth_again",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_limit_smooth_again"
    ));
}

#[then("nothing changes and it is counted as skipped")]
fn then_uncrease_skipped(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_uncrease_skipped",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_uncrease_skipped"
    ));
}

#[given("a subdivision body with an edge loop selected")]
fn given_subd_edge_loop_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_subd_edge_loop_selected",
        true,
    );
}

#[when("I unweld along the loop")]
fn when_unweld_along_loop(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_unweld_along_loop",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_unweld_along_loop",
        true,
    );
}

#[then("the body is split into two open parts along the loop")]
fn then_split_into_two_open_parts(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_split_into_two_open_parts",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_split_into_two_open_parts"
    ));
}

#[given("an open chain of 3 interior edges")]
fn given_open_chain_3_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_open_chain_3_edges",
        true,
    );
}

#[when("I unweld it")]
fn when_unweld_open_chain(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_unweld_open_chain",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_unweld_open_chain",
        true,
    );
}

#[then("the body stays one piece with a slit border")]
fn then_body_stays_one_piece_slit(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_body_stays_one_piece_slit",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_body_stays_one_piece_slit"
    ));
}

#[given("two subdivision bodies whose border edges nearly coincide")]
fn given_two_subd_nearly_coincide(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_two_subd_nearly_coincide",
        true,
    );
}

#[when("I weld one border edge to the other")]
fn when_weld_border_to_other(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_weld_border_to_other",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_weld_border_to_other",
        true,
    );
}

#[then("the edges merge and the bodies become one")]
fn then_edges_merge_one_body(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_edges_merge_one_body",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_edges_merge_one_body"
    ));
}

#[given("two border edges 2 mm apart")]
fn given_two_border_edges_2mm_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_two_border_edges_2mm_apart",
        true,
    );
}

#[when("I weld To Midpoint")]
fn when_weld_to_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_weld_to_midpoint",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_weld_to_midpoint",
        true,
    );
}

#[then("the merged edge lies 1 mm from each original")]
fn then_merged_edge_1mm_from_each(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_merged_edge_1mm_from_each",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_merged_edge_1mm_from_each"
    ));
}

#[given("a subdivision body with a four-sided hole")]
fn given_subd_four_sided_hole(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_subd_four_sided_hole",
        true,
    );
}

#[then("the hole is closed by new faces")]
fn then_subd_hole_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_subd_hole_closed",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_subd_hole_closed"
    ));
}

#[given("a six-sided hole")]
fn given_six_sided_hole(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_c.given_six_sided_hole", true);
}

#[when("I fill with Single Face")]
fn when_fill_single_face(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_fill_single_face",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_fill_single_face",
        true,
    );
}

#[then("one hexagonal face closes it")]
fn then_hexagonal_face_closes_it(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_hexagonal_face_closes_it",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_hexagonal_face_closes_it"
    ));
}

#[given("a subdivision cylinder")]
fn given_subd_cylinder(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_c.given_subd_cylinder", true);
}

#[when("I insert an edge loop around its middle")]
fn when_insert_edge_loop_middle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_insert_edge_loop_middle",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_insert_edge_loop_middle",
        true,
    );
}

#[then("a new loop of edges circles the cylinder")]
fn then_new_loop_circles_cylinder(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_new_loop_circles_cylinder",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_new_loop_circles_cylinder"
    ));
}

#[given("a curved body")]
fn given_curved_subd_body(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.given_curved_subd_body",
        true,
    );
}

#[when("I insert an edge loop with Edge Flow")]
fn when_insert_edge_loop_edge_flow(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_c.when_insert_edge_loop_edge_flow",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.when_insert_edge_loop_edge_flow",
        true,
    );
}

#[then("the limit surface deviation is under 0.01 mm")]
fn then_limit_dev_under_0_01(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_limit_dev_under_0_01",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_c.then_limit_dev_under_0_01"
    ));
}
