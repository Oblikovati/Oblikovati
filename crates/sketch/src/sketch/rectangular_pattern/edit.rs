// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PatternOccurrence, Sketch2D, SketchCopyError, SketchEntityId, SketchError,
    SketchPatternOffsetTerm, SketchRectangularPattern, SketchRectangularPatternDefinition,
    SketchRectangularPatternMember,
};
use crate::{
    identity::RecipeIdError,
    parameter::ParameterCollection,
    sketch::{SketchEntityDeletion, SketchPatternOffset, entity_geometry},
};
use std::collections::{BTreeMap, BTreeSet};

/// Edited pattern and the geometry and constraints removed by the edit.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRectangularPatternEdit {
    pub pattern: SketchRectangularPattern,
    pub deletion: SketchEntityDeletion,
}
impl Sketch2D {
    /// Edit grid settings while preserving identities at retained indices.
    /// Example: `sketch.edit_rectangular_pattern(id, definition, parameters, &mut reserve)?;`.
    pub fn edit_rectangular_pattern(
        &mut self,
        id: SketchEntityId,
        definition: SketchRectangularPatternDefinition,
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchRectangularPatternEdit, SketchCopyError> {
        self.edit_rectangular_pattern_inner(id, definition, parameters, reserve, false)
    }
    fn edit_rectangular_pattern_inner(
        &mut self,
        id: SketchEntityId,
        definition: SketchRectangularPatternDefinition,
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
        preview_fractional: bool,
    ) -> Result<SketchRectangularPatternEdit, SketchCopyError> {
        let (position, old) = self.locate_editable_pattern(id, &definition)?;
        let desired = validate_pattern_occurrences(&definition, parameters, preview_fractional)?;
        let mut candidate = self.clone();
        candidate.rectangular_patterns.remove(position);
        let deletion = candidate
            .remove_obsolete_occurrences(&old, &desired)
            .map_err(SketchCopyError::Sketch)?;
        let members =
            candidate.rebuild_pattern_members(&old, &definition, &desired, parameters, reserve)?;
        let preview = preview_fractional && definition.options.count_values.is_some();
        let pattern = SketchRectangularPattern {
            id,
            definition,
            members,
        };
        if !preview {
            candidate.replace_pattern_record(position, &pattern)?;
        }
        *self = candidate;
        Ok(SketchRectangularPatternEdit { pattern, deletion })
    }

    fn locate_editable_pattern(
        &self,
        id: SketchEntityId,
        definition: &SketchRectangularPatternDefinition,
    ) -> Result<(usize, SketchRectangularPattern), SketchCopyError> {
        let position = self
            .rectangular_patterns
            .iter()
            .position(|pattern| pattern.id == id)
            .ok_or_else(|| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "rectangular pattern {id:?}: expected an existing pattern"
                )))
            })?;
        let old = self.rectangular_patterns[position].clone();
        if old.definition.seed != definition.seed {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "rectangular pattern {id:?} seed {:?}: expected unchanged seed {:?}",
                definition.seed, old.definition.seed
            ))));
        }
        Ok((position, old))
    }

    fn replace_pattern_record(
        &mut self,
        position: usize,
        pattern: &SketchRectangularPattern,
    ) -> Result<(), SketchCopyError> {
        self.adopt_rectangular_pattern(pattern.clone())
            .map_err(SketchCopyError::Sketch)?;
        let added = self.rectangular_patterns.pop().ok_or_else(|| {
            SketchCopyError::Sketch(SketchError::Definition(format!(
                "pattern edit {:?}: expected the validated replacement record",
                pattern.id
            )))
        })?;
        self.rectangular_patterns.insert(position, added);
        Ok(())
    }
    fn remove_obsolete_occurrences(
        &mut self,
        old: &SketchRectangularPattern,
        desired: &[PatternOccurrence],
    ) -> Result<SketchEntityDeletion, SketchError> {
        let retained: BTreeSet<_> = desired.iter().map(|(index, _)| *index).collect();
        let removed: Vec<_> = old
            .members
            .iter()
            .filter(|member| !retained.contains(&member.index))
            .flat_map(|member| member.entities.iter().copied())
            .collect();
        self.delete_entities(&removed)
    }
    fn rebuild_pattern_members(
        &mut self,
        old: &SketchRectangularPattern,
        definition: &SketchRectangularPatternDefinition,
        desired: &[PatternOccurrence],
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchRectangularPatternMember>, SketchCopyError> {
        let retained: BTreeMap<_, _> = old.members.iter().map(|m| (m.index, m)).collect();
        desired
            .iter()
            .map(|(index, terms)| {
                if let Some(member) = retained.get(index) {
                    self.update_member_offsets(&definition.seed, member, terms)
                        .map_err(SketchCopyError::Sketch)?;
                    return Ok((*member).clone());
                }
                self.copy_pattern_occurrence(&definition.seed, *index, terms, parameters, reserve)
            })
            .collect()
    }

    fn copy_pattern_occurrence(
        &mut self,
        seed: &[SketchEntityId],
        index: [u32; 2],
        terms: &[SketchPatternOffsetTerm],
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchRectangularPatternMember, SketchCopyError> {
        let reports = self.copy_parametric_translations(
            seed,
            std::slice::from_ref(&terms.to_vec()),
            parameters,
            reserve,
        )?;
        let report = reports.into_iter().next().ok_or_else(|| {
            SketchCopyError::Sketch(SketchError::Definition(format!(
                "pattern occurrence {index:?}: expected one copy report"
            )))
        })?;
        Ok(SketchRectangularPatternMember {
            index,
            entities: report.copies,
        })
    }

    fn update_member_offsets(
        &mut self,
        seed: &[SketchEntityId],
        member: &SketchRectangularPatternMember,
        terms: &[SketchPatternOffsetTerm],
    ) -> Result<(), SketchError> {
        let shapes = entity_geometry::catalogue(self);
        let points: BTreeSet<_> = seed
            .iter()
            .zip(&member.entities)
            .flat_map(|(src, dst)| shapes[src].points().into_iter().zip(shapes[dst].points()))
            .map(|(_, target)| target)
            .collect();
        for member in points {
            self.set_pattern_offset(SketchPatternOffset {
                member,
                terms: terms.to_vec(),
            })?;
        }
        Ok(())
    }
}

fn validate_pattern_occurrences(
    definition: &SketchRectangularPatternDefinition,
    parameters: &ParameterCollection<u64>,
    preview_fractional: bool,
) -> Result<Vec<PatternOccurrence>, SketchCopyError> {
    definition
        .validate_parameters(parameters)
        .map_err(SketchCopyError::Sketch)?;
    definition
        .occurrences_with_preview(preview_fractional)
        .map_err(SketchCopyError::Sketch)
}
