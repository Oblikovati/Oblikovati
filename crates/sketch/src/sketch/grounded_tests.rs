// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    sketch::{SketchEntityId, residual::PlanarEquation},
    units::UnitsOfMeasure,
};

#[test]
fn reduced_candidate_shape_is_checked() {
    let layout = GroundedLayout::new(&[1.0, 2.0, 3.0], &BTreeSet::from([0, 1]));
    assert!(
        layout
            .restore(&[])
            .unwrap_err()
            .to_string()
            .contains("expected 1")
    );
    assert_eq!(layout.restore(&[7.0]).unwrap(), [1.0, 2.0, 7.0]);
}
fn residual_fixture() -> GroundedResidual {
    let layout = GroundedLayout::new(&[1.0, 2.0], &BTreeSet::from([0, 1]));
    let original = PreparedConstraint {
        projection: None,
        equation: PlanarEquation::Fix([1.0, 2.0]),
        variables: vec![0, 1],
    };
    GroundedResidual::new(original, &layout)
}
#[test]
fn residual_input_shape_is_checked() {
    let residual = residual_fixture();
    let unexpected = DualNumber::seed(&[5.0]).unwrap();
    assert!(
        residual
            .evaluate(&unexpected)
            .unwrap_err()
            .to_string()
            .contains("expected 0")
    );
}
#[test]
fn constant_only_residual_retains_its_equations() {
    let residual = residual_fixture();
    assert_eq!(
        residual
            .evaluate(&[])
            .unwrap()
            .iter()
            .map(DualNumber::value)
            .collect::<Vec<_>>(),
        [0.0, 0.0]
    );
}
#[test]
fn all_active_source_layout_preserves_existing_value_order() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [2.0, 3.0]).unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let prepared = prepare(&sketch, &parameters, &[]).unwrap();
    assert_eq!(prepared.values, [2.0, 3.0]);
    assert_eq!(prepared.restore(&prepared.values).unwrap(), prepared.values);
}

#[test]
fn coincident_to_projected_anchor_is_bitwise_exact_after_solve() {
    use crate::sketch::{PlanarConstraint, SketchConstraintId};
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [0.4, -0.3]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(1), SketchEntityId(2)],
            },
        )
        .unwrap();
    let anchor = SketchPoint2D {
        id: SketchEntityId(1),
        position: [2., -3.],
    };
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let result = sketch
        .solve_with_grounded_points(&parameters, &[anchor], Default::default(), || false)
        .unwrap();
    assert_eq!(
        result.numerical().termination,
        oblikovati_solve::nonlinear::SolveTermination::Converged
    );
    assert_eq!(result.numerical().structure.degrees_of_freedom, 0);
    assert_eq!(
        result
            .candidate()
            .point(SketchEntityId(2))
            .unwrap()
            .position
            .map(f64::to_bits),
        anchor.position.map(f64::to_bits)
    );
    assert!(result.conflicting_relations().is_empty());
    let rows = result.residual_rows();
    assert_eq!(rows.len(), 2);
    let operands = &rows[0].operands;
    assert_eq!(operands.len(), 4);
    assert_eq!(
        operands.iter().map(|item| item.point).collect::<Vec<_>>(),
        [
            Some((SketchEntityId(1), 0)),
            Some((SketchEntityId(1), 1)),
            Some((SketchEntityId(2), 0)),
            Some((SketchEntityId(2), 1)),
        ]
    );
    assert_eq!(
        operands
            .iter()
            .map(|item| item.externally_grounded)
            .collect::<Vec<_>>(),
        [true, true, false, false]
    );
    assert_eq!(
        operands.iter().map(|item| item.value).collect::<Vec<_>>(),
        [2.0, -3.0, 2.0, -3.0]
    );
    assert_eq!(rows[0].value, operands[0].value - operands[2].value);
    assert_eq!(rows[1].value, operands[1].value - operands[3].value);
    assert_eq!(rows[0].operands, rows[1].operands);
    assert_eq!(rows[0].operand_indices.as_deref(), Some(&[0, 2][..]));
    assert_eq!(rows[1].operand_indices.as_deref(), Some(&[1, 3][..]));
    assert_eq!(rows[0].targets.as_ref().unwrap().len(), 0);
    let (preferred, _) = sketch
        .solve_with_point_preferences(&parameters, &[anchor], &[], Default::default(), || false)
        .unwrap();
    assert_eq!(preferred.residual_rows(), rows);
}

