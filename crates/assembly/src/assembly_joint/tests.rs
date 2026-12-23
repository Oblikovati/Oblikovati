// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for assembly joint limits.
use super::*;
use crate::assembly::AssemblyRelationshipKind;

#[test]
fn joint_types_name_the_limits_that_they_support() {
    assert!(AssemblyJointType::Rotational.supports_angular_limits());
    assert!(!AssemblyJointType::Rotational.supports_linear_limits());
    assert!(AssemblyJointType::Slider.supports_linear_limits());
    assert!(AssemblyJointType::Cylindrical.supports_angular_limits());
    assert!(AssemblyJointType::Cylindrical.supports_linear_limits());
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
