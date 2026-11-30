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

#[test]
fn constraint_set_reference_acceptance_accepts_only_distinct_ucs() {
    let asm_ucs = AssemblyConstraintRef::AssemblyUcs {
        name: "UCS1".into(),
        origin: [0.0, 0.0, 0.0],
        x_dir: [1.0, 0.0, 0.0],
        y_dir: [0.0, 1.0, 0.0],
        z_dir: [0.0, 0.0, 1.0],
    };
    let occ2_ucs = AssemblyConstraintRef::OccurrenceUcs {
        occurrence: "LayoutComponent:2".into(),
        name: "UCS1".into(),
        origin: [0.0, 0.0, 0.0],
        x_dir: [0.0, 1.0, 0.0],
        y_dir: [-1.0, 0.0, 0.0],
        z_dir: [0.0, 0.0, 1.0],
    };
    let occ1_ucs = AssemblyConstraintRef::OccurrenceUcs {
        occurrence: "LayoutComponent:1".into(),
        name: "UCS1".into(),
        origin: [0.0, 0.0, 0.0],
        x_dir: [0.0, 1.0, 0.0],
        y_dir: [-1.0, 0.0, 0.0],
        z_dir: [0.0, 0.0, 1.0],
    };
    let face = AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence: "LayoutComponent:2".into(),
        face_id: "TopFace".into(),
        normal: [0.0, 0.0, 1.0],
        origin: [0.0, 0.0, 8.0],
    };
    assert!(!is_reference_accepted(
        AssemblyConstraintTab::ConstraintSet,
        0,
        0,
        0,
        None,
        &face,
        false
    ));
    assert!(is_reference_accepted(
        AssemblyConstraintTab::ConstraintSet,
        0,
        0,
        0,
        None,
        &asm_ucs,
        false
    ));
    assert!(!is_reference_accepted(
        AssemblyConstraintTab::ConstraintSet,
        0,
        0,
        1,
        Some(&asm_ucs),
        &asm_ucs,
        false
    ));
    assert!(is_reference_accepted(
        AssemblyConstraintTab::ConstraintSet,
        0,
        0,
        1,
        Some(&asm_ucs),
        &occ2_ucs,
        false
    ));
    assert!(is_reference_accepted(
        AssemblyConstraintTab::ConstraintSet,
        0,
        0,
        1,
        Some(&occ2_ucs),
        &occ1_ucs,
        false
    ));
}

#[test]
fn constraint_set_expands_three_flushes_and_solves_rotation_and_mixed_suppression() {
    use crate::assembly::AssemblyOccurrenceRecipe;
    let asm_ucs = AssemblyConstraintRef::AssemblyUcs {
        name: "UCS1".into(),
        origin: [0.0, 0.0, 0.0],
        x_dir: [1.0, 0.0, 0.0],
        y_dir: [0.0, 1.0, 0.0],
        z_dir: [0.0, 0.0, 1.0],
    };
    let occ2_ucs = AssemblyConstraintRef::OccurrenceUcs {
        occurrence: "LayoutComponent:2".into(),
        name: "UCS1".into(),
        origin: [0.0, 0.0, 0.0],
        x_dir: [0.0, 1.0, 0.0],
        y_dir: [-1.0, 0.0, 0.0],
        z_dir: [0.0, 0.0, 1.0],
    };
    let occ1_ucs = AssemblyConstraintRef::OccurrenceUcs {
        occurrence: "LayoutComponent:1".into(),
        name: "UCS1".into(),
        origin: [0.0, 0.0, 0.0],
        x_dir: [0.0, 1.0, 0.0],
        y_dir: [-1.0, 0.0, 0.0],
        z_dir: [0.0, 0.0, 1.0],
    };
    let mut next_id = 0u64;
    let mut alloc = || {
        next_id += 1;
        next_id
    };
    let first_set =
        constraint_set::expand_constraint_set(&asm_ucs, &occ2_ucs, "", false, &[], &mut alloc);
    assert_eq!(first_set.len(), 3);
    assert!(
        first_set
            .iter()
            .all(|r| r.kind == AssemblyRelationshipKind::Flush && !r.suppressed && r.offset == 0.0)
    );

    let mut rows = vec![
        AssemblyOccurrenceRecipe {
            name: "LayoutComponent:1".into(),
            grounded: true,
            transform: vec![
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
            ..Default::default()
        },
        AssemblyOccurrenceRecipe {
            name: "LayoutComponent:2".into(),
            grounded: false,
            transform: vec![
                1.0, 0.0, 0.0, 6.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
            ..Default::default()
        },
    ];
    let (movable, solved) = constraint_set::solve_constraint_set_transform(
        &rows,
        &asm_ucs,
        &occ2_ucs,
        [true, true, true],
    )
    .expect("should solve assembly-to-occurrence set");
    assert_eq!(movable, "LayoutComponent:2");
    assert!((solved[3]).abs() < 1e-9);
    assert!((solved[0]).abs() < 1e-9 && (solved[1] - 1.0).abs() < 1e-9);
    rows[1].transform = solved.to_vec();

    // Offset first Flush by 5 mm along X.
    let mut edited = first_set[0].clone();
    edited.offset = 5.0;
    let shifted = solver::solve_occurrence_transform_in_assembly(&rows, &solved, &edited, &movable);
    assert!((shifted[3] - 5.0).abs() < 1e-9);
    rows[1].transform = shifted.to_vec();

    // Suppressed set between two occurrence UCSs produces [false, false, true].
    let second_set = constraint_set::expand_constraint_set(
        &occ2_ucs, &occ1_ucs, "", true, &first_set, &mut alloc,
    );
    assert_eq!(second_set.len(), 3);
    assert!(!second_set[0].suppressed);
    assert!(!second_set[1].suppressed);
    assert!(second_set[2].suppressed);

    // Partial solve keeps X = 5.0 while rotating back to identity.
    let (_, partial) = constraint_set::solve_constraint_set_transform(
        &rows,
        &occ2_ucs,
        &occ1_ucs,
        [false, true, true],
    )
    .expect("should solve partial set");
    assert!((partial[3] - 5.0).abs() < 1e-9);
    assert!((partial[0] - 1.0).abs() < 1e-9);
    rows[1].transform = partial.to_vec();

    // Restoring the 3rd Flush aligns X = 0.0 (overlapping LayoutComponent:1).
    let mut restored = second_set[2].clone();
    restored.suppressed = false;
    let aligned =
        solver::solve_occurrence_transform_in_assembly(&rows, &partial, &restored, &movable);
    assert!((aligned[3]).abs() < 1e-9);
    assert!((aligned[0] - 1.0).abs() < 1e-9);
}
