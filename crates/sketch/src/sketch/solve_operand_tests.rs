// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn non_point_operand_is_explicitly_unidentified() {
    let mut sketch = Sketch2D::default();
    sketch
        .add_point(super::super::SketchEntityId(1), [2.0, -3.0])
        .unwrap();
    let operand = residual_operand(&sketch, &[2.0, -3.0, 4.0], &[], 2);
    assert_eq!(operand.point, None);
    assert_eq!(operand.value, 4.0);
    assert!(!operand.externally_grounded);
}
#[test]
fn forged_solve_values_and_point_identity_are_refused() {
    let mut sketch = Sketch2D::default();
    let id = super::super::SketchEntityId(1);
    sketch.add_point(id, [2., 3.]).unwrap();
    sketch
        .add_constraint(
            super::super::SketchConstraintId(1),
            super::super::PlanarConstraint::Fix {
                point: id,
                position: [2., 3.],
            },
        )
        .unwrap();
    let parameters = ParameterCollection::new(crate::units::UnitsOfMeasure::default());
    let outcome = sketch
        .solve(&parameters, SolveOptions::default(), || false)
        .unwrap();
    assert!(outcome.verified_interval_center(&parameters).is_ok());
    let mut forged = outcome.clone();
    forged.numerical.values[0] = 9.;
    assert!(
        forged
            .verified_interval_center(&parameters)
            .unwrap_err()
            .contains("accepted candidate")
    );
    let mut forged = outcome.clone();
    forged.operands[0][0].point = Some((super::super::SketchEntityId(99), 0));
    assert!(
        forged
            .verified_interval_center(&parameters)
            .unwrap_err()
            .contains("unprojected operands")
    );
}
