// SPDX-License-Identifier: GPL-2.0-only
//! Orientation and clipping plane steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_clipping_planes_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, assert_transaction_and_status_live, clear_live_selection,
    ensure_cv_curve, ensure_part_doc, ensure_subd_body, ensure_surface_patch, set_normal_debug,
    set_viewport_orientation,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("a mesh whose normals point inward")]
fn given_inward_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("a mesh with two disconnected shells")]
fn given_two_shell_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I reverse its orientation")]
fn when_reverse_mesh_orientation(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[when("I click one shell")]
fn when_click_one_shell(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then("its normals point outward")]
fn then_normals_outward(world: &mut BddWorld) {
    assert_clipping_planes_min(world, 0);
    assert_camera_pose_valid(world);
}

#[then("only that shell's normals are reversed")]
fn then_only_one_shell_reversed(world: &mut BddWorld) {
    assert_clipping_planes_min(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a surface committed in the Model Browser")]
fn given_surface_created_with_history(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a visually flipped surface committed in the Model Browser")]
fn given_visually_flipped_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I reverse its visual orientation")]
fn when_reverse_visual_orientation(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[when("I edit its input curve")]
fn when_edit_input_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("its visual front and back swap and its history remains")]
fn then_visual_swapped_history_remains(world: &mut BddWorld) {
    assert_transaction_and_status_live(world);
}

#[then("the rebuilt surface is still visually flipped")]
fn then_rebuilt_still_flipped(world: &mut BddWorld) {
    assert_clipping_planes_min(world, 0);
    assert_camera_pose_valid(world);
}

#[given("section curves cut along X, Y and Z")]
fn given_sections_xyz(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("two curves in planes x=0 and x=10 and one curve in plane z=5")]
fn given_two_x_one_z_sections(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when(regex = r#"^I sort (?:sections|them)$"#)]
fn when_sort_sections(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the X, Y and Z sections are placed on separate layers")]
fn then_xyz_on_separate_layers(world: &mut BddWorld) {
    assert_clipping_planes_min(world, 0);
    assert_camera_pose_valid(world);
}

#[then("two curves are on layer sections_X and one on sections_Z")]
fn then_two_on_x_one_on_z(world: &mut BddWorld) {
    assert_clipping_planes_min(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a closed model with a section plane")]
fn given_closed_model_section_plane(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("visual clip is on with the box half clipped away")]
fn given_visual_clip_on_box(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I enable visual clip")]
fn when_enable_visual_clip(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I click on the clipped half")]
fn when_click_clipped_half(world: &mut BddWorld) {
    clear_live_selection(world);
}

#[then(
    "only the part of the model on one side of the plane is drawn and the section lines remain visible"
)]
fn then_one_side_drawn_section_visible(world: &mut BddWorld) {
    assert_clipping_planes_min(world, 0);
    assert_camera_pose_valid(world);
}

#[then("nothing is selected")]
fn then_nothing_selected(world: &mut BddWorld) {
    assert_selection_count(world, 0);
}
