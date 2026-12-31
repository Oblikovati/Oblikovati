// SPDX-License-Identifier: GPL-2.0-only
//! Fill regions and the loaded line types of a 2D sketch (sketch recipe versions 22 and 23, #4426,
//! #4430).
use super::{
    DocumentSketchId, DocumentSketches, PlacedSketch, PlacedSketchRecipe, SketchError,
    missing_sketch,
};
use crate::sketch::SketchEntityId;

/// The recipe version that added this content.
const VERSION: u32 = 22;
/// The recipe version that added more than one loaded line type.
const MORE_LINE_TYPES_VERSION: u32 = 23;

/// A hatched or filled region: the closed region around the seed point.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchFillRegion {
    pub id: SketchEntityId,
    /// In sketch centimeters.
    pub seed: [f64; 2],
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub style: String,
}

/// A line type from a `.lin` file. The pattern is in the document, thus the file is not necessary.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCustomLineType {
    pub name: String,
    /// The source file, for information only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file: String,
    /// Lengths of dashes (positive), gaps (negative), and dots (zero).
    pub pattern: Vec<f64>,
}

/// The drafting content of one sketch.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchDrafting {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fill_regions: Vec<SketchFillRegion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// The line type that the sketch got last.
    pub custom_line_type: Option<SketchCustomLineType>,
    /// The line types before it; each name is in the sketch one time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_line_types: Vec<SketchCustomLineType>,
}

impl SketchDrafting {
    pub(super) fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn version(&self) -> Option<u32> {
        if !self.earlier_line_types.is_empty() {
            return Some(MORE_LINE_TYPES_VERSION);
        }
        (!self.is_empty()).then_some(VERSION)
    }

    /// Each loaded line type, the last one first.
    /// Example: `sketch.drafting().line_types().any(|it| it.name == "BORDER")`.
    pub fn line_types(&self) -> impl Iterator<Item = &SketchCustomLineType> {
        self.custom_line_type.iter().chain(&self.earlier_line_types)
    }

    /// Curves keep the pattern of an earlier type. A type with the same name replaces it.
    fn load_line_type(&mut self, line_type: SketchCustomLineType) {
        self.earlier_line_types.extend(self.custom_line_type.take());
        self.earlier_line_types
            .retain(|earlier| earlier.name != line_type.name);
        self.custom_line_type = Some(line_type);
    }

    fn validate(&self) -> Result<(), SketchError> {
        let lengths = self.line_types().flat_map(|line| &line.pattern);
        let seeds = self.fill_regions.iter().flat_map(|region| &region.seed);
        match lengths.chain(seeds).find(|value| !value.is_finite()) {
            Some(value) => Err(SketchError::Definition(format!(
                "sketch line type or fill region value {value}: expected a finite number"
            ))),
            None => Ok(()),
        }
    }
}

impl PlacedSketch {
    /// The fill regions and the loaded line type; example: `sketch.drafting().fill_regions.len()`.
    pub fn drafting(&self) -> &SketchDrafting {
        &self.drafting
    }
}

impl DocumentSketches {
    /// Add a fill region with an entity ID that no other entity has.
    /// Example: `sketches.add_fill_region(sketch, region)?`.
    pub fn add_fill_region(
        &mut self,
        sketch: DocumentSketchId,
        region: SketchFillRegion,
    ) -> Result<(), SketchError> {
        if self.entity_ids().contains(&region.id.0) {
            return Err(SketchError::Definition(format!(
                "sketch fill region entity ID {}: expected a unique entity identity",
                region.id.0
            )));
        }
        self.edit_drafting(sketch, |drafting| drafting.fill_regions.push(region))
    }

    /// Give the sketch a loaded line type, in the place of an earlier one with the same name.
    /// Example: `sketches.set_custom_line_type(sketch, line_type)?`.
    pub fn set_custom_line_type(
        &mut self,
        sketch: DocumentSketchId,
        line_type: SketchCustomLineType,
    ) -> Result<(), SketchError> {
        self.edit_drafting(sketch, |drafting| drafting.load_line_type(line_type))
    }

    fn edit_drafting(
        &mut self,
        sketch: DocumentSketchId,
        edit: impl FnOnce(&mut SketchDrafting),
    ) -> Result<(), SketchError> {
        let placed = self.sketches.iter_mut().find(|placed| placed.id == sketch);
        let placed = placed.ok_or_else(|| missing_sketch(sketch))?;
        let mut candidate = placed.drafting.clone();
        edit(&mut candidate);
        candidate.validate()?;
        placed.drafting = candidate;
        Ok(())
    }

    pub(super) fn restore_drafting(
        &mut self,
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<(), SketchError> {
        require_version(recipe, version)?;
        for region in &recipe.drafting.fill_regions {
            self.add_fill_region(recipe.id, region.clone())?;
        }
        // The last type comes last, thus the sketch gets the same sequence again.
        let types = &recipe.drafting;
        let mut types = types
            .earlier_line_types
            .iter()
            .chain(&types.custom_line_type);
        types.try_for_each(|line_type| self.set_custom_line_type(recipe.id, line_type.clone()))
    }
}

fn require_version(recipe: &PlacedSketchRecipe, version: u32) -> Result<(), SketchError> {
    match recipe.drafting.version() {
        Some(needed) if version < needed => Err(SketchError::Definition(format!(
            "sketch {:?} fill regions or line types in recipe version {version}: expected version {needed}",
            recipe.id
        ))),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "drafting_tests.rs"]
mod tests;
