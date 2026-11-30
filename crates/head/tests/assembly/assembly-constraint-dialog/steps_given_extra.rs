// SPDX-License-Identifier: GPL-2.0-only
//! Additional Given step bindings for Symmetry, Angle, Limits, and Drive preconditions.
use super::super::*;
use super::setup::*;
use cucumber::given;
use oblikovati_gui::GuiAssemblyConstraintAction;
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};

#[given(
    "the user creates an assembly work plane offset 45 mm from the YZ origin plane toward the second occurrence"
)]
fn given_create_wp_45(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::AddWorkPlane {
            base_plane: "YZ Plane".into(),
            offset_mm: 45.0,
        },
    );
}

#[given(
    "the user creates assembly work planes offset 45 mm and 55 mm from the YZ origin plane toward the second occurrence"
)]
fn given_create_wp_45_55(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::AddWorkPlane {
            base_plane: "YZ Plane".into(),
            offset_mm: 45.0,
        },
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::AddWorkPlane {
            base_plane: "YZ Plane".into(),
            offset_mm: 55.0,
        },
    );
}

#[given(
    "the user creates a first-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
fn given_create_symmetry_sol1(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    open_place_on(world, AssemblyConstraintTab::Assembly, 4, 0);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 40.0, 1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:2", 60.0, -1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyWorkPlane {
            name: "Work Plane1".into(),
            offset_mm: 45.0,
        }),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user creates an unsuppressed second-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
#[given(
    "the user creates a second-solution Symmetry between the facing planar sides of the two occurrences about the 45 mm work plane"
)]
fn given_create_symmetry_sol2(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    open_place_on(world, AssemblyConstraintTab::Assembly, 4, 1);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 40.0, 1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:2", 60.0, -1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyWorkPlane {
            name: "Work Plane1".into(),
            offset_mm: 45.0,
        }),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user creates and suppresses a Rotational joint between the movable second occurrence and the grounded first occurrence"
)]
fn given_rotational_joint_suppressed(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::AddRotationalJoint {
            first,
            second,
            suppressed: true,
        },
    );
}

#[given(
    "the user creates a second-solution Angle of 30 degrees between the initially facing planar sides of the two occurrences"
)]
fn given_angle_sol2_30(world: &mut ApplicationWorld) {
    create_face_angle(world, 1, "30 deg", None, None);
}

#[given(
    "the user creates a second-solution Angle of 70 degrees between the initially facing planar sides of the two occurrences"
)]
fn given_angle_sol2_70(world: &mut ApplicationWorld) {
    create_face_angle(world, 1, "70 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 40 degrees between planar faces of those occurrences"
)]
fn given_angle_sol1_40(world: &mut ApplicationWorld) {
    create_face_angle(world, 0, "40 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 50 degrees between planar faces of those occurrences"
)]
fn given_angle_sol1_50(world: &mut ApplicationWorld) {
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
fn given_angle_sol1_70(world: &mut ApplicationWorld) {
    create_face_angle(world, 0, "70 deg", None, None);
}

#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of the two occurrences and names it \"AngleCapture\""
)]
fn given_angle_sol1_70_named(world: &mut ApplicationWorld) {
    create_face_angle(world, 0, "70 deg", None, Some("AngleCapture"));
}

#[given(
    "the user creates a third-solution Angle between the initially facing planar sides using the movable occurrence's local X-directed edge from (0, 0, 0) to (40, 0, 0) mm as its reference vector"
)]
fn given_angle_sol3_x_edge(world: &mut ApplicationWorld) {
    let second = movable_occurrence(world);
    let edge = straight_edge(&second, "EdgeX", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    create_face_angle(world, 2, "30 deg", Some(edge), None);
}

#[given("the user enables its Minimum at 0 mm and Maximum at 10 mm")]
fn given_enable_tangent_limits_0_10(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 mm".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("0 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user enables Minimum at 0 mm and Maximum at 10 mm and sets Use Offset As Resting Position with Offset 3 mm"
)]
fn given_enable_tangent_resting_3(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 mm".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("0 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("3 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given("the user enables Maximum at 60 degrees and Minimum at 10 degrees")]
#[given(
    "the user enables Maximum at 60 degrees and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
fn given_enable_angle_limits_10_60(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("60 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("10 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(false));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user enables Minimum at 10 degrees and Maximum at 60 degrees and sets Use Angle As Resting Position with Angle at 40 degrees"
)]
fn given_enable_angle_resting_40(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("60 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("10 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("40 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user enables Maximum and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
#[given("the user enables Maximum and Minimum at 10 degrees")]
fn given_enable_angle_limits_10_10(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("10 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(false));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user sets Angle to 40 degrees, enables Maximum and Minimum at 10 degrees, and leaves Use Angle As Resting Position unchecked"
)]
fn given_angle_40_limits_10_10(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("40 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("10 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(false));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given("the constraint's limit controls are expanded")]
fn given_edit_expanded(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
}

#[given(
    "the user configures its Drive range to Start 40 degrees and End 50 degrees in a prior Drive session"
)]
fn given_prior_drive_40_50(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetStart("40 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("50 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DriveCancel);
}

#[given("the user configures Drive Start to 40 degrees in a prior Drive session")]
fn given_prior_drive_start_40(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetStart("40 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DriveCancel);
}

#[given(
    "the user configures Drive Start to 40 degrees and End to 90 degrees in a prior Drive session"
)]
fn given_prior_drive_40_90(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetStart("40 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("90 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DriveCancel);
}

#[given("the user opens Drive and moves Position to 60 degrees")]
fn given_open_drive_move_60(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("60 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayForward);
}

#[given("the user drives the Angle to 5 degrees and accepts the position in a prior Drive session")]
fn given_drive_angle_to_5_accept(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetStart("40 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("5 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayBackward);
    dispatch(world, GuiAssemblyConstraintAction::DriveAccept);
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
fn given_default_flags_unchecked(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    assert!(!rel.visible);
    assert!(!rel.lock_rotation);
}
