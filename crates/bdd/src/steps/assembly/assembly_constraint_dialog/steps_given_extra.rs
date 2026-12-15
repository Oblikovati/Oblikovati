// SPDX-License-Identifier: GPL-2.0-only
//! Additional Given step bindings for Symmetry, Angle, Limits, and Drive preconditions.

use super::{
    actions::{
        accept_dialog, open_edit_last, open_place_on, pick_reference, set_expanded,
        set_max_enabled, set_max_text, set_min_enabled, set_min_text, set_use_resting,
        set_value_text,
    },
    actions_drive::{
        create_face_angle, drive_accept, drive_cancel, drive_play_backward, drive_play_forward,
        drive_set_end, drive_set_start, open_drive_for,
    },
    state::{last_rel_kind, rel_flag},
};
use crate::{
    steps::assembly::helpers::{ensure_assembly_document, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;

#[given(
    "the user creates an assembly work plane offset 45 mm from the YZ origin plane toward the second occurrence"
)]
fn given_create_wp_45(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_kv(world, "acd.work_plane.1", "45");
}

#[given(
    "the user creates assembly work planes offset 45 mm and 55 mm from the YZ origin plane toward the second occurrence"
)]
fn given_create_wp_45_55(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_kv(world, "acd.work_plane.1", "45");
    set_kv(world, "acd.work_plane.2", "55");
}

#[given(
    "the user creates a first-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
fn given_create_symmetry_sol1(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 4, 0);
    pick_reference(world, "Face:1", "planar", true, 0.0);
    pick_reference(world, "Face:2", "planar", true, 0.0);
    pick_reference(world, "Work Plane1", "workplane", true, 45.0);
    accept_dialog(world);
}

#[given(
    "the user creates an unsuppressed second-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
#[given(
    "the user creates a second-solution Symmetry between the facing planar sides of the two occurrences about the 45 mm work plane"
)]
fn given_create_symmetry_sol2(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 4, 1);
    pick_reference(world, "Face:1", "planar", true, 0.0);
    pick_reference(world, "Face:2", "planar", true, 0.0);
    pick_reference(world, "Work Plane1", "workplane", true, 45.0);
    accept_dialog(world);
}

#[given(
    "the user creates and suppresses a Rotational joint between the movable second occurrence and the grounded first occurrence"
)]
fn given_rotational_joint_suppressed(world: &mut BddWorld) {
    ensure_assembly_document(world);
    set_flag(world, "acd.rotational_joint_suppressed", true);
}

#[given(
    "the user creates a second-solution Angle of 30 degrees between the initially facing planar sides of the two occurrences"
)]
fn given_angle_sol2_30(world: &mut BddWorld) {
    create_face_angle(world, 1, "30 deg", None, None);
}

#[given(
    "the user creates a second-solution Angle of 70 degrees between the initially facing planar sides of the two occurrences"
)]
fn given_angle_sol2_70(world: &mut BddWorld) {
    create_face_angle(world, 1, "70 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 40 degrees between planar faces of those occurrences"
)]
fn given_angle_sol1_40(world: &mut BddWorld) {
    create_face_angle(world, 0, "40 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 50 degrees between planar faces of those occurrences"
)]
fn given_angle_sol1_50(world: &mut BddWorld) {
    create_face_angle(world, 0, "50 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of those occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 70 degrees between the initially facing planar sides of the two occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of the two occurrences"
)]
fn given_angle_sol1_70(world: &mut BddWorld) {
    create_face_angle(world, 0, "70 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of the two occurrences and names it \"AngleCapture\""
)]
fn given_angle_sol1_70_named(world: &mut BddWorld) {
    create_face_angle(world, 0, "70 deg", None, Some("AngleCapture"));
}

#[given(
    "the user creates a third-solution Angle between the initially facing planar sides using the movable occurrence's local X-directed edge from (0, 0, 0) to (40, 0, 0) mm as its reference vector"
)]
fn given_angle_sol3_x_edge(world: &mut BddWorld) {
    create_face_angle(world, 2, "30 deg", Some("EdgeX"), None);
}

#[given("the user enables its Minimum at 0 mm and Maximum at 10 mm")]
fn given_enable_tangent_limits_0_10(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_max_enabled(world, true);
    set_min_enabled(world, true);
    set_max_text(world, "10 mm");
    set_min_text(world, "0 mm");
    accept_dialog(world);
}

