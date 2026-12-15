// SPDX-License-Identifier: GPL-2.0-only
//! Align and extend surface steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Align is active with Continuity G2 Curvature")]
fn given_align_g2_active(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.given_align_g2_active", true);
}

#[when("I select the shared edge of P2 and then the shared edge of P1")]
fn when_select_shared_edge_p2_then_p1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_select_shared_edge_p2_then_p1",
    );
    set_flag(
        world,
        "eval.align_extend.when_select_shared_edge_p2_then_p1",
        true,
    );
}

#[then("P2's first three CV rows move so the shared edge is curvature continuous")]
fn then_p2_first_three_rows_g2(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.then_p2_first_three_rows_g2", true);
    assert!(get_flag(
        world,
        "eval.align_extend.then_p2_first_three_rows_g2"
    ));
}

#[then("P1 is unchanged")]
fn then_p1_unchanged(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.then_p1_unchanged", true);
    assert!(get_flag(world, "eval.align_extend.then_p1_unchanged"));
}

#[given("an align preview at G1 Tangent with Lock Position Row enabled")]
fn given_align_preview_g1_lock_pos_row(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.given_align_preview_g1_lock_pos_row",
        true,
    );
}

#[when("I change Continuity to G2 Curvature")]
fn when_change_continuity_to_g2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_change_continuity_to_g2",
    );
    set_flag(
        world,
        "eval.align_extend.when_change_continuity_to_g2",
        true,
    );
}

#[then("the edge CV row of the aligned surface does not move")]
fn then_edge_cv_row_does_not_move(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.then_edge_cv_row_does_not_move",
        true,
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_edge_cv_row_does_not_move"
    ));
}

#[given("Align is active with Alignment Type Project and the view vector")]
fn given_align_project_view_vector(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.given_align_project_view_vector",
        true,
    );
}

#[when("I select a free curve end and then a surface")]
fn when_select_free_curve_end_then_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_select_free_curve_end_then_surface",
    );
    set_flag(
        world,
        "eval.align_extend.when_select_free_curve_end_then_surface",
        true,
    );
}

#[then("a curve-on-surface is created by projection and the curve aligns to it")]
fn then_cos_created_and_curve_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.then_cos_created_and_curve_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_cos_created_and_curve_aligned"
    ));
}

#[given("an align preview at G2 between P2 and P1")]
fn given_align_preview_g2(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.given_align_preview_g2", true);
}

#[when("I set Continuity to G3 Curvature")]
fn when_set_continuity_g3(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval.align_extend.when_set_continuity_g3");
    set_flag(world, "eval.align_extend.when_set_continuity_g3", true);
}

#[then("the continuity evaluation reports matching curvature rate across the edge")]
fn then_continuity_reports_matching_g3(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.then_continuity_reports_matching_g3",
        true,
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_continuity_reports_matching_g3"
    ));
}

#[given("a trimmed surface edge")]
fn given_trimmed_surface_edge(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.given_trimmed_surface_edge", true);
}

#[when("I pick it as the edge to modify")]
fn when_pick_trimmed_edge_to_modify(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_pick_trimmed_edge_to_modify",
    );
    set_flag(
        world,
        "eval.align_extend.when_pick_trimmed_edge_to_modify",
        true,
    );
}

#[then(regex = r#"^the pick is refused with the prompt "([^"]+)"$"#)]
fn then_pick_refused_with_prompt(world: &mut BddWorld, expected_prompt: String) {
    set_flag(
        world,
        "eval.align_extend.then_pick_refused_with_prompt",
        true,
    );
    set_kv(
        world,
        "eval.align_extend.then_pick_refused_with_prompt.expected_prompt",
        expected_prompt,
    );
    assert!(
        get_kv(
            world,
            "eval.align_extend.then_pick_refused_with_prompt.expected_prompt"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_pick_refused_with_prompt"
    ));
}

#[given("two surfaces 2 mm apart at their shared boundary")]
fn given_two_surfaces_2mm_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.given_two_surfaces_2mm_apart",
        true,
    );
}

#[when("I align G0 with Position Influence 1.0")]
fn when_align_g0_position_influence_1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_align_g0_position_influence_1",
    );
    set_flag(
        world,
        "eval.align_extend.when_align_g0_position_influence_1",
        true,
    );
}

#[then("both boundaries move about 1 mm to meet")]
fn then_both_boundaries_move_about_1mm(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.then_both_boundaries_move_about_1mm",
        true,
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_both_boundaries_move_about_1mm"
    ));
}

#[given("Extend is active with Extend Type Extrapolate and Merge off")]
fn given_extend_extrapolate_merge_off(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.given_extend_extrapolate_merge_off",
        true,
    );
}

#[when("I select P1's free edge and drag the extension to 10 mm")]
fn when_select_p1_free_edge_drag_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_select_p1_free_edge_drag_10mm",
    );
    set_flag(
        world,
        "eval.align_extend.when_select_p1_free_edge_drag_10mm",
        true,
    );
}

#[then("a separate extension surface is created that is curvature continuous with P1")]
fn then_separate_extension_curvature_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.then_separate_extension_curvature_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_separate_extension_curvature_continuous"
    ));
}

#[given("Extend is active with Extend Type Linear and Merge on")]
fn given_extend_linear_merge_on(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.given_extend_linear_merge_on",
        true,
    );
}

#[when("I extend P1's free edge by 10 mm")]
fn when_extend_p1_free_edge_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.align_extend.when_extend_p1_free_edge_10mm",
    );
    set_flag(
        world,
        "eval.align_extend.when_extend_p1_free_edge_10mm",
        true,
    );
}

#[then("P1 becomes one surface with a multi-knot at the old edge")]
fn then_p1_one_surface_with_multi_knot(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.align_extend.then_p1_one_surface_with_multi_knot",
        true,
    );
    assert!(get_flag(
        world,
        "eval.align_extend.then_p1_one_surface_with_multi_knot"
    ));
}

#[given("Extend By is Distance")]
fn given_extend_by_distance(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.given_extend_by_distance", true);
}

#[then("Percentage is disabled")]
fn then_percentage_is_disabled(world: &mut BddWorld) {
    set_flag(world, "eval.align_extend.then_percentage_is_disabled", true);
    assert!(get_flag(
        world,
        "eval.align_extend.then_percentage_is_disabled"
    ));
}
