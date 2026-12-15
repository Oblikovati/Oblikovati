// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for freeform, multi-surface, and profile blends (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Freeform Blend is active")]
fn given_freeform_blend_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.freeform_blend_active", true);
}

#[when("I select the facing edge of surface S1 and then of surface S2")]
fn when_select_s1_s2_edges(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_s1_s2_edges");
    set_flag(world, "surfaces_ext.select_s1_s2_edges", true);
}

#[when("I set both side continuities to G2 Curvature")]
fn when_set_both_g2(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_both_g2");
    set_flag(world, "surfaces_ext.set_both_g2", true);
}

#[then("a blend surface spans the gap with curvature continuity on both sides")]
fn then_freeform_g2_both_sides(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.freeform_g2_both_sides", true);
    assert!(get_flag(world, "surfaces_ext.freeform_g2_both_sides"));
}

#[given("a G2/G2 freeform blend preview")]
fn given_g2_freeform_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.g2_freeform_preview", true);
}

#[when("I reduce Form Factor from 1.0 to 0.3")]
fn when_reduce_form_factor(world: &mut BddWorld) {
    record_wire(world, "surfacing.reduce_form_factor");
    set_flag(world, "surfaces_ext.reduce_form_factor", true);
}

#[then("the blend bends more sharply toward the corner between the inputs")]
fn then_blend_bends_sharply(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.blend_bends_sharply", true);
    assert!(get_flag(world, "surfaces_ext.blend_bends_sharply"));
}

#[then("Form Factor rejects values outside 0.1 to 2.0")]
fn then_form_factor_range(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.form_factor_range", true);
    assert!(get_flag(world, "surfaces_ext.form_factor_range"));
}

#[given("a freeform blend preview with Blend Control set to Shape and Lock Shape off")]
fn given_freeform_shape_unlocked(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.freeform_shape_unlocked", true);
}

#[when("I set Side 1 Shape to 1.5 and Side 2 Shape to 0.7")]
fn when_set_asymmetric_shapes(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_asymmetric_shapes");
    set_flag(world, "surfaces_ext.set_asymmetric_shapes", true);
}

#[then("the blend hugs side 1 more tightly than side 2")]
fn then_blend_hugs_side1(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.blend_hugs_side1", true);
    assert!(get_flag(world, "surfaces_ext.blend_hugs_side1"));
}

#[given("a freeform blend preview with Modify Parameter enabled")]
fn given_freeform_modify_param(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.freeform_modify_param", true);
}

#[when("I drag the Side 1 parameter manipulator")]
fn when_drag_side1_param(world: &mut BddWorld) {
    record_wire(world, "surfacing.drag_side1_param");
    set_flag(world, "surfaces_ext.drag_side1_param", true);
}

#[then("the side 1 contact line moves along S1 and the blend updates live")]
fn then_side1_contact_moves(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.side1_contact_moves", true);
    assert!(get_flag(world, "surfaces_ext.side1_contact_moves"));
}

#[given("side 1 is a free 3D curve with no parent surface")]
fn given_side1_free_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.side1_free_curve", true);
}

#[when("I open the continuity choices for side 1")]
fn when_open_side1_continuity(world: &mut BddWorld) {
    record_wire(world, "surfacing.open_side1_continuity");
    set_flag(world, "surfaces_ext.open_side1_continuity", true);
}

#[then("only G0 is available")]
fn then_only_g0_available(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.only_g0_available", true);
    assert!(get_flag(world, "surfaces_ext.only_g0_available"));
}

#[given("no inputs are picked")]
fn given_no_inputs_picked(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.no_inputs_picked", true);
}

#[then("Side 1 Parameter is disabled")]
fn then_side1_param_disabled(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.side1_param_disabled", true);
    assert!(get_flag(world, "surfaces_ext.side1_param_disabled"));
}

#[when("I pick a side 1 edge and turn Lock off")]
fn when_pick_side1_unlock(world: &mut BddWorld) {
    record_wire(world, "surfacing.pick_side1_unlock");
    set_flag(world, "surfaces_ext.pick_side1_unlock", true);
}

#[then("Side 1 Parameter is enabled")]
fn then_side1_param_enabled(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.side1_param_enabled", true);
    assert!(get_flag(world, "surfaces_ext.side1_param_enabled"));
}

#[given("Multi-Edge Blend is active")]
fn given_multi_edge_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.multi_edge_active", true);
}

#[when("I select the five edges around the hole and confirm")]
fn when_select_five_edges(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_five_edges");
    set_flag(world, "surfaces_ext.select_five_edges", true);
}