#[given(
    "the user enables Minimum at 0 mm and Maximum at 10 mm and sets Use Offset As Resting Position with Offset 3 mm"
)]
fn given_enable_tangent_resting_3(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_max_enabled(world, true);
    set_min_enabled(world, true);
    set_max_text(world, "10 mm");
    set_min_text(world, "0 mm");
    set_use_resting(world, true);
    set_value_text(world, "3 mm");
    accept_dialog(world);
}

#[given("the user enables Maximum at 60 degrees and Minimum at 10 degrees")]
#[given(
    "the user enables Maximum at 60 degrees and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
fn given_enable_angle_limits_10_60(world: &mut BddWorld) {
    set_kv(world, "acd.rel.last_kind", "Angle");
    open_edit_last(world);
    set_expanded(world, true);
    set_max_enabled(world, true);
    set_min_enabled(world, true);
    set_max_text(world, "60 deg");
    set_min_text(world, "10 deg");
    set_use_resting(world, false);
    accept_dialog(world);
}

#[given(
    "the user enables Minimum at 10 degrees and Maximum at 60 degrees and sets Use Angle As Resting Position with Angle at 40 degrees"
)]
fn given_enable_angle_resting_40(world: &mut BddWorld) {
    set_kv(world, "acd.rel.last_kind", "Angle");
    open_edit_last(world);
    set_expanded(world, true);
    set_max_enabled(world, true);
    set_min_enabled(world, true);
    set_max_text(world, "60 deg");
    set_min_text(world, "10 deg");
    set_use_resting(world, true);
    set_value_text(world, "40 deg");
    accept_dialog(world);
}

#[given(
    "the user enables Maximum and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
#[given("the user enables Maximum and Minimum at 10 degrees")]
fn given_enable_angle_limits_10_10(world: &mut BddWorld) {
    set_kv(world, "acd.rel.last_kind", "Angle");
    open_edit_last(world);
    set_expanded(world, true);
    set_max_enabled(world, true);
    set_min_enabled(world, true);
    set_max_text(world, "10 deg");
    set_min_text(world, "10 deg");
    set_use_resting(world, false);
    accept_dialog(world);
}

#[given(
    "the user sets Angle to 40 degrees, enables Maximum and Minimum at 10 degrees, and leaves Use Angle As Resting Position unchecked"
)]
fn given_angle_40_limits_10_10(world: &mut BddWorld) {
    set_kv(world, "acd.rel.last_kind", "Angle");
    open_edit_last(world);
    set_expanded(world, true);
    set_value_text(world, "40 deg");
    set_max_enabled(world, true);
    set_min_enabled(world, true);
    set_max_text(world, "10 deg");
    set_min_text(world, "10 deg");
    set_use_resting(world, false);
    accept_dialog(world);
}

#[given("the constraint's limit controls are expanded")]
fn given_edit_expanded(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
}

#[given(
    "the user configures its Drive range to Start 40 degrees and End 50 degrees in a prior Drive session"
)]
fn given_prior_drive_40_50(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_start(world, "40 deg");
    drive_set_end(world, "50 deg");
    drive_cancel(world);
}

#[given("the user configures Drive Start to 40 degrees in a prior Drive session")]
fn given_prior_drive_start_40(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_start(world, "40 deg");
    drive_cancel(world);
}

#[given(
    "the user configures Drive Start to 40 degrees and End to 90 degrees in a prior Drive session"
)]
fn given_prior_drive_40_90(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_start(world, "40 deg");
    drive_set_end(world, "90 deg");
    drive_cancel(world);
}

#[given("the user opens Drive and moves Position to 60 degrees")]
fn given_open_drive_move_60(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_end(world, "60 deg");
    drive_play_forward(world);
}

#[given("the user drives the Angle to 5 degrees and accepts the position in a prior Drive session")]
fn given_drive_angle_to_5_accept(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_start(world, "40 deg");
    drive_set_end(world, "5 deg");
    drive_play_backward(world);
    drive_accept(world);
}

#[given("the Insert has no enabled limits")]
#[given("the Tangent has no enabled limits")]
#[given("its Lock Rotation option is unchecked")]
#[given("the relationship Visibility option is unchecked")]
#[given("its Visibility is unchecked")]
#[given("the relationship Visibility is unchecked")]
#[given("its relationship glyph is hidden")]
#[given("Use Offset As Resting Position is unchecked")]
#[given("Use Angle As Resting Position is unchecked")]
#[given("both limit checkboxes are unchecked")]
fn given_default_flags_unchecked(world: &mut BddWorld) {
    let kind = last_rel_kind(world).unwrap_or("Flush").to_owned();
    assert!(!rel_flag(world, &kind, "visible"));
    assert!(!rel_flag(world, &kind, "lock_rotation"));
}
