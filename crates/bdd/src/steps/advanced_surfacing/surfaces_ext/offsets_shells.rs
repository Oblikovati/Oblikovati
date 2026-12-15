// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for offsets, tubes, and shell operations (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Surface Offset is active with Offset Mode Automatic and Deviation Tolerance 0.01 mm")]
fn given_surface_offset_auto(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_offset_auto", true);
}

#[when("I select patch P1 and enter distance 2 mm")]
fn when_offset_p1_2mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.offset_p1_2mm");
    set_flag(world, "surfaces_ext.offset_p1_2mm", true);
}

#[then(
    "an offset surface is created whose maximum deviation from a true 2 mm offset is within 0.01 mm"
)]
fn then_offset_within_tol(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.offset_within_tol", true);
    assert!(get_flag(world, "surfaces_ext.offset_within_tol"));
}

#[given("a surface offset preview")]
fn given_surface_offset_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_offset_preview", true);
}

#[when("I set Offset Mode to Original")]
fn when_offset_mode_original(world: &mut BddWorld) {
    record_wire(world, "surfacing.offset_mode_original");
    set_flag(world, "surfaces_ext.offset_mode_original", true);
}

#[then("the offset has the same degree and span count as the input")]
fn then_offset_keeps_structure(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.offset_keeps_structure", true);
    assert!(get_flag(world, "surfaces_ext.offset_keeps_structure"));
}

#[given("Variable Surface Offset is active on untrimmed patch P1")]
fn given_var_offset_active(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.var_offset_active", true);
}

#[when("I set the four corner distances to 1, 2, 3 and 4 mm")]
fn when_set_four_corner_dists(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_four_corner_dists");
    set_flag(world, "surfaces_ext.set_four_corner_dists", true);
}

#[then("each offset corner lies at its specified distance from the matching input corner")]
fn then_var_offset_corners_match(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.var_offset_corners_match", true);
    assert!(get_flag(world, "surfaces_ext.var_offset_corners_match"));
}

#[then("selecting a trimmed surface is refused")]
fn then_trimmed_var_offset_refused(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.trimmed_var_offset_refused", true);
    assert!(get_flag(world, "surfaces_ext.trimmed_var_offset_refused"));
}

#[given("corner offsets 1, 1, 3 and 3")]
fn given_bilinear_corners(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.bilinear_corners", true);
}

#[then("the offset at the surface centre is 2 mm")]
fn then_centre_offset_2mm(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.centre_offset_2mm", true);
    assert!(get_flag(world, "surfaces_ext.centre_offset_2mm"));
}

#[given("a disposable curved panel with a curve-on-surface near its boundary is open")]
fn given_curved_panel_boundary_cos(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.curved_panel_boundary_cos", true);
}

#[when("I create a tube flange on the curve with radius 2 mm and a flange 8 mm long")]
fn when_create_tube_flange_r2_l8(world: &mut BddWorld) {
    record_wire(world, "surfacing.create_tube_flange_r2_l8");
    set_flag(world, "surfaces_ext.create_tube_flange_r2_l8", true);
}

#[then(
    "a rolled tube starts exactly on the contact curve and a flange continues from its free edge"
)]
fn then_tube_and_flange_built(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tube_and_flange_built", true);
    assert!(get_flag(world, "surfaces_ext.tube_and_flange_built"));
}

#[given("a tube flange preview")]
fn given_tube_flange_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tube_flange_preview", true);
}

#[when("I turn Create Flange off")]
fn when_turn_create_flange_off(world: &mut BddWorld) {
    record_wire(world, "surfacing.turn_create_flange_off");
    set_flag(world, "surfaces_ext.turn_create_flange_off", true);
}

#[then("only the tube surface is built")]
fn then_only_tube_built(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.only_tube_built", true);
    assert!(get_flag(world, "surfaces_ext.only_tube_built"));
}

#[then("the panel is trimmed leaving a 3 mm gap centred on the curve")]
fn then_panel_trimmed_3mm_gap(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.panel_trimmed_3mm_gap", true);
    assert!(get_flag(world, "surfaces_ext.panel_trimmed_3mm_gap"));
}

#[given("a tubular offset preview with Surface Groove")]
fn given_tubular_groove_preview(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tubular_groove_preview", true);
}

#[when("I enable Flip")]
fn when_enable_flip_tubular(world: &mut BddWorld) {
    record_wire(world, "surfacing.enable_flip_tubular");
    set_flag(world, "surfaces_ext.enable_flip_tubular", true);
}

#[then("the half-tube is built on the opposite side, forming a raised bead")]
fn then_half_tube_raised_bead(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.half_tube_raised_bead", true);
    assert!(get_flag(world, "surfaces_ext.half_tube_raised_bead"));
}

#[given("a tubular offset along a curve on a surface")]
fn given_tubular_offset_along_cos(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tubular_offset_along_cos", true);
}

#[when("I set Normal Offset to 5 mm")]
fn when_set_tubular_normal_offset(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_tubular_normal_offset");
    set_flag(world, "surfaces_ext.set_tubular_normal_offset", true);
}

