// SPDX-License-Identifier: GPL-2.0-only
//! The record of a sketch pattern (#4430): its settings and its copies. The circular and the
//! rectangular pattern differ only in the places of their copies.

use super::{
    Sketch2D, SketchCopyError, SketchEntityId, SketchError, SketchPatternBoundary,
    SketchSelectionTransform, rotate_point,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// The place of one copy, relative to the seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PatternPlace {
    Turn { center: [f64; 2], radians: f64 },
    Shift([f64; 2]),
}

impl PatternPlace {
    /// Where a point of the seed is in the copy.
    pub(crate) fn copy_of_point(self, point: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Turn { center, radians } => rotate_point(point, center, radians),
            Self::Shift([x, y]) => [point[0] + x, point[1] + y],
        }
    }

    /// Where a point of the copy is in the seed.
    pub(crate) fn to_seed(self, point: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Turn { center, radians } => rotate_point(point, center, -radians),
            Self::Shift([x, y]) => [point[0] - x, point[1] - y],
        }
    }

    fn transform(self) -> SketchSelectionTransform {
        match self {
            Self::Turn { center, radians } => SketchSelectionTransform::Rotate { center, radians },
            Self::Shift(vector) => SketchSelectionTransform::Move(vector),
        }
    }
}

/// The settings of one kind of pattern. `I` is the number of a copy.
pub(crate) trait PatternDefinition<I: Copy + Ord>: Clone {
    /// The name in the messages.
    const NAME: &'static str;
    fn seed(&self) -> &[SketchEntityId];
    fn suppressed(&self) -> &BTreeSet<I>;
    fn boundary(&self) -> Option<&SketchPatternBoundary>;
    fn validate(&self) -> Result<(), SketchError>;
    /// All copies of the grid or of the circle, without the seed.
    fn places(&self) -> Vec<(I, PatternPlace)>;
    fn records(sketch: &Sketch2D) -> &[SketchPattern<Self, I>];
    fn records_mut(sketch: &mut Sketch2D) -> &mut Vec<SketchPattern<Self, I>>;

    /// The copies that the pattern makes, or the ones that it leaves out.
    fn occurrences(&self, sketch: &Sketch2D, skipped: bool) -> Vec<(I, PatternPlace)> {
        let is_skipped = |(index, place): &(I, PatternPlace)| {
            let mut boundary = self.boundary().into_iter();
            self.suppressed().contains(index)
                || boundary.any(|it| !it.includes_occurrence(sketch, self.seed(), *place))
        };
        let places = self.places().into_iter();
        places.filter(|it| is_skipped(it) == skipped).collect()
    }
}

/// One copy of the seed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPatternMember<I> {
    pub index: I,
    pub entities: Vec<SketchEntityId>,
}

/// A stable owner for the settings of a pattern and its copies.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPattern<D, I> {
    pub id: SketchEntityId,
    pub definition: D,
    pub members: Vec<SketchPatternMember<I>>,
}

impl<D, I> SketchPattern<D, I> {
    fn copied(&self) -> Vec<SketchEntityId> {
        copied(&self.members)
    }
}

fn copied<I>(members: &[SketchPatternMember<I>]) -> Vec<SketchEntityId> {
    let entities = members.iter().flat_map(|member| &member.entities);
    entities.copied().collect()
}

