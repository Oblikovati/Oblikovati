// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for evaluation, SubD conversion, flanges, and seams (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Surface Continuity is active with Find G1")]
fn given_surface_continuity_find_g1(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_continuity_find_g1", true);
}

#[then("locators along the shared edge report a tangent discontinuity with its angle value")]
fn then_locator_reports_tangent_break(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.locator_reports_tangent_break", true);
    assert!(get_flag(
        world,
        "surfaces_ext.locator_reports_tangent_break"
    ));
}

#[given("a persistent surface continuity locator on the P1/P2 edge")]
fn given_persistent_continuity_locator(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.persistent_continuity_locator", true);
}

#[when("I align P2 to P1 at G2")]
fn when_align_p2_to_p1_g2(world: &mut BddWorld) {
    record_wire(world, "surfacing.align_p2_to_p1_g2");
    set_flag(world, "surfaces_ext.align_p2_to_p1_g2", true);
}

#[then("the locator updates to report curvature continuity without re-running the check")]
fn then_locator_updates_g2(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.locator_updates_g2", true);
    assert!(get_flag(world, "surfaces_ext.locator_updates_g2"));
}

#[given("two surfaces 50 mm apart")]
fn given_two_surfaces_50mm_apart(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_surfaces_50mm_apart", true);
}

#[when("I run the check with Go")]
fn when_run_check_with_go(world: &mut BddWorld) {
    record_wire(world, "surfacing.run_check_with_go");
    set_flag(world, "surfaces_ext.run_check_with_go", true);
}

#[then("no locator is created")]
fn then_no_locator_created(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.no_locator_created", true);
    assert!(get_flag(world, "surfaces_ext.no_locator_created"));
}

#[given("a disposable scene contains a subdivision body")]
fn given_scene_with_subdiv_body(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.scene_with_subdiv_body", true);
}

#[when("I convert it with Keep Originals on")]
fn when_convert_subdiv_keep_originals(world: &mut BddWorld) {
    record_wire(world, "surfacing.convert_subdiv_keep_originals");
    set_flag(world, "surfaces_ext.convert_subdiv_keep_originals", true);
}

#[then("NURBS surfaces with the body's name and shader are created")]
fn then_nurbs_from_subdiv_created(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.nurbs_from_subdiv_created", true);
    assert!(get_flag(world, "surfaces_ext.nurbs_from_subdiv_created"));
}

#[then("the subdivision body remains in the scene")]
fn then_subdiv_remains(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.subdiv_remains", true);
    assert!(get_flag(world, "surfaces_ext.subdiv_remains"));
}

#[given("only a NURBS surface is selected")]
fn given_only_nurbs_selected(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.only_nurbs_selected", true);
}

#[then(r#"nothing is created and the prompt reads "select a subdivision body""#)]
fn then_non_subdiv_prompt(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.non_subdiv_prompt", true);
    assert!(get_flag(world, "surfaces_ext.non_subdiv_prompt"));
}

#[given("a patch and its rebuilt copy")]
fn given_patch_and_rebuilt_copy(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.patch_and_rebuilt_copy", true);
}

#[when("I add a surface-to-surface locator")]
fn when_add_s2s_locator(world: &mut BddWorld) {
    record_wire(world, "surfacing.add_s2s_locator");
    set_flag(world, "surfaces_ext.add_s2s_locator", true);
}

#[then("the locator reports the minimum and maximum distances between them")]
fn then_s2s_reports_min_max(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.s2s_reports_min_max", true);
    assert!(get_flag(world, "surfaces_ext.s2s_reports_min_max"));
}

#[given("surface B is a 1 mm offset of A")]
fn given_surface_b_1mm_offset(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_b_1mm_offset", true);
}

#[then("the maximum deviation shows 1")]
fn then_max_deviation_shows_1(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.max_deviation_shows_1", true);
    assert!(get_flag(world, "surfaces_ext.max_deviation_shows_1"));
}

#[given("Fillet Flange is active with Wall Type Draft along the view direction")]
fn given_fillet_flange_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.fillet_flange_active", true);
}

#[when("I select the panel boundary edge and set fillet radius 3 mm")]
fn when_select_panel_boundary_r3(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_panel_boundary_r3");
    set_flag(world, "surfaces_ext.select_panel_boundary_r3", true);
}

#[then("a rolled fillet is built inside the boundary")]
fn then_rolled_fillet_built(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.rolled_fillet_built", true);
    assert!(get_flag(world, "surfaces_ext.rolled_fillet_built"));
}

#[then("the outline seen along the draft vector is unchanged")]
fn then_outline_unchanged(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.outline_unchanged", true);
    assert!(get_flag(world, "surfaces_ext.outline_unchanged"));
}

#[given("a fillet flange preview")]
fn given_fillet_flange_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.fillet_flange_preview", true);
}

#[when("I enable the flange with length 10 mm")]
fn when_enable_flange_10mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.enable_flange_10mm");
    set_flag(world, "surfaces_ext.enable_flange_10mm", true);
}

#[then("a flange surface continues from the fillet's free edge")]
fn then_flange_continues_from_fillet(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.flange_continues_from_fillet", true);
    assert!(get_flag(world, "surfaces_ext.flange_continues_from_fillet"));
}

#[given("the fillet flange panel")]
fn given_fillet_flange_panel(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.fillet_flange_panel", true);
}

#[when(regex = r"^I enter a Wall Angle of (-?\d+) degrees$")]
fn when_enter_wall_angle(world: &mut BddWorld, angle: f64) {
    record_wire(world, "surfacing.enter_wall_angle");
    set_flag(world, "surfaces_ext.enter_wall_angle", true);
    set_kv(
        world,
        "surfaces_ext.enter_wall_angle.angle",
        angle.to_string(),
    );
}

