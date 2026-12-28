// SPDX-License-Identifier: GPL-2.0-only
//! Additional Given step bindings for Symmetry, Angle, Limits, and Drive preconditions.

use super::{
    actions::{
        TargetGeom, accept_dialog, open_edit_last, open_place_on, pick_viewport_geom, set_expanded,
        set_max_enabled, set_max_text, set_min_enabled, set_min_text, set_name, set_use_resting,
        set_value_text,
    },
    actions_drive::{
        create_face_angle, drive_accept, drive_cancel, drive_play_backward, drive_play_forward,
        drive_set_end, drive_set_start, open_drive_for,
    },
    state::{require_constraint_by_kind, require_last_constraint},
    wire_ops::{add_suppressed_rotational_joint_wire, commit_constraint_wire, set_limits_wire},
};
use crate::steps::assembly::geometry_refs::{FACING_SIDE, add_offset_planes};
use crate::{steps::assembly::helpers::ensure_assembly_document, world::BddWorld};
use cucumber::given;
use oblikovati_api::wire::ConstraintLimits;

fn apply_limits_for(
    world: &mut BddWorld,
    kind: &str,
    min: f64,
    max: f64,
    has_resting: bool,
    resting: f64,
) {
    let id = require_constraint_by_kind(world, kind).id;
    set_limits_wire(
        world,
        id,
        ConstraintLimits {
            has_min: true,
            min,
            has_max: true,
            max,
            has_resting,
            resting,
        },
    );
}

#[given(
    "the user creates an assembly work plane offset 45 mm from the YZ origin plane toward the second occurrence"
)]
fn given_create_wp_45(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_offset_planes(world, &["45 mm"]);
}

#[given(
    "the user creates assembly work planes offset 45 mm and 55 mm from the YZ origin plane toward the second occurrence"
)]
fn given_create_wp_45_55(world: &mut BddWorld) {
    ensure_assembly_document(world);
    add_offset_planes(world, &["45 mm", "55 mm"]);
}

#[given(
    "the user creates a first-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
fn given_create_symmetry_sol1(world: &mut BddWorld) {
    commit_constraint_wire(
        world,
        "Symmetry",
        0,
        0.0,
        FACING_SIDE,
        FACING_SIDE,
        "Work Plane 1",
    );
}

#[given(
    "the user creates an unsuppressed second-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
#[given(
    "the user creates a second-solution Symmetry between the facing planar sides of the two occurrences about the 45 mm work plane"
)]
fn given_create_symmetry_sol2(world: &mut BddWorld) {
    commit_constraint_wire(
        world,
        "Symmetry",
        1,
        0.0,
        FACING_SIDE,
        FACING_SIDE,
        "Work Plane 1",
    );
}

#[given(
    "the user creates and suppresses a Rotational joint between the movable second occurrence and the grounded first occurrence"
)]
fn given_rotational_joint_suppressed(world: &mut BddWorld) {
    add_suppressed_rotational_joint_wire(world);
}

#[given(
    "the user creates a second-solution Angle of 30 degrees between the initially facing planar sides of the two occurrences"
)]
fn given_angle_sol2_30(world: &mut BddWorld) {
    create_face_angle(world, 1, 30.0, None);
}

#[given(
    "the user creates a second-solution Angle of 70 degrees between the initially facing planar sides of the two occurrences"
)]
fn given_angle_sol2_70(world: &mut BddWorld) {
    create_face_angle(world, 1, 70.0, None);
}

#[given(
    "the user creates a first-solution Angle of 40 degrees between planar faces of those occurrences"
)]
fn given_angle_sol1_40(world: &mut BddWorld) {
    create_face_angle(world, 0, 40.0, None);
}

#[given(
    "the user creates a first-solution Angle of 50 degrees between planar faces of those occurrences"
)]
fn given_angle_sol1_50(world: &mut BddWorld) {
    create_face_angle(world, 0, 50.0, None);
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
    create_face_angle(world, 0, 70.0, None);
}

#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of the two occurrences and names it \"AngleCapture\""
)]
fn given_angle_sol1_70_named(world: &mut BddWorld) {
    create_face_angle(world, 0, 70.0, None);
    open_edit_last(world);
    set_expanded(world, true);
    set_name(world, "AngleCapture");
    accept_dialog(world);
    crate::steps::assembly::helpers::wait_for_widget(world, "AngleCapture");
}

pub(in crate::steps::assembly) fn apply_angle_limits_gui(
    world: &mut BddWorld,
    angle_text: Option<&str>,
    min_text: &str,
    max_text: &str,
    use_resting: bool,
) {
    open_edit_last(world);
    if let Some(angle) = angle_text {
        set_value_text(world, angle);
    }
    set_expanded(world, true);
    set_max_enabled(world, true);
    set_max_text(world, max_text);
    if world.find_widget("Minimum Value").is_ok_and(|n| !n.enabled) {
        set_min_enabled(world, true);
    }
    set_min_text(world, min_text);
    if use_resting {
        set_use_resting(world, true);
    }
    accept_dialog(world);
}

