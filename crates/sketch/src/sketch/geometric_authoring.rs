// SPDX-License-Identifier: GPL-2.0-only
use super::{
    CircleContact, LineContactSide, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
    SketchError, dependencies::dimension_parameter, ground_constraint::capture_entity_ground,
};
/// Typed geometric intent; seed-dependent relations capture current owner coordinates.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchGeometricConstraintCreation {
    Relation(PlanarConstraint),
    Fix {
        point: SketchEntityId,
    },
    FixCircle {
        circle: SketchEntityId,
    },
    Ground {
        entity: SketchEntityId,
    },
    LineTangent {
        line: SketchEntityId,
        curve: SketchEntityId,
    },
    CircularTangent {
        curves: [SketchEntityId; 2],
    },
}
impl SketchGeometricConstraintCreation {
    /// Validate that the geometric constraint relation and its operands are valid for `geometry`.
    pub fn validate(&self, geometry: &Sketch2D) -> Result<(), SketchError> {
        if let Self::Relation(relation) = self {
            require_direct_relation(relation)?;
            return geometry.validate_constraint_relation(relation);
        }
        geometry.validate_constraint_relation(&self.seed_validation_relation(geometry)?)
    }
    fn seed_validation_relation(
        &self,
        geometry: &Sketch2D,
    ) -> Result<PlanarConstraint, SketchError> {
        // These temporary records validate ownership only; append selects and retains the real seed branch.
        Ok(match self {
            Self::Relation(relation) => relation.clone(),
            Self::Ground { entity } => capture_entity_ground(geometry, *entity)?,
            Self::Fix { point } => capture_fix_point(geometry, *point)?,
            Self::FixCircle { circle } => capture_fix_circle(geometry, *circle)?,
            Self::LineTangent { line, curve } => PlanarConstraint::LineTangent {
                line: *line,
                curve: *curve,
                side: LineContactSide::Left,
            },
            Self::CircularTangent { curves } => PlanarConstraint::CircularTangent {
                curves: *curves,
                contact: CircleContact::External,
            },
        })
    }

    /// Append the geometric constraint with identity `id` into `geometry`.
    pub fn append(
        &self,
        geometry: &mut Sketch2D,
        id: SketchConstraintId,
    ) -> Result<(), SketchError> {
        match self {
            Self::Relation(relation) => geometry.add_constraint(id, relation.clone()),
            Self::Ground { entity } => {
                geometry.add_constraint(id, capture_entity_ground(geometry, *entity)?)
            }
            Self::Fix { point } => {
                geometry.add_constraint(id, capture_fix_point(geometry, *point)?)
            }
            Self::FixCircle { circle } => {
                geometry.add_constraint(id, capture_fix_circle(geometry, *circle)?)
            }
            Self::LineTangent { line, curve } => geometry.add_line_tangent(id, *line, *curve),
            Self::CircularTangent { curves } => geometry.add_circular_tangent(id, *curves),
        }
    }
}

fn capture_fix_point(
    geometry: &Sketch2D,
    point: SketchEntityId,
) -> Result<PlanarConstraint, SketchError> {
    let position = geometry.point(point)?.position;
    Ok(PlanarConstraint::Fix { point, position })
}

fn capture_fix_circle(
    geometry: &Sketch2D,
    circle: SketchEntityId,
) -> Result<PlanarConstraint, SketchError> {
    let shape = geometry.circle(circle)?;
    let center = geometry.point(shape.center)?.position;
    Ok(PlanarConstraint::FixCircle {
        circle,
        center,
        radius: shape.radius,
    })
}
fn require_direct_relation(relation: &PlanarConstraint) -> Result<(), SketchError> {
    if dimension_parameter(relation).is_some()
        || matches!(
            relation,
            PlanarConstraint::Fix { .. }
                | PlanarConstraint::FixCircle { .. }
                | PlanarConstraint::Ground { .. }
                | PlanarConstraint::LineTangent { .. }
                | PlanarConstraint::CircularTangent { .. }
        )
    {
        return Err(SketchError::Definition(format!(
            "geometric creation {relation:?}: expected a seed-independent geometric relation; fix, ground, and tangent require typed current-seed inputs"
        )));
    }
    Ok(())
}
