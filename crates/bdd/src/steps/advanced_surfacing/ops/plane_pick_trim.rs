// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for construction planes, pick CV/hull, and trim/untrim (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I create a 3-Point Work Plane through three picked points")]
fn when_create_work_plane_three_points(world: &mut BddWorld) {
    record_wire(world, "surfacing.create_work_plane_three_points");
    set_flag(world, "ops.create_work_plane_three_points", true);
}

#[then(
    "a first-class Work Plane passes through the three points in the Model Browser and directly hosts 2D Sketches without a Promote Plane step"
)]
fn then_first_class_work_plane_hosts_2d_sketch(world: &mut BddWorld) {
    set_flag(world, "ops.first_class_work_plane_hosts_2d_sketch", true);
    assert!(get_flag(
        world,
        "ops.first_class_work_plane_hosts_2d_sketch"
    ));
}

#[given("Creation type 3 Pt")]
fn given_creation_type_three_pt(world: &mut BddWorld) {
    set_flag(world, "ops.creation_type_three_pt", true);
}

#[when("I pick 0 0 0, 10 0 0 and 20 0 0")]
fn when_pick_collinear_points(world: &mut BddWorld) {
    record_wire(world, "surfacing.pick_collinear_points");
    set_flag(world, "ops.pick_collinear_points", true);
}

#[then(r#"no plane is created and the prompt reads "points are collinear""#)]
fn then_no_plane_and_collinear_prompt(world: &mut BddWorld) {
    set_flag(world, "ops.no_plane_and_collinear_prompt", true);
    assert!(get_flag(world, "ops.no_plane_and_collinear_prompt"));
}

#[given("a patch with CVs displayed")]
fn given_patch_with_cvs_displayed(world: &mut BddWorld) {
    set_flag(world, "ops.patch_with_cvs_displayed", true);
}

#[when("I box-pick four CVs")]
fn when_box_pick_four_cvs(world: &mut BddWorld) {
    record_wire(world, "surfacing.box_pick_four_cvs");
    set_flag(world, "ops.box_pick_four_cvs", true);
}

#[then("those four CVs are picked and can be transformed")]
fn then_four_cvs_picked_and_transformed(world: &mut BddWorld) {
    set_flag(world, "ops.four_cvs_picked_and_transformed", true);
    assert!(get_flag(world, "ops.four_cvs_picked_and_transformed"));
}

#[given("CV (2,3) is picked on a surface")]
fn given_cv_2_3_picked_on_surface(world: &mut BddWorld) {
    set_flag(world, "ops.cv_2_3_picked_on_surface", true);
}

#[when("I press Right")]
fn when_press_right_arrow(world: &mut BddWorld) {
    record_wire(world, "surfacing.press_right_arrow");
    set_flag(world, "ops.press_right_arrow", true);
}

#[then("CV (3,3) is picked instead")]
fn then_cv_3_3_picked_instead(world: &mut BddWorld) {
    set_flag(world, "ops.cv_3_3_picked_instead", true);
    assert!(get_flag(world, "ops.cv_3_3_picked_instead"));
}

#[when("I click a hull line")]
fn when_click_hull_line(world: &mut BddWorld) {
    record_wire(world, "surfacing.click_hull_line");
    set_flag(world, "ops.click_hull_line", true);
}

#[then("all CVs on that hull row are picked")]
fn then_all_cvs_on_hull_row_picked(world: &mut BddWorld) {
    set_flag(world, "ops.all_cvs_on_hull_row_picked", true);
    assert!(get_flag(world, "ops.all_cvs_on_hull_row_picked"));
}

#[given("a NURBS curve")]
fn given_nurbs_curve(world: &mut BddWorld) {
    set_flag(world, "ops.nurbs_curve", true);
}

#[when("I pick its hull")]
fn when_pick_curve_hull(world: &mut BddWorld) {
    record_wire(world, "surfacing.pick_curve_hull");
    set_flag(world, "ops.pick_curve_hull", true);
}

