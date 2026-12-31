// SPDX-License-Identifier: GPL-2.0-only
use super::{Sketch2D, SketchConstraint, SketchEntityId, SketchError, entity_geometry};
use std::collections::{BTreeMap, BTreeSet};
mod retain;
mod selection;
pub use selection::SketchDeletionSelection;
/// Retired identities and complete relations for the document's parameter/history cascade.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchEntityDeletion {
    pub entities: Vec<SketchEntityId>,
    pub constraints: Vec<SketchConstraint>,
}
impl Sketch2D {
    /// Delete a checked selection and its dependent geometry atomically; example: `let retired = sketch.delete_entities(&[parent])?;`.
    pub fn delete_entities(
        &mut self,
        selected: &[SketchEntityId],
    ) -> Result<SketchEntityDeletion, SketchError> {
        if selected.is_empty() {
            return Ok(SketchEntityDeletion::default());
        }
        self.validate_deletion_selection(selected)?;
        let retired = self.deletion_closure(selected)?;
        self.require_pattern_members_survive(&retired)?;
        let (validated, constraints) = self.apply_deletion_candidate(&retired)?;
        let entities = self.retired_entity_ids(&retired);
        *self = validated;
        Ok(SketchEntityDeletion {
            entities,
            constraints,
        })
    }

    fn apply_deletion_candidate(
        &self,
        retired: &BTreeSet<SketchEntityId>,
    ) -> Result<(Self, Vec<SketchConstraint>), SketchError> {
        let mut candidate = self.clone();
        candidate.retain_surviving_geometry(retired);
        candidate.hand_over_offset_reference(retired);
        let mut constraints = candidate.remove_owned_relations(retired)?;
        constraints.extend(candidate.remove_dangling_relations()?);
        let validated = Self::from_recipe(&candidate.recipe())?;
        Ok((validated, constraints))
    }

    fn require_pattern_members_survive(
        &self,
        retired: &BTreeSet<SketchEntityId>,
    ) -> Result<(), SketchError> {
        for p in &self.rectangular_patterns {
            let m = p.members.iter().flat_map(|m| m.entities.iter().copied());
            require_pattern_untouched("owning pattern", p.id, &p.definition.seed, m, retired)?;
        }
        for p in &self.circular_patterns {
            let m = p.members.iter().flat_map(|m| m.entities.iter().copied());
            require_pattern_untouched(
                "owning circular pattern",
                p.id,
                &p.definition.seed,
                m,
                retired,
            )?;
        }
        Ok(())
    }
    fn retired_entity_ids(&self, retired: &BTreeSet<SketchEntityId>) -> Vec<SketchEntityId> {
        self.owned_entity_ids()
            .into_iter()
            .filter(|id| retired.contains(id))
            .collect()
    }
    fn validate_deletion_selection(&self, selected: &[SketchEntityId]) -> Result<(), SketchError> {
        for id in selected {
            self.entity_kind(*id)?;
        }
        for constraint in &self.constraints {
            self.validate_constraint_relation(&constraint.relation)?;
        }
        Ok(())
    }
    fn deletion_closure(
        &self,
        selected: &[SketchEntityId],
    ) -> Result<BTreeSet<SketchEntityId>, SketchError> {
        let edges = self.ownership_dependency_edges();
        let mut retired: BTreeSet<SketchEntityId> = selected.iter().copied().collect();
        self.extend_owned_dependencies(&edges, &mut retired)?;
        let live: BTreeSet<SketchEntityId> = edges
            .iter()
            .filter(|(id, _)| !retired.contains(id))
            .flat_map(|(_, deps)| deps.iter().copied())
            .collect();
        retired.extend(
            self.defining_points
                .iter()
                .filter(|id| !live.contains(id))
                .copied(),
        );
        Ok(retired)
    }

    fn ownership_dependency_edges(&self) -> BTreeMap<SketchEntityId, Vec<SketchEntityId>> {
        let mut edges: BTreeMap<_, _> = entity_geometry::catalogue(self)
            .into_iter()
            .map(|(id, shape)| (id, shape.ownership_dependencies()))
            .collect();
        for handle in self.spline_handles() {
            edges.entry(handle.end()).or_default().push(handle.parent());
        }
        for text in &self.texts {
            let path = text.geometry_path.as_ref().map(|layout| layout.path);
            edges.entry(text.id).or_default().extend(path);
        }
        edges
    }

