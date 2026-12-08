// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId},
    units::UnitsOfMeasure,
};
#[test]
fn forged_elimination_mapping_and_anchor_values_are_refused() {
    let mut sketch = Sketch2D::default();
    let anchor = SketchPoint2D {
        id: SketchEntityId(1),
        position: [0., 0.],
    };
    sketch.add_point(anchor.id, anchor.position).unwrap();
    sketch.add_point(SketchEntityId(2), [1., 0.]).unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [anchor.id, SketchEntityId(2)],
            },
        )
        .unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let outcome = sketch
        .solve_with_grounded_points(&parameters, &[anchor], Default::default(), || false)
        .unwrap();
    assert!(
        outcome
            .verified_projected_center(&parameters, anchor)
            .is_ok()
    );
    let mut forged = outcome.clone();
    forged.candidate.set_position(anchor.id, [1., 0.]).unwrap();
    assert!(
        forged
            .verified_projected_center(&parameters, anchor)
            .unwrap_err()
            .contains("grounded inputs")
    );
    let mut forged = outcome.clone();
    forged.active_slots[2] = forged.active_slots[3];
    assert!(
        forged
            .verified_projected_center(&parameters, anchor)
            .is_err()
    );
}
