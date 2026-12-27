// SPDX-License-Identifier: GPL-2.0-only
use super::{PlanarConstraint, Sketch2D, SketchEntityId, SketchError};
use std::collections::BTreeSet;
impl Sketch2D {
    pub(super) fn shared_line_contact(
        &self,
        line: SketchEntityId,
        curve: SketchEntityId,
    ) -> Result<Option<bool>, SketchError> {
        let line_points = self.line(line)?.endpoints;
        if self.ellipse(curve).is_ok() {
            return Ok(None);
        }
        let frame = self.circular_frame(curve)?;
        let Some(endpoints) = frame.endpoints else {
            return Ok(None);
        };
        Ok(self
            .contact_point(&line_points, &endpoints)?
            .map(|touch| touch == line_points[1]))
    }
    pub(super) fn shared_circular_contact(
        &self,
        curves: [SketchEntityId; 2],
    ) -> Result<Option<SketchEntityId>, SketchError> {
        let first = self.circular_frame(curves[0])?.endpoints;
        let second = self.circular_frame(curves[1])?.endpoints;
        let (Some(first), Some(second)) = (first, second) else {
            return Ok(None);
        };
        self.contact_point(&first, &second)
    }
    fn contact_point(
        &self,
        first: &[SketchEntityId; 2],
        second: &[SketchEntityId; 2],
    ) -> Result<Option<SketchEntityId>, SketchError> {
        let mut shared: BTreeSet<_> = first
            .iter()
            .copied()
            .filter(|p| second.contains(p))
            .collect();
        for constraint in self.constraints() {
            shared.extend(coincident_bridge_point(&constraint.relation, first, second));
        }
        if shared.len() > 1 {
            return Err(SketchError::Definition(format!(
                "tangent shared points {shared:?}: expected at most one defining contact identity"
            )));
        }
        Ok(shared.into_iter().next())
    }
    pub(super) fn validate_contact_ownership(
        &self,
        relation: &PlanarConstraint,
    ) -> Result<(), SketchError> {
        match relation {
            PlanarConstraint::LineTangent { line, curve, .. } => {
                self.shared_line_contact(*line, *curve)?;
            }
            PlanarConstraint::TangentDistance {
                line,
                curve,
                contact,
                ..
            } => {
                self.validate_tangent_distance_contact(*line, *curve, *contact)?;
            }
            PlanarConstraint::CircularTangent { curves, .. } => {
                self.shared_circular_contact(*curves)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn validate_tangent_distance_contact(
        &self,
        line: SketchEntityId,
        curve: SketchEntityId,
        contact: super::TangentDistanceContact,
    ) -> Result<(), SketchError> {
        let shared = self.shared_line_contact(line, curve)?.is_some();
        if shared != contact.lean.is_some() {
            return Err(SketchError::Definition(format!(
                "tangent-distance contact {contact:?}, shared endpoint {shared}: expected a lean exactly when a contact identity is shared"
            )));
        }
        Ok(())
    }
}

fn coincident_bridge_point(
    relation: &PlanarConstraint,
    first: &[SketchEntityId; 2],
    second: &[SketchEntityId; 2],
) -> Option<SketchEntityId> {
    let PlanarConstraint::Coincident { points: [a, b] } = *relation else {
        return None;
    };
    if first.contains(&a) && !second.contains(&a) && second.contains(&b) && !first.contains(&b) {
        Some(a)
    } else if first.contains(&b)
        && !second.contains(&b)
        && second.contains(&a)
        && !first.contains(&a)
    {
        Some(b)
    } else {
        None
    }
}