    fn extend_owned_dependencies(
        &self,
        edges: &BTreeMap<SketchEntityId, Vec<SketchEntityId>>,
        retired: &mut BTreeSet<SketchEntityId>,
    ) -> Result<(), SketchError> {
        loop {
            let previous = retired.len();
            extend_dependent_entities(edges, retired);
            self.retire_broken_owned_relation_owners(retired)?;
            if retired.len() == previous {
                return Ok(());
            }
        }
    }

    fn retire_broken_owned_relation_owners(
        &self,
        retired: &mut BTreeSet<SketchEntityId>,
    ) -> Result<(), SketchError> {
        let mut candidate = self.clone();
        candidate.retain_surviving_geometry(retired);
        for (&constraint, &owner) in &self.owned_relations {
            let relation = self.find_owned_constraint(constraint)?;
            if candidate
                .validate_constraint_relation(&relation.relation)
                .is_err()
            {
                retired.insert(owner);
            }
        }
        Ok(())
    }

    fn find_owned_constraint(
        &self,
        id: super::SketchConstraintId,
    ) -> Result<&SketchConstraint, SketchError> {
        self.constraints
            .iter()
            .find(|row| row.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "owned relation {id:?}: expected an existing relation"
                ))
            })
    }

    pub(super) fn remove_owned_relations(
        &mut self,
        retired: &BTreeSet<SketchEntityId>,
    ) -> Result<Vec<SketchConstraint>, SketchError> {
        let ids: Vec<_> = self
            .owned_relations
            .iter()
            .filter(|(_, owner)| retired.contains(owner))
            .map(|(id, _)| *id)
            .collect();
        let mut removed = Vec::new();
        for id in ids {
            self.owned_relations.remove(&id);
            let dimensional =
                super::dependencies::dimension_parameter(&self.find_owned_constraint(id)?.relation)
                    .is_some();
            removed.push(self.remove_authored_relation(id, dimensional)?);
        }
        Ok(removed)
    }

    pub(super) fn remove_dangling_relations(
        &mut self,
    ) -> Result<Vec<SketchConstraint>, SketchError> {
        let ids = self.dangling_relation_ids();
        let mut removed = Vec::with_capacity(ids.len());
        for (id, dim) in ids {
            self.owned_relations.remove(&id);
            removed.push(self.remove_authored_relation(id, dim)?);
        }
        Ok(removed)
    }

    fn dangling_relation_ids(&self) -> Vec<(super::SketchConstraintId, bool)> {
        // The seed was validated and geometry values did not change. Only missing ownership can invalidate a relation here.
        self.constraints
            .iter()
            .filter(|c| self.validate_constraint_relation(&c.relation).is_err())
            .map(|c| {
                let dim = super::dependencies::dimension_parameter(&c.relation).is_some();
                (c.id, dim)
            })
            .collect()
    }
}

fn require_pattern_untouched(
    kind: &str,
    pattern_id: impl std::fmt::Debug,
    seed: &[SketchEntityId],
    members: impl Iterator<Item = SketchEntityId>,
    retired: &BTreeSet<SketchEntityId>,
) -> Result<(), SketchError> {
    if seed
        .iter()
        .copied()
        .chain(members)
        .any(|id| retired.contains(&id))
    {
        return Err(SketchError::Definition(format!(
            "delete entities {retired:?}: expected the {kind} {pattern_id:?} to be removed first"
        )));
    }
    Ok(())
}
fn extend_dependent_entities(
    edges: &BTreeMap<SketchEntityId, Vec<SketchEntityId>>,
    retired: &mut BTreeSet<SketchEntityId>,
) {
    loop {
        let previous = retired.len();
        let dependents: Vec<_> = edges
            .iter()
            .filter(|(_, deps)| deps.iter().any(|d| retired.contains(d)))
            .map(|(&id, _)| id)
            .collect();
        retired.extend(dependents);
        if retired.len() == previous {
            return;
        }
    }
}
