// SPDX-License-Identifier: GPL-2.0-only
use super::{
    Sketch2D, SketchConstraint, SketchConstraintId, SketchError, dependencies::dimension_parameter,
};
impl Sketch2D {
    /// Enumerate geometric relation IDs, including system-owned relations.
    /// Example: `sketch.geometric_relation_ids().collect::<Vec<_>>()`.
    pub fn geometric_relation_ids(&self) -> impl Iterator<Item = SketchConstraintId> + '_ {
        self.constraints
            .iter()
            .filter(|constraint| dimension_parameter(&constraint.relation).is_none())
            .map(|constraint| constraint.id)
    }
    /// Check any geometric relation identity, including system-owned relations.
    /// Example: `sketch.has_geometric_relation(id)` before a display edit.
    pub fn has_geometric_relation(&self, id: SketchConstraintId) -> bool {
        self.geometric_relation_ids()
            .any(|candidate| candidate == id)
    }
    /// Enumerate geometric relations in authored order, independently of dimensional sources.
    /// Example: `sketch.geometric_constraints().map(|constraint| constraint.id)` for API rows.
    pub fn geometric_constraints(&self) -> impl Iterator<Item = &SketchConstraint> {
        self.constraints.iter().filter(|constraint| {
            dimension_parameter(&constraint.relation).is_none()
                && !self.owned_relations.contains_key(&constraint.id)
        })
    }
    /// Resolve an applied relation's geometric index; dimensional IDs and unknown IDs are errors.
    /// Example: `let index = sketch.geometric_constraint_index(created_constraint)?;`.
    /// The index of another relation that has the same kind and the same entities as the
    /// relation `id`.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_sketch::Sketch2D::default().repeated_relation(1).is_none());
    /// ```
    pub fn repeated_relation(&self, id: u64) -> Option<usize> {
        let shape = |constraint: &SketchConstraint| {
            let (kind, mut entities) = super::relation_shape(&constraint.relation)?;
            entities.sort_unstable();
            Some((kind, entities))
        };
        let own = self.geometric_constraints().find(|row| row.id.0 == id);
        let own = own.and_then(shape)?;
        self.geometric_constraints()
            .position(|row| row.id.0 != id && shape(row).as_ref() == Some(&own))
    }
    /// Return the zero-based index of an owned geometric constraint by its identity.
    pub fn geometric_constraint_index(&self, id: SketchConstraintId) -> Result<usize, SketchError> {
        self.geometric_constraints().position(|constraint| constraint.id == id).ok_or_else(|| {
            SketchError::Definition(format!("sketch constraint {id:?}: expected an owned geometric relation for geometric enumeration"))
        })
    }
    /// Delete one owned geometric relation without changing surviving identities or dimensions.
    /// Example: `sketch.remove_geometric_constraint(selected.id)?;` after resolving a wire index.
    pub fn remove_geometric_constraint(
        &mut self,
        id: SketchConstraintId,
    ) -> Result<SketchConstraint, SketchError> {
        if self.owned_relations.contains_key(&id) {
            return Err(SketchError::Definition(format!(
                "structural relation {id:?}: expected deletion through its owner"
            )));
        }
        self.require_corner_connectivity_after_removing(
            &std::collections::BTreeSet::from([id]),
            &[],
        )?;
        self.remove_authored_relation(id, false)
    }
    pub(super) fn remove_authored_relation(
        &mut self,
        id: SketchConstraintId,
        dimensional: bool,
    ) -> Result<SketchConstraint, SketchError> {
        if self.owned_relations.contains_key(&id) {
            return Err(SketchError::Definition(format!(
                "structural relation {id:?}: expected deletion through its owner"
            )));
        }
        let position = self.authored_relation_index(id, dimensional)?;
        self.dimension_text_points.remove(&id);
        self.reference_dimensions.remove(&id);
        self.dimension_drive_limits.remove(&id);
        Ok(self.constraints.remove(position))
    }

    fn authored_relation_index(
        &self,
        id: SketchConstraintId,
        dimensional: bool,
    ) -> Result<usize, SketchError> {
        let kind = if dimensional {
            "dimensional"
        } else {
            "geometric"
        };
        self.constraints
            .iter()
            .position(|c| c.id == id && (dimension_parameter(&c.relation).is_some() == dimensional))
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch constraint {id:?}: expected an owned {kind} relation for deletion"
                ))
            })
    }
}