#[test]
fn conflicting_projected_anchors_remain_a_reported_constraint_failure() {
    use crate::sketch::{PlanarConstraint, SketchConstraintId};
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [1., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(1), SketchEntityId(2)],
            },
        )
        .unwrap();
    let anchors = [
        SketchPoint2D {
            id: SketchEntityId(1),
            position: [0., 0.],
        },
        SketchPoint2D {
            id: SketchEntityId(2),
            position: [1., 0.],
        },
    ];
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let result = sketch
        .solve_with_grounded_points(&parameters, &anchors, Default::default(), || false)
        .unwrap();
    assert_ne!(
        result.numerical().termination,
        oblikovati_solve::nonlinear::SolveTermination::Converged
    );
    assert_eq!(result.conflicting_constraints(), [SketchConstraintId(1)]);
    let rows = result.residual_rows();
    assert_eq!([rows[0].value, rows[1].value], [-1.0, 0.0]);
    assert!(
        rows[0]
            .operands
            .iter()
            .all(|operand| operand.externally_grounded)
    );
    assert_eq!(rows[0].operands[0].value - rows[0].operands[2].value, -1.0);
}

/// An arc of radius 1 around the origin, with all its points held. The end is at `end`.
fn held_arc(end: [f64; 2]) -> Sketch2D {
    use crate::sketch::{PlanarConstraint, SketchConstraintId};
    let mut sketch = Sketch2D::default();
    let points = [(1, [0.1, 0.2]), (2, [0.7, 1.0]), (3, end)];
    for (id, position) in points {
        sketch.add_point(SketchEntityId(id), position).unwrap();
    }
    let ends = [SketchEntityId(2), SketchEntityId(3)];
    sketch
        .add_arc(SketchEntityId(4), SketchEntityId(1), ends, true)
        .unwrap();
    for (id, position) in points {
        let point = SketchEntityId(id);
        let fix = PlanarConstraint::Fix { point, position };
        sketch.add_constraint(SketchConstraintId(id), fix).unwrap();
    }
    sketch
}

/// The arc brings its own relation, and it made each sketch with held arcs over-constrained
/// (extrusion-26, #4432).
#[test]
fn an_arc_with_all_points_held_is_well_constrained() {
    use oblikovati_solve::diagnostics::ConstraintStatus;
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let found = held_arc([-0.7, 0.8]).analyze(&parameters, 1e-9).unwrap();
    assert_eq!(found.degrees_of_freedom, 0);
    assert_eq!(found.status, ConstraintStatus::WellConstrained);
}

#[test]
fn held_arc_points_with_two_radii_stay_a_conflict() {
    use oblikovati_solve::diagnostics::ConstraintStatus;
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let found = held_arc([-0.7, 0.9]).analyze(&parameters, 1e-9).unwrap();
    assert_eq!(found.status, ConstraintStatus::OverConstrained);
}

/// A line with fixed ends at `heights`, and a Horizontal relation of this line.
fn held_level_line(heights: [f64; 2]) -> Sketch2D {
    use crate::sketch::{PlanarConstraint, SketchConstraintId};
    let mut sketch = Sketch2D::default();
    let ends = [1, 2].map(SketchEntityId);
    for (point, position) in ends.into_iter().zip([[0.0, heights[0]], [3.0, heights[1]]]) {
        sketch.add_point(point, position).unwrap();
        let fix = PlanarConstraint::Fix { point, position };
        let id = SketchConstraintId(point.0);
        sketch.add_constraint(id, fix).unwrap();
    }
    let line = SketchEntityId(3);
    sketch.add_line(line, ends).unwrap();
    let level = PlanarConstraint::LineHorizontal { line };
    sketch.add_constraint(SketchConstraintId(3), level).unwrap();
    sketch
}

/// Slot-center-point-arc-12: Fix on both ends made each horizontal line over-constrained.
#[test]
fn fixed_ends_do_not_make_a_satisfied_relation_redundant() {
    use oblikovati_solve::diagnostics::ConstraintStatus;
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    for (heights, status) in [
        ([1.0, 1.0], ConstraintStatus::WellConstrained),
        ([1.0, 2.0], ConstraintStatus::OverConstrained),
    ] {
        let found = held_level_line(heights).analyze(&parameters, 1e-9).unwrap();
        assert_eq!(found.status, status, "{heights:?}");
    }
}