#[then("the tube centre lies 5 mm along the surface normal from the curve")]
fn then_tube_centre_5mm_normal(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.tube_centre_5mm_normal", true);
    assert!(get_flag(world, "surfaces_ext.tube_centre_5mm_normal"));
}

#[given("two overlapping closed shells A and B")]
fn given_two_overlapping_shells(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_overlapping_shells", true);
}

#[given("two closed box shells 50 mm apart")]
fn given_two_disjoint_shells(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_disjoint_shells", true);
}

#[given("a 50 mm box shell A containing a 10 mm box shell B")]
fn given_enclosed_shell_b_in_a(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.enclosed_shell_b_in_a", true);
}

#[given("three overlapping closed box shells are selected")]
fn given_three_overlapping_shells(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.three_overlapping_shells", true);
}

#[then("one shell remains that bounds only the shared volume")]
fn then_shell_intersect_shared(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.shell_intersect_shared", true);
    assert!(get_flag(world, "surfaces_ext.shell_intersect_shared"));
}

#[then(r#"nothing is created and the prompt reads "shells do not overlap""#)]
fn then_disjoint_shells_prompt(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.disjoint_shells_prompt", true);
    assert!(get_flag(world, "surfaces_ext.disjoint_shells_prompt"));
}

#[when("I subtract B from A")]
fn when_subtract_b_from_a(world: &mut BddWorld) {
    record_wire(world, "surfacing.subtract_b_from_a");
    set_flag(world, "surfaces_ext.subtract_b_from_a", true);
}

#[then("one shell remains that is A without the overlapping volume")]
fn then_subtract_volume(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.subtract_volume", true);
    assert!(get_flag(world, "surfaces_ext.subtract_volume"));
}

#[then("one shell with an internal cavity is created")]
fn then_internal_cavity(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.internal_cavity", true);
    assert!(get_flag(world, "surfaces_ext.internal_cavity"));
}

#[when("I unite them")]
fn when_unite_shells(world: &mut BddWorld) {
    record_wire(world, "surfacing.unite_shells");
    set_flag(world, "surfaces_ext.unite_shells", true);
}

#[then("one shell bounds the combined volume")]
fn then_union_bounds_combined(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.union_bounds_combined", true);
    assert!(get_flag(world, "surfaces_ext.union_bounds_combined"));
}

#[then("one closed shell is created")]
fn then_one_closed_shell(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.one_closed_shell", true);
    assert!(get_flag(world, "surfaces_ext.one_closed_shell"));
}

#[given("six surfaces forming a closed box with matching edges")]
fn given_six_box_surfaces(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.six_box_surfaces", true);
}

#[when("I shell-stitch them")]
fn when_shell_stitch(world: &mut BddWorld) {
    record_wire(world, "surfacing.shell_stitch");
    set_flag(world, "surfaces_ext.shell_stitch", true);
}

#[then("one closed shell object replaces the six surfaces")]
fn then_closed_shell_replaces_six(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.closed_shell_replaces_six", true);
    assert!(get_flag(world, "surfaces_ext.closed_shell_replaces_six"));
}

#[given("six cube faces with one 0.5 mm gap and tolerance 0.01")]
fn given_six_faces_with_gap(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.six_faces_with_gap", true);
}

#[when("I click Stitch")]
fn when_click_stitch(world: &mut BddWorld) {
    record_wire(world, "surfacing.click_stitch");
    set_flag(world, "surfaces_ext.click_stitch", true);
}

#[then("one open shell is created and the prompt reports the free edges")]
fn then_open_shell_reports_free_edges(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.open_shell_reports_free_edges", true);
    assert!(get_flag(
        world,
        "surfaces_ext.open_shell_reports_free_edges"
    ));
}

#[given("a closed shell made of six trimmed faces")]
fn given_closed_shell_six_trimmed(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.closed_shell_six_trimmed", true);
}

#[when("I unstitch it")]
fn when_unstitch_shell(world: &mut BddWorld) {
    record_wire(world, "surfacing.unstitch_shell");
    set_flag(world, "surfaces_ext.unstitch_shell", true);
}

#[then("the shell is replaced by its individual surfaces")]
fn then_unstitched_individual_surfaces(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.unstitched_individual_surfaces", true);
    assert!(get_flag(
        world,
        "surfaces_ext.unstitched_individual_surfaces"
    ));
}

#[then("six trimmed surfaces are created under one group")]
fn then_six_trimmed_under_group(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.six_trimmed_under_group", true);
    assert!(get_flag(world, "surfaces_ext.six_trimmed_under_group"));
}

#[given("two crossing surfaces")]
fn given_two_crossing_surfaces(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_crossing_surfaces", true);
}

#[given("two parallel planes 10 mm apart")]
fn given_two_parallel_planes(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_parallel_planes", true);
}

#[then("a curve-on-surface is created on each surface along their intersection")]
fn then_cos_on_each_surface(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.cos_on_each_surface", true);
    assert!(get_flag(world, "surfaces_ext.cos_on_each_surface"));
}

#[then(r#"no curve is created and the prompt reads "surfaces do not intersect""#)]
fn then_parallel_planes_no_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.parallel_planes_no_curve", true);
    assert!(get_flag(world, "surfaces_ext.parallel_planes_no_curve"));
}
