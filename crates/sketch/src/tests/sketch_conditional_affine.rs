// SPDX-License-Identifier: GPL-2.0-only
//! Conditional affine rows must derive from the sketch equations.
use crate::tests::model_compat::{
    parameter::ParameterCollection,
    sketch::{
        DEFAULT_AFFINE_DRAG_LIMITS, DistanceMeasure, PlanarConstraint, Sketch2D, SketchAffineError,
        SketchConstraintId, SketchDragDecline, SketchDragOutcome, SketchEntityId,
        SketchIntervalTarget, SketchPoint2D, SketchRelationId,
    },
    units::UnitsOfMeasure,
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_solve::{
    affine_preference::{AffineLimits, AffinePreferenceError},
    nonlinear::SolveOptions,
};

fn horizontal_sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [4., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Horizontal {
                points: [SketchEntityId(1), SketchEntityId(2)],
            },
        )
        .unwrap();
    sketch
}

#[test]
fn shared_interval_equations_supply_a_conditional_best_fit_system() {
    let sketch = horizontal_sketch();
    let parameters = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    let domain = [[-1., 1.], [-1., 1.], [0., 8.], [-4., 4.]];
    let system = sketch
        .conditional_affine_system(&parameters, &domain, &[0., 0., 4., 0.], &[])
        .unwrap();
    assert_eq!(system.coefficients().len(), 3);
    assert_eq!(system.bounds(), domain);
    let result = system
        .certify_optimum(
            &[(2, 6.), (3, 3.)],
            AffineLimits {
                max_order: 16,
                max_bits: 4096,
            },
            || false,
        )
        .unwrap();
    let coordinates = result.coordinates();
    assert_eq!(coordinates[2].bounds(), [6., 6.]);
    assert_eq!(coordinates[3].bounds(), [0., 0.]);
}

#[test]
fn optimum_outside_the_proved_domain_and_cancellation_are_refused() {
    let sketch = horizontal_sketch();
    let parameters = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    let domain = [[-1., 1.], [-1., 1.], [0., 8.], [-4., 4.]];
    let system = sketch
        .conditional_affine_system(&parameters, &domain, &[0., 0., 4., 0.], &[])
        .unwrap();
    let limits = AffineLimits {
        max_order: 16,
        max_bits: 4096,
    };
    assert!(matches!(
        system.certify_optimum(&[(2, 20.)], limits, || false),
        Err(SketchAffineError::OutsideDomain { .. })
    ));
    assert!(matches!(
        system.certify_optimum(&[(2, 6.)], limits, || true),
        Err(SketchAffineError::Solve(AffinePreferenceError::Cancelled))
    ));
}

#[test]
fn anchor_outside_the_domain_is_refused() {
    let sketch = horizontal_sketch();
    let parameters = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    let domain = [[-1., 1.], [-1., 1.], [0., 3.], [-4., 4.]];
    assert!(matches!(
        sketch.conditional_affine_system(&parameters, &domain, &[0., 0., 4., 0.], &[]),
        Err(SketchAffineError::Input(_))
    ));
}

#[test]
fn unsupported_nonlinear_relation_is_not_treated_as_affine() {
    let mut sketch = horizontal_sketch();
    sketch.add_point(SketchEntityId(3), [2., 1.]).unwrap();
    sketch
        .add_line(SketchEntityId(4), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(3),
            PlanarConstraint::PointOnLine {
                point: SketchEntityId(3),
                line: SketchEntityId(4),
            },
        )
        .unwrap();
    let parameters = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    let domain = [
        [-1., 1.],
        [-1., 1.],
        [0., 8.],
        [-4., 4.],
        [0., 4.],
        [0., 2.],
    ];
    assert!(matches!(
        sketch.conditional_affine_system(&parameters, &domain, &[0., 0., 4., 0., 2., 1.], &[]),
        Err(SketchAffineError::Interval(_))
    ));
}

fn distance_sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [5., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [0., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Distance {
                points: [SketchEntityId(1), SketchEntityId(2)],
                measure: DistanceMeasure::Horizontal,
                parameter: 1,
            },
        )
        .unwrap();
    sketch
}

