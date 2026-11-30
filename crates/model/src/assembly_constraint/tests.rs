// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};

#[test]
fn expression_parsing_and_formatting_cover_all_units() {
    assert_eq!(
        parse_constraint_expression("5 mm", AssemblyConstraintUnit::Millimeters),
        Ok(5.0)
    );
    assert_eq!(
        parse_constraint_expression("30 degrees", AssemblyConstraintUnit::Degrees),
        Ok(30.0)
    );
    assert_eq!(
        parse_constraint_expression("2 ul", AssemblyConstraintUnit::Unitless),
        Ok(2.0)
    );
    assert!(parse_constraint_expression("badexpr", AssemblyConstraintUnit::Degrees).is_err());
    assert_eq!(
        format_constraint_value(5.0, AssemblyConstraintUnit::Millimeters),
        "5.000 mm"
    );
    assert_eq!(
        format_constraint_value(30.0, AssemblyConstraintUnit::Degrees),
        "30.000 deg"
    );
    assert_eq!(
        format_constraint_value(1.0, AssemblyConstraintUnit::Unitless),
        "1.000 ul"
    );
}

#[test]
fn limit_validation_reports_offending_field() {
    let mut limits = AssemblyRelationshipLimits {
        use_resting: true,
        min_enabled: true,
        min_value: 10.0,
        max_enabled: true,
        max_value: 60.0,
    };
    assert_eq!(validate_limits(40.0, &limits), Ok(()));
    assert_eq!(
        validate_limits(90.0, &limits),
        Err(LimitViolationField::Value)
    );
    assert_eq!(
        validate_limits(0.0, &limits),
        Err(LimitViolationField::Value)
    );
    limits.use_resting = false;
    limits.max_value = 5.0;
    assert_eq!(
        validate_limits_with_focus(40.0, &limits, Some(LimitViolationField::Maximum)),
        Err(LimitViolationField::Maximum)
    );
    limits.max_value = 10.0;
    assert_eq!(validate_limits(40.0, &limits), Ok(()));
}

#[test]
fn reference_acceptance_matches_constraint_rules() {
    let asm_yz = AssemblyConstraintRef::AssemblyOriginPlane("YZ Plane".into());
    let asm_xz = AssemblyConstraintRef::AssemblyOriginPlane("XZ Plane".into());
    let occ_yz = AssemblyConstraintRef::OccurrenceOriginPlane {
        occurrence: "B:1".into(),
        plane: "YZ Plane".into(),
    };
    assert!(is_reference_accepted(
        AssemblyConstraintTab::Assembly,
        0,
        0,
        0,
        None,
        &asm_yz,
        false
    ));
    assert!(!is_reference_accepted(
        AssemblyConstraintTab::Assembly,
        0,
        0,
        1,
        Some(&asm_yz),
        &asm_xz,
        false
    ));
    assert!(is_reference_accepted(
        AssemblyConstraintTab::Assembly,
        0,
        0,
        1,
        Some(&asm_yz),
        &occ_yz,
        false
    ));
    let face1 = AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence: "A:1".into(),
        face_id: "F1".into(),
        normal: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
    };
    let face2 = AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence: "B:1".into(),
        face_id: "F2".into(),
        normal: [-1.0, 0.0, 0.0],
        origin: [20.0, 0.0, 0.0],
    };
    assert!(!is_reference_accepted(
        AssemblyConstraintTab::Assembly,
        2,
        0,
        1,
        Some(&face1),
        &face2,
        false
    ));
    assert!(!is_reference_accepted(
        AssemblyConstraintTab::Assembly,
        3,
        0,
        0,
        None,
        &face1,
        false
    ));
}

#[test]
fn solver_moves_occurrence_and_detects_angle_conflict() {
    let base = [
        1.0, 0.0, 0.0, 60.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let flush = AssemblyRelationshipRecipe {
        id: 1,
        name: "Flush:1".into(),
        kind: AssemblyRelationshipKind::Flush,
        plane: "YZ Plane".into(),
        offset: 5.0,
        ..Default::default()
    };
    let moved = solver::solve_occurrence_transform(&base, &flush, "B:1");
    assert_eq!(moved[3], 65.0);

    let mate = AssemblyRelationshipRecipe {
        id: 2,
        name: "Mate:1".into(),
        kind: AssemblyRelationshipKind::Mate,
        plane: "XZ Plane".into(),
        offset: 0.0,
        ..Default::default()
    };
    let angle = AssemblyRelationshipRecipe {
        id: 3,
        name: "Angle:1".into(),
        kind: AssemblyRelationshipKind::Angle,
        plane: "XY Plane".into(),
        offset: 30.0,
        ..Default::default()
    };
    assert!(solver::detect_relationship_conflict(&[flush, mate], &angle).is_some());
}