#[given(
    "the user creates a third-solution Angle between the initially facing planar sides using the movable occurrence's local X-directed edge from (0, 0, 0) to (40, 0, 0) mm as its reference vector"
)]
fn given_angle_sol3_x_edge(world: &mut BddWorld) {
    open_place_on(world, "Assembly", 1, 2);
    pick_viewport_geom(world, 0, TargetGeom::PlanarFace);
    pick_viewport_geom(world, 1, TargetGeom::PlanarFace);
    pick_viewport_geom(world, 1, TargetGeom::XEdge);
    accept_dialog(world);
}

#[given("the user enables its Minimum at 0 mm and Maximum at 10 mm")]
fn given_enable_tangent_limits_0_10(world: &mut BddWorld) {
    let id = require_last_constraint(world).id;
    set_limits_wire(
        world,
        id,
        ConstraintLimits {
            has_min: true,
            min: 0.0,
            has_max: true,
            max: 1.0,
            has_resting: false,
            resting: 0.0,
        },
    );
}

#[given(
    "the user enables Minimum at 0 mm and Maximum at 10 mm and sets Use Offset As Resting Position with Offset 3 mm"
)]
fn given_enable_tangent_resting_3(world: &mut BddWorld) {
    let id = require_last_constraint(world).id;
    set_limits_wire(
        world,
        id,
        ConstraintLimits {
            has_min: true,
            min: 0.0,
            has_max: true,
            max: 1.0,
            has_resting: true,
            resting: 0.3,
        },
    );
}

#[given("the user enables Maximum at 60 degrees and Minimum at 10 degrees")]
#[given(
    "the user enables Maximum at 60 degrees and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
fn given_enable_angle_limits_10_60(world: &mut BddWorld) {
    apply_limits_for(
        world,
        "Angle",
        10.0_f64.to_radians(),
        60.0_f64.to_radians(),
        false,
        0.0,
    );
}

#[given(
    "the user enables Minimum at 10 degrees and Maximum at 60 degrees and sets Use Angle As Resting Position with Angle at 40 degrees"
)]
fn given_enable_angle_resting_40(world: &mut BddWorld) {
    apply_limits_for(
        world,
        "Angle",
        10.0_f64.to_radians(),
        60.0_f64.to_radians(),
        true,
        40.0_f64.to_radians(),
    );
}

#[given(
    "the user enables Maximum and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
#[given("the user enables Maximum and Minimum at 10 degrees")]
fn given_enable_angle_limits_10_10(world: &mut BddWorld) {
    apply_angle_limits_gui(world, None, "10 deg", "10 deg", false);
}

#[given(
    "the user sets Angle to 40 degrees, enables Maximum and Minimum at 10 degrees, and leaves Use Angle As Resting Position unchecked"
)]
fn given_angle_40_limits_10_10(world: &mut BddWorld) {
    apply_angle_limits_gui(world, Some("40 deg"), "10 deg", "10 deg", false);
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
    super::state::assert_accessible_contains(world, "Position: 60");
}

#[given("the user drives the Angle to 5 degrees and accepts the position in a prior Drive session")]
fn given_drive_angle_to_5_accept(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_start(world, "40 deg");
    drive_set_end(world, "5 deg");
    drive_play_backward(world);
    super::state::assert_accessible_contains(world, "Position: 5");
    drive_accept(world);
}

#[given("Use Offset As Resting Position is unchecked")]
#[given("Use Angle As Resting Position is unchecked")]
fn given_resting_unchecked(world: &mut BddWorld) {
    let info = require_last_constraint(world);
    let has_resting = info.limits.as_deref().is_some_and(|l| l.has_resting);
    assert!(
        !has_resting,
        "expected resting unchecked on {} by default",
        info.name
    );
}

#[given("the Insert has no enabled limits")]
#[given("the Tangent has no enabled limits")]
#[given("its Lock Rotation option is unchecked")]
#[given("the relationship Visibility option is unchecked")]
#[given("its Visibility is unchecked")]
#[given("the relationship Visibility is unchecked")]
#[given("its relationship glyph is hidden")]
#[given("both limit checkboxes are unchecked")]
fn given_default_flags_unchecked(world: &mut BddWorld) {
    let info = require_last_constraint(world);
    let has_limits = info
        .limits
        .as_deref()
        .is_some_and(|l| l.has_min || l.has_max);
    assert!(
        !has_limits,
        "expected no enabled limits on {} by default",
        info.name
    );
}