#[test]
fn distance_requires_a_fixed_target_and_a_known_sign() {
    let sketch = distance_sketch();
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters
        .insert_expression(1, "width", USER_PARAM, "50 mm")
        .unwrap();
    let target = |bounds| SketchIntervalTarget {
        relation: SketchRelationId::Authored(SketchConstraintId(1)),
        parameter: 1,
        bounds,
    };
    let anchor = [5., 0., 0., 0.];
    let positive = [[4., 6.], [0., 0.], [0., 0.], [0., 0.]];
    sketch
        .conditional_affine_system(&parameters, &positive, &anchor, &[target([5., 5.])])
        .unwrap();
    assert!(matches!(
        sketch.conditional_affine_system(&parameters, &positive, &anchor, &[target([4.9, 5.1])]),
        Err(SketchAffineError::Indeterminate { .. })
    ));
    let crossing = [[-1., 6.], [0., 0.], [0., 0.], [0., 0.]];
    assert!(matches!(
        sketch.conditional_affine_system(&parameters, &crossing, &anchor, &[target([5., 5.])]),
        Err(SketchAffineError::Interval(_))
    ));
}

#[test]
fn inexact_anchor_residual_is_not_assumed_exact() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [1., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0.1, 0.],
            },
        )
        .unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    assert!(matches!(
        sketch.conditional_affine_system(&parameters, &[[0., 2.], [0., 0.]], &[1., 0.], &[]),
        Err(SketchAffineError::Indeterminate { .. })
    ));
}

#[test]
fn fixed_horizontal_line_dragged_diagonally_slides_to_certified_best_fit() {
    let sketch = horizontal_sketch();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [6., 3.],
    };
    let outcome = sketch
        .certify_point_drag(
            &parameters,
            &[],
            &[target],
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    let SketchDragOutcome::Certified(certified) = outcome else {
        panic!("expected certified horizontal drag, got {outcome:?}");
    };
    assert_eq!(
        certified
            .candidate()
            .point(SketchEntityId(1))
            .unwrap()
            .position,
        [0., 0.]
    );
    assert_eq!(
        certified
            .candidate()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [6., 0.]
    );
    assert_eq!(certified.coordinate_error_upper(), 0.0);
    assert_eq!(certified.residual_upper(), 0.0);
    assert_eq!(certified.sketch_residual_upper(), 0.0);
}