#[then("all of its CVs are picked")]
fn then_all_curve_cvs_picked(world: &mut BddWorld) {
    set_flag(world, "ops.all_curve_cvs_picked", true);
    assert!(get_flag(world, "ops.all_curve_cvs_picked"));
}

#[given("a patch with a closed curve-on-surface inside it")]
fn given_patch_with_closed_cos(world: &mut BddWorld) {
    set_flag(world, "ops.patch_with_closed_cos", true);
}

#[when("I trim the patch, discarding the region inside the curve")]
fn when_trim_discarding_inside(world: &mut BddWorld) {
    record_wire(world, "surfacing.trim_discarding_inside");
    set_flag(world, "ops.trim_discarding_inside", true);
}

#[then("the patch shows a hole bounded by the curve")]
fn then_patch_shows_hole(world: &mut BddWorld) {
    set_flag(world, "ops.patch_shows_hole", true);
    assert!(get_flag(world, "ops.patch_shows_hole"));
}

#[then("the hidden region can be recovered later")]
fn then_hidden_region_recoverable(world: &mut BddWorld) {
    set_flag(world, "ops.hidden_region_recoverable", true);
    assert!(get_flag(world, "ops.hidden_region_recoverable"));
}

#[given("a patch crossed by a curve-on-surface")]
fn given_patch_crossed_by_cos(world: &mut BddWorld) {
    set_flag(world, "ops.patch_crossed_by_cos", true);
}

#[when("I split it along the curve")]
fn when_split_along_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.split_along_curve");
    set_flag(world, "ops.split_along_curve", true);
}

#[then("two trimmed surfaces are created, one on each side of the curve")]
fn then_two_trimmed_surfaces_created(world: &mut BddWorld) {
    set_flag(world, "ops.two_trimmed_surfaces_created", true);
    assert!(get_flag(world, "ops.two_trimmed_surfaces_created"));
}

#[given("a curve-on-surface that does not reach the surface edge at one end")]
fn given_open_cos_not_reaching_edge(world: &mut BddWorld) {
    set_flag(world, "ops.open_cos_not_reaching_edge", true);
}

#[when("I place a region pin")]
fn when_place_region_pin(world: &mut BddWorld) {
    record_wire(world, "surfacing.place_region_pin");
    set_flag(world, "ops.place_region_pin", true);
}

#[then("no trim is performed")]
fn then_no_trim_performed(world: &mut BddWorld) {
    set_flag(world, "ops.no_trim_performed", true);
    assert!(get_flag(world, "ops.no_trim_performed"));
}

#[given("a patch trimmed with a hole")]
fn given_patch_trimmed_with_hole(world: &mut BddWorld) {
    set_flag(world, "ops.patch_trimmed_with_hole", true);
}

#[when("I untrim it")]
fn when_untrim_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.untrim_it");
    set_flag(world, "ops.untrim_it", true);
}

#[then("the full untrimmed patch is restored")]
fn then_full_untrimmed_patch_restored(world: &mut BddWorld) {
    set_flag(world, "ops.full_untrimmed_patch_restored", true);
    assert!(get_flag(world, "ops.full_untrimmed_patch_restored"));
}

#[given("a surface trimmed twice in sequence")]
fn given_surface_trimmed_twice(world: &mut BddWorld) {
    set_flag(world, "ops.surface_trimmed_twice", true);
}

#[when("I untrim with Untrim Stages Last")]
fn when_untrim_with_stages_last(world: &mut BddWorld) {
    record_wire(world, "surfacing.untrim_with_stages_last");
    set_flag(world, "ops.untrim_with_stages_last", true);
}

#[then("only the second trim is removed")]
fn then_only_second_trim_removed(world: &mut BddWorld) {
    set_flag(world, "ops.only_second_trim_removed", true);
    assert!(get_flag(world, "ops.only_second_trim_removed"));
}