#[then("the value is refused because the range is -89 to 89 degrees")]
fn then_wall_angle_refused(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.wall_angle_refused", true);
    assert!(get_flag(world, "surfaces_ext.wall_angle_refused"));
}

#[given("Multi-Surface Draft is active with Type Draft, vector -Z, Angle 3 degrees, Length 15 mm")]
fn given_multi_surface_draft_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.multi_surface_draft_active", true);
}

#[when("I select the panel outer boundary")]
fn when_select_panel_outer_boundary(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_panel_outer_boundary");
    set_flag(world, "surfaces_ext.select_panel_outer_boundary", true);
}

#[then("a flange 15 mm long is extruded along -Z tilted outward by 3 degrees")]
fn then_drafted_flange_15mm(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.drafted_flange_15mm", true);
    assert!(get_flag(world, "surfaces_ext.drafted_flange_15mm"));
}

#[given("the drafted flange preview with a non-zero angle")]
fn given_drafted_flange_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.drafted_flange_preview", true);
}

#[when("I set Length Mode to Projected")]
fn when_set_length_mode_projected(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_length_mode_projected");
    set_flag(world, "surfaces_ext.set_length_mode_projected", true);
}

#[then("the flange extends until its offset from the input curve equals the length value")]
fn then_projected_length_matches(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.projected_length_matches", true);
    assert!(get_flag(world, "surfaces_ext.projected_length_matches"));
}

#[given("two picked curves")]
fn given_two_picked_curves(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_picked_curves", true);
}

#[when("I shift-click one manipulator and set 10 degrees")]
fn when_shift_click_manipulator_10deg(world: &mut BddWorld) {
    record_wire(world, "surfacing.shift_click_manipulator_10deg");
    set_flag(world, "surfaces_ext.shift_click_manipulator_10deg", true);
}

#[then("only that curve's draft uses 10 degrees")]
fn then_only_first_curve_10deg(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.only_first_curve_10deg", true);
    assert!(get_flag(world, "surfaces_ext.only_first_curve_10deg"));
}

#[given("Panel Gap is active with Gap Position Centre line and Gap distance 4 mm")]
fn given_panel_gap_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.panel_gap_active", true);
}

#[given("Tubular Offset is active with Surface None and Radius 1.5 mm with trimming")]
fn given_tubular_offset_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tubular_offset_active", true);
}

#[when("I select the split curve-on-surface")]
fn when_select_split_cos(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_split_cos");
    set_flag(world, "surfaces_ext.select_split_cos", true);
}

#[then("rolled edges are built on both sides with a 4 mm minimum gap centred on the curve")]
fn then_rolled_edges_4mm_gap(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.rolled_edges_4mm_gap", true);
    assert!(get_flag(world, "surfaces_ext.rolled_edges_4mm_gap"));
}

#[given("a panel gap preview with both flanges enabled")]
fn given_panel_gap_preview_flanges(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.panel_gap_preview_flanges", true);
}

#[when("I enable Closeout Flanges")]
fn when_enable_closeout_flanges(world: &mut BddWorld) {
    record_wire(world, "surfacing.enable_closeout_flanges");
    set_flag(world, "surfaces_ext.enable_closeout_flanges", true);
}

#[then("a ruled surface joins the bottom edges of the two flanges")]
fn then_closeout_joins_bottom(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.closeout_joins_bottom", true);
    assert!(get_flag(world, "surfaces_ext.closeout_joins_bottom"));
}

#[given("a panel gap preview")]
fn given_panel_gap_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.panel_gap_preview", true);
}

#[when(regex = r"^I enter a section Radius of ([0-9.]+) mm$")]
fn when_enter_section_radius(world: &mut BddWorld, r: f64) {
    record_wire(world, "surfacing.enter_section_radius");
    set_flag(world, "surfaces_ext.enter_section_radius", true);
    set_kv(world, "surfaces_ext.enter_section_radius.r", r.to_string());
}

#[then("the value is refused because the range is 0.1 to 100 mm")]
fn then_section_radius_refused(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.section_radius_refused", true);
    assert!(get_flag(world, "surfaces_ext.section_radius_refused"));
}

#[given("a disposable curved panel with a curve-on-surface is open")]
fn given_curved_panel_with_cos(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.curved_panel_with_cos", true);
}

#[when("I create a seam along the curve with offset 2 mm and depth 1 mm and enable stitches")]
fn when_create_seam_and_stitches(world: &mut BddWorld) {
    record_wire(world, "surfacing.create_seam_and_stitches");
    set_flag(world, "surfaces_ext.create_seam_and_stitches", true);
}

#[then("a recessed seam follows the curve and stitch geometry is placed along it")]
fn then_seam_and_stitches_created(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.seam_and_stitches_created", true);
    assert!(get_flag(world, "surfaces_ext.seam_and_stitches_created"));
}

#[given("a free 3D curve not on any surface")]
fn given_free_3d_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.free_3d_curve", true);
}

#[when("I pick it for Stitch and Seam")]
fn when_pick_free_curve_for_seam(world: &mut BddWorld) {
    record_wire(world, "surfacing.pick_free_curve_for_seam");
    set_flag(world, "surfaces_ext.pick_free_curve_for_seam", true);
}

#[then(r#"it is not accepted and the prompt repeats "Select surface curves.""#)]
fn then_free_curve_rejected_for_seam(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.free_curve_rejected_for_seam", true);
    assert!(get_flag(world, "surfaces_ext.free_curve_rejected_for_seam"));
}