impl Sketch2D {
    /// Make the copies and record them as the pattern `id`. The result is the new entities.
    /// Example: `let made = sketch.add_pattern(id, definition, &mut reserve)?;`.
    pub(crate) fn add_pattern<I: Copy + Ord, D: PatternDefinition<I>>(
        &mut self,
        id: SketchEntityId,
        definition: D,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchEntityId>, SketchCopyError> {
        self.require_new_entity(id)
            .map_err(SketchCopyError::Sketch)?;
        let mut candidate = self.clone();
        let members = candidate.make_members(&definition, reserve)?;
        let made = copied(&members);
        D::records_mut(&mut candidate).push(SketchPattern {
            id,
            definition,
            members,
        });
        *self = candidate;
        Ok(made)
    }

    /// Make the copies as independent geometry, without a record.
    /// Example: `let made = sketch.add_pattern_copies(&definition, &mut reserve)?;`.
    pub(crate) fn add_pattern_copies<I: Copy + Ord>(
        &mut self,
        definition: &impl PatternDefinition<I>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchEntityId>, SketchCopyError> {
        let mut candidate = self.clone();
        let members = candidate.make_members(definition, reserve)?;
        *self = candidate;
        Ok(copied(&members))
    }

    /// Replace the copies of the pattern `id`. Without `is_associative`, the record goes away and
    /// the new copies are independent geometry.
    /// Example: `sketch.edit_pattern(id, definition, true, &mut reserve)?;`.
    pub(crate) fn edit_pattern<I: Copy + Ord, D: PatternDefinition<I>>(
        &mut self,
        id: SketchEntityId,
        definition: D,
        is_associative: bool,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchEntityId>, SketchCopyError> {
        let position = self.pattern_position::<I, D>(id)?;
        let mut candidate = self.without_pattern::<I, D>(id)?;
        let made = match is_associative {
            true => candidate.add_pattern(id, definition, reserve)?,
            false => candidate.add_pattern_copies(&definition, reserve)?,
        };
        if is_associative {
            // The browser numbers the patterns in their order.
            D::records_mut(&mut candidate)[position..].rotate_right(1);
        }
        *self = candidate;
        Ok(made)
    }

    /// The sketch before the pattern `id` was made.
    /// Example: `let seeds = sketch.without_pattern::<_, SketchCircularPatternDefinition>(id)?;`.
    pub(crate) fn without_pattern<I: Copy + Ord, D: PatternDefinition<I>>(
        &self,
        id: SketchEntityId,
    ) -> Result<Self, SketchCopyError> {
        let position = self.pattern_position::<I, D>(id)?;
        let mut seeds = self.clone();
        let old = D::records_mut(&mut seeds).remove(position).copied();
        seeds
            .delete_entities(&old)
            .map_err(SketchCopyError::Sketch)?;
        Ok(seeds)
    }

    /// The copies that `definition` makes, alone in a new sketch, or the ones that it leaves out.
    /// Example: `let (copies, ids) = sketch.pattern_copies(&definition, false)?;`.
    pub(crate) fn pattern_copies<I: Copy + Ord>(
        &self,
        definition: &impl PatternDefinition<I>,
        skipped: bool,
    ) -> Result<(Self, Vec<SketchEntityId>), SketchCopyError> {
        definition.validate().map_err(SketchCopyError::Sketch)?;
        let placed = definition.occurrences(self, skipped).into_iter();
        let places: Vec<_> = placed.map(|(_, place)| place.transform()).collect();
        let (mut copies, mut last) = (Self::default(), 0);
        let mut reserve = || {
            last += 1;
            Ok(SketchEntityId(last))
        };
        let made =
            copies.copy_transformed_selections(self, definition.seed(), &places, &mut reserve)?;
        let ids = made.into_iter().flat_map(|report| report.copies).collect();
        Ok((copies, ids))
    }

    /// Take the saved records of a document.
    pub(crate) fn adopt_patterns<I: Copy + Ord, D: PatternDefinition<I>>(
        &mut self,
        patterns: &[SketchPattern<D, I>],
    ) -> Result<(), SketchError>
    where
        SketchPattern<D, I>: Clone,
    {
        for pattern in patterns {
            self.require_new_entity(pattern.id)?;
            pattern.definition.validate()?;
            D::records_mut(self).push(pattern.clone());
        }
        Ok(())
    }

    fn pattern_position<I: Copy + Ord, D: PatternDefinition<I>>(
        &self,
        id: SketchEntityId,
    ) -> Result<usize, SketchCopyError> {
        let position = D::records(self).iter().position(|it| it.id == id);
        position.ok_or_else(|| {
            let message = format!("{} {id:?}: expected an existing pattern", D::NAME);
            SketchCopyError::Sketch(SketchError::Definition(message))
        })
    }

    fn make_members<I: Copy + Ord>(
        &mut self,
        definition: &impl PatternDefinition<I>,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchPatternMember<I>>, SketchCopyError> {
        definition.validate().map_err(SketchCopyError::Sketch)?;
        let seeds = self.clone();
        let placed = definition.occurrences(&seeds, false);
        let places: Vec<_> = placed.iter().map(|(_, place)| place.transform()).collect();
        let copies =
            self.copy_transformed_selections(&seeds, definition.seed(), &places, reserve)?;
        let members = placed.iter().zip(copies);
        let members = members.map(|((index, _), copy)| SketchPatternMember {
            index: *index,
            entities: copy.copies,
        });
        Ok(members.collect())
    }
}
