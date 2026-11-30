// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for assembly joint domain rules, expressions, limits, solver, and conflict detection.
use super::*;
use crate::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};
use crate::assembly_constraint::AssemblyConstraintUnit;

#[test]
fn joint_type_list_and_capabilities_match_contract() {
    let labels: Vec<&str> = AssemblyJointType::ALL.iter().map(|t| t.label()).collect();
    assert_eq!(
        labels,
        vec![
            "Automatic",
            "Rigid",
            "Rotational",
            "Slider",
            "Cylindrical",
            "Planar",
            "Ball",
        ]
    );
    assert!(!AssemblyJointType::Ball.supports_gap());
    assert!(AssemblyJointType::Planar.supports_gap());
    assert!(AssemblyJointType::Rotational.supports_angular_limits());
    assert!(!AssemblyJointType::Rotational.supports_linear_limits());
    assert!(AssemblyJointType::Slider.supports_linear_limits());
    assert!(AssemblyJointType::Cylindrical.supports_angular_limits());
    assert!(AssemblyJointType::Cylindrical.supports_linear_limits());
    assert!(AssemblyJointType::Rotational.supports_drive());
    assert!(!AssemblyJointType::Planar.supports_drive());
    assert!(!AssemblyJointType::Ball.supports_modify());
}

#[test]
fn parse_joint_expression_handles_arithmetic_and_rejects_nonsense() {
    let sum = parse_joint_expression("7 mm + 3 mm", AssemblyConstraintUnit::Millimeters)
        .expect("sum expression");
    assert!((sum - 10.0).abs() < 1e-9);
    let neg = parse_joint_expression("minus 30 deg", AssemblyConstraintUnit::Degrees)
        .expect("negative degree");
    assert!((neg + 30.0).abs() < 1e-9);
    assert!(parse_joint_expression("nonsense", AssemblyConstraintUnit::Millimeters).is_err());
}

#[test]
fn limits_clamp_on_commit_and_validate_angular_range() {
    let mut limits = AssemblyJointLimits {
        angular_start_enabled: true,
        angular_start_deg: 0.0,
        angular_end_enabled: true,
        angular_end_deg: -30.0,
        angular_current_deg: -15.0,
        linear_start_enabled: true,
        linear_start_mm: 10.0,
        linear_end_enabled: true,
        linear_end_mm: 5.0,
        linear_current_mm: 0.0,
    };
    assert!(limits.is_angular_within_limits(-15.0));
    assert!(!limits.is_angular_within_limits(-60.0));
    limits.normalize_on_commit(AssemblyRelationshipKind::Cylindrical);
    assert!((limits.linear_current_mm - 5.0).abs() < 1e-9);
    assert!((limits.angular_current_deg + 15.0).abs() < 1e-9);
}

#[test]
fn solver_moves_occurrence_and_detects_conflicting_origins() {
    let identity = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let first = AssemblyRelationshipRecipe {
        id: 1,
        name: "Rigid:1".into(),
        kind: AssemblyRelationshipKind::Rigid,
        offset: 5.0,
        joint: Some(AssemblyJointRecipe {
            first_origin: Some(JointOriginRef::corner("A:1", [0.0, 0.0, 8.0])),
            second_origin: Some(JointOriginRef::corner("B:1", [0.0, 0.0, 8.0])),
            ..Default::default()
        }),
        ..Default::default()
    };
    let solved = solver::solve_joint_transform(&first, identity, identity, false);
    assert!((solved[11] - 5.0).abs() < 1e-9);

    let conflicting = AssemblyRelationshipRecipe {
        id: 2,
        name: "Rotational:1".into(),
        kind: AssemblyRelationshipKind::Rotational,
        joint: Some(AssemblyJointRecipe {
            first_origin: Some(JointOriginRef::corner("A:1", [0.0, 0.0, 8.0])),
            second_origin: Some(JointOriginRef::corner("B:1", [40.0, 0.0, 8.0])),
            ..Default::default()
        }),
        ..Default::default()
    };
    assert!(solver::detect_joint_conflict(&[first], &conflicting).is_some());
}
