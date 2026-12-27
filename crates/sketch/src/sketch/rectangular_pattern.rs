// SPDX-License-Identifier: GPL-2.0-only
mod boundary;
mod edit;
mod options;
use super::{
    Sketch2D, SketchCopyError, SketchEntityId, SketchError, SketchPatternOffsetTerm, SketchRecipe,
    SketchRectangularPatternLayout,
};
use crate::{identity::RecipeIdError, parameter::ParameterCollection};

pub use options::{SketchRectangularPatternOptions, axis_factor};
use std::collections::BTreeSet;
type PatternOccurrence = ([u32; 2], Vec<SketchPatternOffsetTerm>);

/// Authored settings for a rectangular pattern; directions contain their sign.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRectangularPatternDefinition {
    pub seed: Vec<SketchEntityId>,
    pub counts: [u32; 2],
    pub directions: [[f64; 2]; 2],
    pub spacing: [u64; 2],
    pub fitted: bool,
    pub suppressed: BTreeSet<[u32; 2]>,
    #[serde(
        default,
        skip_serializing_if = "SketchRectangularPatternOptions::is_default"
    )]
    pub options: SketchRectangularPatternOptions,
}
/// One occurrence retains its index and selected copied entities.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRectangularPatternMember {
    pub index: [u32; 2],
    pub entities: Vec<SketchEntityId>,
}
/// A stable owner for an associative rectangular pattern and its members.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRectangularPattern {
    pub id: SketchEntityId,
    pub definition: SketchRectangularPatternDefinition,
    pub members: Vec<SketchRectangularPatternMember>,
}
impl SketchRectangularPatternDefinition {
    fn validate_parameters(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<(), SketchError> {
        let member = *self.seed.first().ok_or_else(|| {
            SketchError::Definition(
                "rectangular pattern seed []: expected at least one entity".into(),
            )
        })?;
        let offset = self.zero_offset(member);
        super::pattern_offset::validate_terms(&offset.terms)?;
        super::pattern_offset::resolve_offset(&offset, parameters)?;
        Ok(())
    }
    fn zero_offset(&self, member: SketchEntityId) -> super::SketchPatternOffset {
        let terms = self
            .spacing
            .into_iter()
            .map(|parameter| SketchPatternOffsetTerm {
                parameter,
                coefficient: [0.0; 2],
            })
            .collect();
        super::SketchPatternOffset { member, terms }
    }
    pub(crate) fn layout(&self, preview_fractional: bool) -> SketchRectangularPatternLayout {
        SketchRectangularPatternLayout {
            counts: self.counts,
            vectors: self.directions,
            fitted: self.fitted,
            symmetric: self.options.symmetric,
            suppressed: self.suppressed.clone(),
            boundary_excluded: self.options.boundary_excluded.clone(),
            preview_counts: if preview_fractional {
                self.options.count_values
            } else {
                None
            },
        }
    }
    pub(crate) fn occurrences_with_preview(
        &self,
        preview_fractional: bool,
    ) -> Result<Vec<PatternOccurrence>, SketchError> {
        let occurrences = self.layout(preview_fractional).occurrences()?;
        self.validate_spacing_and_directions()?;
        let preview_counts = preview_fractional
            .then_some(self.options.count_values)
            .flatten();
        Ok(occurrences
            .into_iter()
            .map(|item| {
                (
                    item.index,
                    self.occurrence_terms(item.index, preview_counts),
                )
            })
            .collect())
    }
    fn validate_spacing_and_directions(&self) -> Result<(), SketchError> {
        if self.spacing.contains(&0) {
            return Err(SketchError::Definition(format!(
                "pattern spacing {:?}: expected two nonzero parameter IDs",
                self.spacing
            )));
        }
        for direction in self.directions {
            let length = direction[0].hypot(direction[1]);
            if !length.is_finite() || (length - 1.0).abs() > crate::tolerances::PARAMETRIC_TOL {
                return Err(SketchError::Definition(format!(
                    "pattern direction {direction:?}: expected a finite unit vector"
                )));
            }
        }
        Ok(())
    }
    fn occurrence_terms(
        &self,
        index: [u32; 2],
        preview_counts: Option<[f64; 2]>,
    ) -> Vec<SketchPatternOffsetTerm> {
        (0..2)
            .map(|axis| self.axis_offset_term(index[axis], axis, preview_counts))
            .collect()
    }
    fn axis_offset_term(
        &self,
        index: u32,
        axis: usize,
        preview_counts: Option<[f64; 2]>,
    ) -> SketchPatternOffsetTerm {
        let factor = axis_factor(
            index,
            self.counts[axis],
            self.fitted,
            self.options.symmetric[axis],
            preview_counts.map(|c| c[axis]),
        );
        SketchPatternOffsetTerm {
            parameter: self.spacing[axis],
            coefficient: self.directions[axis].map(|v| v * factor),
        }
    }
    fn occurrences(&self) -> Result<Vec<PatternOccurrence>, SketchError> {
        self.occurrences_with_preview(false)
    }
}
impl Sketch2D {
    /// Create one recorded rectangular pattern atomically; example: `sketch.create_rectangular_pattern(id, definition, parameters, &mut reserve)?;`.
    pub fn create_rectangular_pattern(
        &mut self,
        id: SketchEntityId,
        definition: SketchRectangularPatternDefinition,
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchRectangularPattern, SketchCopyError> {
        self.create_rectangular_pattern_inner(id, definition, parameters, reserve, false)
    }
    fn create_rectangular_pattern_inner(
        &mut self,
        id: SketchEntityId,
        definition: SketchRectangularPatternDefinition,
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
        preview_fractional: bool,
    ) -> Result<SketchRectangularPattern, SketchCopyError> {
        let occurrences = self
            .prepare_rectangular_occurrences(id, &definition, parameters, preview_fractional)
            .map_err(SketchCopyError::Sketch)?;
        let (mut candidate, members) =
            self.copy_rectangular_members(&definition.seed, occurrences, parameters, reserve)?;
        let is_preview = preview_fractional && definition.options.count_values.is_some();
        let pattern =
            finalize_rectangular_pattern(&mut candidate, id, definition, members, is_preview)?;
        *self = candidate;
        Ok(pattern)
    }
    fn prepare_rectangular_occurrences(
        &self,
        id: SketchEntityId,
        definition: &SketchRectangularPatternDefinition,
        parameters: &ParameterCollection<u64>,
        preview_fractional: bool,
    ) -> Result<Vec<PatternOccurrence>, SketchError> {
        self.require_new_entity(id)?;
        definition.validate_parameters(parameters)?;
        definition.occurrences_with_preview(preview_fractional)
    }
    fn copy_rectangular_members(
        &self,
        seed: &[SketchEntityId],
        occurrences: Vec<PatternOccurrence>,
        parameters: &ParameterCollection<u64>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(Self, Vec<SketchRectangularPatternMember>), SketchCopyError> {
        let terms: Vec<_> = occurrences.iter().map(|(_, terms)| terms.clone()).collect();
        let mut candidate = self.clone();
        let reports = candidate.copy_parametric_translations(seed, &terms, parameters, reserve)?;
        let members = occurrences
            .into_iter()
            .zip(reports)
            .map(|((index, _), report)| SketchRectangularPatternMember {
                index,
                entities: report.copies,
            })
            .collect();
        Ok((candidate, members))
    }
    /// Inspect recorded patterns in authored order; example: `sketch.rectangular_patterns()`.
    pub fn rectangular_patterns(&self) -> &[SketchRectangularPattern] {
        &self.rectangular_patterns
    }
    pub(super) fn validate_pattern_parameters(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<(), SketchError> {
        self.rectangular_patterns
            .iter()
            .try_for_each(|pattern| pattern.definition.validate_parameters(parameters))
    }
    fn adopt_rectangular_pattern(
        &mut self,
        pattern: SketchRectangularPattern,
    ) -> Result<(), SketchError> {
        self.require_new_entity(pattern.id)?;
        let occurrences = pattern.definition.occurrences()?;
        if pattern.definition.seed.is_empty() || occurrences.len() != pattern.members.len() {
            return Err(pattern.invalid("a nonempty seed and one member per visible occurrence"));
        }
        let mut identities = BTreeSet::new();
        self.register_unique_pattern_entities(&pattern, &pattern.definition.seed, &mut identities)?;
        for (member, (index, terms)) in pattern.members.iter().zip(occurrences) {
            self.adopt_pattern_member(&pattern, member, index, &terms, &mut identities)?;
        }
        self.rectangular_patterns.push(pattern);
        Ok(())
    }
    fn register_unique_pattern_entities(
        &self,
        pattern: &SketchRectangularPattern,
        ids: &[SketchEntityId],
        identities: &mut BTreeSet<SketchEntityId>,
    ) -> Result<(), SketchError> {
        for &id in ids {
            self.entity_kind(id)?;
            if !identities.insert(id) {
                return Err(pattern.invalid("unique seed and member entities"));
            }
        }
        Ok(())
    }
    fn adopt_pattern_member(
        &self,
        pattern: &SketchRectangularPattern,
        member: &SketchRectangularPatternMember,
        index: [u32; 2],
        terms: &[SketchPatternOffsetTerm],
        identities: &mut BTreeSet<SketchEntityId>,
    ) -> Result<(), SketchError> {
        if member.index != index || member.entities.len() != pattern.definition.seed.len() {
            return Err(pattern.invalid("members in grid order with one copy per seed entity"));
        }
        self.register_unique_pattern_entities(pattern, &member.entities, identities)?;
        self.validate_pattern_member(pattern, member, terms)
    }
    fn validate_pattern_member(
        &self,
        pattern: &SketchRectangularPattern,
        member: &SketchRectangularPatternMember,
        terms: &[SketchPatternOffsetTerm],
    ) -> Result<(), SketchError> {
        let shapes = super::entity_geometry::catalogue(self);
        for (&source, &copy) in pattern.definition.seed.iter().zip(&member.entities) {
            self.validate_member_entity(pattern, &shapes, source, copy, terms)?;
        }
        Ok(())
    }
    fn validate_member_entity(
        &self,
        pattern: &SketchRectangularPattern,
        shapes: &std::collections::BTreeMap<
            SketchEntityId,
            super::entity_geometry::OwnedSketchGeometry<'_>,
        >,
        source: SketchEntityId,
        copy: SketchEntityId,
        terms: &[SketchPatternOffsetTerm],
    ) -> Result<(), SketchError> {
        let (original, copied) = (shapes[&source], shapes[&copy]);
        if original.kind() != copied.kind() || original.points().len() != copied.points().len() {
            return Err(pattern
                .invalid("member geometry with the same kind and defining points as its seed"));
        }
        self.validate_member_point_links(pattern, &original.points(), &copied.points(), terms)?;
        self.validate_circle_radius_link(pattern, source, copy)
    }
    fn validate_circle_radius_link(
        &self,
        pattern: &SketchRectangularPattern,
        source: SketchEntityId,
        copy: SketchEntityId,
    ) -> Result<(), SketchError> {
        if self.circle(source).is_ok()
            && !self
                .pattern_radius_links
                .iter()
                .any(|link| link.source == source && link.member == copy)
        {
            return Err(pattern.invalid("a radius link for every copied circle"));
        }
        Ok(())
    }
    fn validate_member_point_links(
        &self,
        pattern: &SketchRectangularPattern,
        source_points: &[SketchEntityId],
        member_points: &[SketchEntityId],
        terms: &[SketchPatternOffsetTerm],
    ) -> Result<(), SketchError> {
        for (&source_point, &member_point) in source_points.iter().zip(member_points) {
            if !self.has_point_link_and_offset(source_point, member_point, terms) {
                return Err(pattern.invalid("point links and offset terms matching each member"));
            }
        }
        Ok(())
    }
    fn has_point_link_and_offset(
        &self,
        source_point: SketchEntityId,
        member_point: SketchEntityId,
        terms: &[SketchPatternOffsetTerm],
    ) -> bool {
        self.pattern_point_links
            .iter()
            .any(|link| link.source == source_point && link.member == member_point)
            && self
                .pattern_offsets
                .iter()
                .any(|offset| offset.member == member_point && offset.terms == terms)
    }
    /// Remove a pattern and its copied geometry atomically, leaving its seed intact.
    /// Example: `sketch.remove_rectangular_pattern(pattern.id)?;`.
    pub fn remove_rectangular_pattern(
        &mut self,
        id: SketchEntityId,
    ) -> Result<super::SketchEntityDeletion, SketchError> {
        let index = self.find_rectangular_pattern_index(id)?;
        let mut candidate = self.clone();
        let pattern = candidate.rectangular_patterns.remove(index);
        let members: Vec<_> = pattern
            .members
            .iter()
            .flat_map(|member| member.entities.iter().copied())
            .collect();
        let deleted = candidate.delete_entities(&members)?;
        *self = candidate;
        Ok(deleted)
    }
    fn find_rectangular_pattern_index(&self, id: SketchEntityId) -> Result<usize, SketchError> {
        self.rectangular_patterns
            .iter()
            .position(|pattern| pattern.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "rectangular pattern {id:?}: expected an existing pattern"
                ))
            })
    }
    pub(super) fn capture_rectangular_patterns(&self, recipe: &mut SketchRecipe) {
        if self.rectangular_patterns.is_empty() {
            return;
        }
        self.capture_point_ownership_metadata(recipe);
        recipe.version = 16;
        recipe.rectangular_patterns = Some(self.rectangular_patterns.clone());
    }
    pub(super) fn restore_rectangular_patterns(
        &mut self,
        recipe: &SketchRecipe,
    ) -> Result<(), SketchError> {
        match (recipe.version, &recipe.rectangular_patterns) {
            (1..=15, None) | (17..=super::SKETCH_RECIPE_VERSION, None) => Ok(()),
            (16..=super::SKETCH_RECIPE_VERSION, Some(patterns)) if !patterns.is_empty() => patterns
                .iter()
                .try_for_each(|pattern| self.adopt_rectangular_pattern(pattern.clone())),
            shape => Err(SketchError::Definition(format!(
                "rectangular pattern recipe {shape:?}: expected no patterns before version 16 or a nonempty pattern list in version 16"
            ))),
        }
    }
}
impl SketchRectangularPattern {
    fn invalid(&self, expected: &str) -> SketchError {
        SketchError::Definition(format!("rectangular pattern {self:?}: expected {expected}"))
    }
}
fn finalize_rectangular_pattern(
    candidate: &mut Sketch2D,
    id: SketchEntityId,
    definition: SketchRectangularPatternDefinition,
    members: Vec<SketchRectangularPatternMember>,
    is_preview: bool,
) -> Result<SketchRectangularPattern, SketchCopyError> {
    let pattern = SketchRectangularPattern {
        id,
        definition,
        members,
    };
    if !is_preview {
        candidate
            .adopt_rectangular_pattern(pattern.clone())
            .map_err(SketchCopyError::Sketch)?;
    }
    Ok(pattern)
}
