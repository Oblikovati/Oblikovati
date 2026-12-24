// SPDX-License-Identifier: GPL-2.0-only
//! Fill regions and the loaded line type of a 2D sketch (sketch recipe version 22, #4426).
use super::{
    DocumentSketchId, DocumentSketches, PlacedSketch, PlacedSketchRecipe, SketchError,
    missing_sketch,
};
use crate::sketch::SketchEntityId;

/// The recipe version that added this content.
const VERSION: u32 = 22;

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
    pub custom_line_type: Option<SketchCustomLineType>,
}

impl SketchDrafting {
    pub(super) fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn version(&self) -> Option<u32> {
        (!self.is_empty()).then_some(VERSION)
    }

    fn validate(&self) -> Result<(), SketchError> {
        let lengths = self.custom_line_type.iter().flat_map(|line| &line.pattern);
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

    /// Give the sketch a loaded line type, in the place of an earlier one.
    /// Example: `sketches.set_custom_line_type(sketch, line_type)?`.
    pub fn set_custom_line_type(
        &mut self,
        sketch: DocumentSketchId,
        line_type: SketchCustomLineType,
    ) -> Result<(), SketchError> {
        self.edit_drafting(sketch, |drafting| {
            drafting.custom_line_type = Some(line_type);
        })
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
        if version < VERSION && !recipe.drafting.is_empty() {
            return Err(SketchError::Definition(format!(
                "sketch {:?} fill regions or line type in recipe version {version}: expected version {VERSION}",
                recipe.id
            )));
        }
        for region in &recipe.drafting.fill_regions {
            self.add_fill_region(recipe.id, region.clone())?;
        }
        match &recipe.drafting.custom_line_type {
            Some(line_type) => self.set_custom_line_type(recipe.id, line_type.clone()),
            None => Ok(()),
        }
    }
}