#[test]
fn connected_affine_midpoint_chain_certifies_non_dyadic_rounded_optimum() {
    // p1=(0,0) fixed, p2=(2,0), pm=(1,0) midpoint of line(p1,p2) -> 0.5*x2 - xm = 0.
    // Dragging p2 toward (1, 0) and pm toward (0, 0) yields exact optimum x2 = 4/5 = 0.8, xm = 2/5 = 0.4 (non-dyadic!).
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [2., 0.]).unwrap();
    sketch.add_point(SketchEntityId(3), [1., 0.]).unwrap();
    sketch
        .add_line(SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Midpoint {
                point: SketchEntityId(3),
                line: SketchEntityId(10),
            },
        )
        .unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let targets = [
        SketchPoint2D {
            id: SketchEntityId(2),
            position: [1., 0.],
        },
        SketchPoint2D {
            id: SketchEntityId(3),
            position: [0., 0.],
        },
    ];
    let outcome = sketch
        .certify_point_drag(
            &parameters,
            &[],
            &targets,
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    let SketchDragOutcome::Certified(certified) = outcome else {
        panic!("expected certified non-dyadic midpoint drag, got {outcome:?}");
    };
    assert_eq!(
        certified
            .candidate()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [0.8, 0.0]
    );
    assert_eq!(
        certified
            .candidate()
            .point(SketchEntityId(3))
            .unwrap()
            .position,
        [0.4, 0.0]
    );
    assert!(certified.coordinate_error_upper() > 0.0);
    assert!(certified.coordinate_error_upper() <= SolveOptions::default().relative_tolerance);
    assert!(certified.residual_upper() <= SolveOptions::default().relative_tolerance);
    assert!(certified.sketch_residual_upper() <= SolveOptions::default().relative_tolerance);

    // Tightening tolerance to 0.0 must explicitly decline the non-dyadic rounded solution.
    let zero_tol = SolveOptions {
        relative_tolerance: 0.0,
        ..SolveOptions::default()
    };
    let declined = sketch
        .certify_point_drag(
            &parameters,
            &[],
            &targets,
            zero_tol,
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    assert!(matches!(
        declined,
        SketchDragOutcome::Declined(SketchDragDecline::ToleranceExceeded { .. })
    ));
}

#[test]
fn blocked_projected_anchor_declines_while_connected_free_endpoint_slides() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [4., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Horizontal {
                points: [SketchEntityId(1), SketchEntityId(2)],
            },
        )
        .unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let anchor = SketchPoint2D {
        id: SketchEntityId(1),
        position: [0., 0.],
    };
    // Dragging the projected anchor itself is explicitly blocked.
    let blocked = sketch
        .certify_point_drag(
            &parameters,
            &[anchor],
            &[SketchPoint2D {
                id: SketchEntityId(1),
                position: [2., 3.],
            }],
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    assert!(matches!(
        blocked,
        SketchDragOutcome::Declined(SketchDragDecline::BlockedAnchor {
            point: SketchEntityId(1),
            ..
        })
    ));
    // Dragging the other endpoint slides horizontally while preserving the projected anchor.
    let slid = sketch
        .certify_point_drag(
            &parameters,
            &[anchor],
            &[SketchPoint2D {
                id: SketchEntityId(2),
                position: [7., 5.],
            }],
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    let SketchDragOutcome::Certified(certified) = slid else {
        panic!("expected certified drag with projected anchor, got {slid:?}");
    };
    assert_eq!(
        certified
            .candidate()
            .point(SketchEntityId(1))
            .unwrap()
            .position,
        [0., 0.]
    );
    assert_eq!(
        certified
            .candidate()
            .point(SketchEntityId(2))
            .unwrap()
            .position,
        [7., 0.]
    );
}

#[test]
fn unit_circle_counterexample_and_singular_constraints_explicitly_decline() {
    // Unit circle: center at (0, 0), radius 1, point p2 at (1, 0) constrained PointOnCircle,
    // dragged toward (-1, 0). Nonlinear/uncertified — MUST explicitly decline!
    let mut circle_sketch = Sketch2D::default();
    circle_sketch
        .add_point(SketchEntityId(1), [0., 0.])
        .unwrap();
    circle_sketch
        .add_point(SketchEntityId(2), [1., 0.])
        .unwrap();
    circle_sketch
        .add_circle(SketchEntityId(10), SketchEntityId(1), 1.0)
        .unwrap();
    circle_sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    circle_sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::PointOnCircularCurve {
                point: SketchEntityId(2),
                curve: SketchEntityId(10),
            },
        )
        .unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let circle_outcome = circle_sketch
        .certify_point_drag(
            &parameters,
            &[],
            &[SketchPoint2D {
                id: SketchEntityId(2),
                position: [-1., 0.],
            }],
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    assert!(matches!(
        circle_outcome,
        SketchDragOutcome::Declined(SketchDragDecline::UncertifiedRelation {
            relation: SketchRelationId::Authored(SketchConstraintId(2)),
        })
    ));

    // Inconsistent / conflicting constraints: p1 fixed at two different positions.
    let mut conflicting = Sketch2D::default();
    conflicting.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    conflicting
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    conflicting
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [1., 0.],
            },
        )
        .unwrap();
    let conflict_outcome = conflicting
        .certify_point_drag(
            &parameters,
            &[],
            &[SketchPoint2D {
                id: SketchEntityId(1),
                position: [2., 0.],
            }],
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || false,
        )
        .unwrap();
    assert!(matches!(
        conflict_outcome,
        SketchDragOutcome::Declined(SketchDragDecline::Inconsistent)
    ));
}