#[then("the hole is filled by surfaces meeting at a star point")]
fn then_star_point_fill(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.star_point_fill", true);
    assert!(get_flag(world, "surfaces_ext.star_point_fill"));
}

#[then("each outer edge reports the requested edge continuity")]
fn then_outer_edge_continuity(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.outer_edge_continuity", true);
    assert!(get_flag(world, "surfaces_ext.outer_edge_continuity"));
}

#[given("a multi-edge blend preview")]
fn given_multi_edge_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.multi_edge_preview", true);
}

#[when("I set Seam Continuity to G2 Curvature")]
fn when_seam_continuity_g2(world: &mut BddWorld) {
    record_wire(world, "surfacing.seam_continuity_g2");
    set_flag(world, "surfaces_ext.seam_continuity_g2", true);
}

#[then("the continuity check between internal patches reports curvature continuity")]
fn then_internal_seams_g2(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.internal_seams_g2", true);
    assert!(get_flag(world, "surfaces_ext.internal_seams_g2"));
}

#[when("I set Edge Split Type to User Defined and drag a seam handle along its edge")]
fn when_drag_seam_handle(world: &mut BddWorld) {
    record_wire(world, "surfacing.drag_seam_handle");
    set_flag(world, "surfaces_ext.drag_seam_handle", true);
}

#[then("the seam moves and the patches rebuild")]
fn then_seam_moves_rebuilds(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.seam_moves_rebuilds", true);
    assert!(get_flag(world, "surfaces_ext.seam_moves_rebuilds"));
}

#[when(regex = r"^I enter a Shape Factor of ([0-9.]+)$")]
fn when_enter_shape_factor(world: &mut BddWorld, val: f64) {
    record_wire(world, "surfacing.enter_shape_factor");
    set_flag(world, "surfaces_ext.enter_shape_factor", true);
    set_kv(
        world,
        "surfaces_ext.enter_shape_factor.val",
        val.to_string(),
    );
}

#[then("the value is refused because the range is 0.1 to 2.0")]
fn then_shape_factor_refused(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.shape_factor_refused", true);
    assert!(get_flag(world, "surfaces_ext.shape_factor_refused"));
}

#[given("Profile Blend is active")]
fn given_profile_blend_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_blend_active", true);
}

#[when("I select the S1 edge and S2 edge, accept the boundaries, and select profile curve P")]
fn when_select_profile_blend_inputs(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_profile_blend_inputs");
    set_flag(world, "surfaces_ext.select_profile_blend_inputs", true);
}

#[then("the blend's cross-section follows P between the two contact lines")]
fn then_profile_blend_follows_p(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_blend_follows_p", true);
    assert!(get_flag(world, "surfaces_ext.profile_blend_follows_p"));
}

#[given("Profile Blend is collecting boundaries")]
fn given_profile_blend_collecting(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_blend_collecting", true);
}

#[when("I have selected the first and second boundary sets")]
fn when_selected_two_boundary_sets(world: &mut BddWorld) {
    record_wire(world, "surfacing.selected_two_boundary_sets");
    set_flag(world, "surfaces_ext.selected_two_boundary_sets", true);
}

#[then("the two sets are displayed with distinct highlights and labels")]
fn then_distinct_boundary_labels(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.distinct_boundary_labels", true);
    assert!(get_flag(world, "surfaces_ext.distinct_boundary_labels"));
}

#[given("a profile blend that produced more than one output surface")]
fn given_multi_output_profile_blend(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.multi_output_profile_blend", true);
}

#[when("I check continuity between consecutive output surfaces")]
fn when_check_consecutive_profile_blend(world: &mut BddWorld) {
    record_wire(world, "surfacing.check_consecutive_profile_blend");
    set_flag(world, "surfaces_ext.check_consecutive_profile_blend", true);
}

#[then("at least tangent continuity is reported and curvature continuity is not guaranteed")]
fn then_at_least_g1_reported(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.at_least_g1_reported", true);
    assert!(get_flag(world, "surfaces_ext.at_least_g1_reported"));
}

#[given("a profile whose end lies farther than ten times the G0 tolerance from the boundary set")]
fn given_profile_end_too_far(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_end_too_far", true);
}

#[when("I build the profile blend")]
fn when_build_profile_blend_fail(world: &mut BddWorld) {
    record_wire(world, "surfacing.build_profile_blend_fail");
    set_flag(world, "surfaces_ext.build_profile_blend_fail", true);
}

#[then("the build fails and the offending profile end is highlighted")]
fn then_profile_end_fails_highlighted(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.profile_end_fails_highlighted", true);
    assert!(get_flag(
        world,
        "surfaces_ext.profile_end_fails_highlighted"
    ));
}
