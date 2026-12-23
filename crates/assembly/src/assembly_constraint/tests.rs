// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};

#[test]
fn values_show_their_unit() {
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
