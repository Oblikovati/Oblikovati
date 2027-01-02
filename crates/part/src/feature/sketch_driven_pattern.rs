// SPDX-License-Identifier: GPL-2.0-only
//! Authored inputs, orientation, base point, and compute method for Part Pattern Sketch Driven Pattern (v82/v72, #3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    extrusion_pattern::{PatternPrismSource, validate_sources},
    fillet::reference_identity,
    sketch_emboss::ResolvedSketchEmboss,
};
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use std::collections::BTreeSet;

fn is_default_orientation(orientation: &SketchDrivenPatternOrientation) -> bool {
    *orientation == SketchDrivenPatternOrientation::Identical
}

fn is_default_compute(method: &SketchDrivenPatternComputeMethod) -> bool {
    *method == SketchDrivenPatternComputeMethod::Identical
}

/// Occurrence orientation mode for a Sketch Driven Pattern.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SketchDrivenPatternOrientation {
    /// Keep each occurrence identically oriented to the seed feature (first orientation).
    #[default]
    Identical,
    /// Orient occurrences relative to a selected reference face (second orientation).
    ReferenceFace,
}

impl SketchDrivenPatternOrientation {
    /// UI caption for the Orientation selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Identical => "Identical",
            Self::ReferenceFace => "Reference Face",
        }
    }
}

/// Creation / compute method offered for Sketch Driven Pattern features.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SketchDrivenPatternComputeMethod {
    Optimized,
    #[default]
    Identical,
    Adjust,
}

impl SketchDrivenPatternComputeMethod {
    /// UI caption for the Creation Method selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Optional explicit base point for shifting patterned occurrences.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SketchDrivenPatternBasePoint {
    /// Named B-rep vertex reference key (kind 3).
    Vertex(Vec<u8>),
    /// Explicit 3D coordinates in model working units (cm).
    Coordinates([f64; 3]),
}

impl SketchDrivenPatternBasePoint {
    /// Compare exact authored bits for dirty checking.
    pub fn same_recipe(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Vertex(a), Self::Vertex(b)) => a == b,
            (Self::Coordinates(a), Self::Coordinates(b)) => {
                a.map(f64::to_bits) == b.map(f64::to_bits)
            }
            _ => false,
        }
    }
}

/// Authored Sketch Driven Pattern recipe (Program v82 / Source v72).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchDrivenPatternRecipe {
    pub sources: Vec<FeatureId>,
    pub point_sketch: DocumentSketchId,
    pub points: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "is_default_orientation")]
    pub orientation: SketchDrivenPatternOrientation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_face: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_point: Option<SketchDrivenPatternBasePoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_body: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "is_default_compute")]
    pub compute_method: SketchDrivenPatternComputeMethod,
}

/// Resolved seed feature kind ready for Martensite B-rep pattern evaluation.
pub enum ResolvedSketchDrivenPatternKind<'a> {
    Emboss {
        source: FeatureId,
        emboss: ResolvedSketchEmboss<'a>,
    },
    Prisms {
        sources: Vec<PatternPrismSource<'a>>,
    },
}

/// Fully resolved Sketch Driven Pattern inputs ready for Martensite evaluation.
pub struct ResolvedSketchDrivenPattern<'a> {
    pub points: Vec<[f64; 3]>,
    pub base_point: Option<[f64; 3]>,
    pub orientation: SketchDrivenPatternOrientation,
    pub compute_method: SketchDrivenPatternComputeMethod,
    pub target: ResolvedSketchDrivenPatternKind<'a>,
}

/// Validated Sketch Driven Pattern feature definition.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchDrivenPatternDefinition {
    recipe: SketchDrivenPatternRecipe,
    reference_face_source: Option<FeatureId>,
    base_point_source: Option<FeatureId>,
    target_body_source: Option<FeatureId>,
}

fn validate_pattern_ref_face(
    orientation: &SketchDrivenPatternOrientation,
    reference_face: Option<&Vec<u8>>,
) -> Result<Option<FeatureId>, String> {
    match (orientation, reference_face) {
        (SketchDrivenPatternOrientation::ReferenceFace, None) => {
            Err("sketch driven pattern reference orientation: expected a reference face".into())
        }
        (_, Some(face_key)) => {
            let (_, source) =
                reference_identity(face_key, 1, "sketch driven pattern reference face")?;
            Ok(Some(source))
        }
        (SketchDrivenPatternOrientation::Identical, None) => Ok(None),
    }
}

fn validate_pattern_base_point(
    base_point: Option<&SketchDrivenPatternBasePoint>,
) -> Result<Option<FeatureId>, String> {
    match base_point {
        Some(SketchDrivenPatternBasePoint::Vertex(key)) => {
            let (_, source) =
                reference_identity(key, 3, "sketch driven pattern base point vertex")?;
            Ok(Some(source))
        }
        Some(SketchDrivenPatternBasePoint::Coordinates(coords)) => {
            if coords.iter().any(|c| !c.is_finite()) {
                return Err(format!(
                    "sketch driven pattern base point {coords:?}: expected finite coordinates"
                ));
            }
            Ok(None)
        }
        None => Ok(None),
    }
}

fn validate_pattern_target_body(target: Option<&Vec<u8>>) -> Result<Option<FeatureId>, String> {
    target
        .map(|k| reference_identity(k, 4, "sketch driven pattern solid body").map(|(_, s)| s))
        .transpose()
}

impl SketchDrivenPatternDefinition {
    /// Admit a validated Sketch Driven Pattern recipe.
    /// Example: `SketchDrivenPatternDefinition::new(recipe)?`.
    pub fn new(recipe: SketchDrivenPatternRecipe) -> Result<Self, String> {
        validate_sources(&recipe.sources)?;
        if recipe.point_sketch == DocumentSketchId(0) {
            return Err(
                "sketch driven pattern point_sketch DocumentSketchId(0): expected a nonzero sketch"
                    .into(),
            );
        }
        validate_point_entities(&recipe.points)?;
        let reference_face_source =
            validate_pattern_ref_face(&recipe.orientation, recipe.reference_face.as_ref())?;
        let base_point_source = validate_pattern_base_point(recipe.base_point.as_ref())?;
        let target_body_source = validate_pattern_target_body(recipe.target_body.as_ref())?;
        Ok(Self {
            recipe,
            reference_face_source,
            base_point_source,
            target_body_source,
        })
    }

    /// Inspect authored recipe. Example: `definition.recipe()`.
    pub fn recipe(&self) -> &SketchDrivenPatternRecipe {
        &self.recipe
    }

    /// Producer feature of the optional reference face.
    pub fn reference_face_source(&self) -> Option<FeatureId> {
        self.reference_face_source
    }

    /// Producer feature of the optional vertex base point.
    pub fn base_point_source(&self) -> Option<FeatureId> {
        self.base_point_source
    }

    /// Producer feature of the optional explicit target solid body.
    pub fn target_body_source(&self) -> Option<FeatureId> {
        self.target_body_source
    }

    /// Compare exact authored inputs. Example: `before.same_recipe(after)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        let same_base = match (&self.recipe.base_point, &other.recipe.base_point) {
            (Some(a), Some(b)) => a.same_recipe(b),
            (None, None) => true,
            _ => false,
        };
        self.recipe.sources == other.recipe.sources
            && self.recipe.point_sketch == other.recipe.point_sketch
            && self.recipe.points == other.recipe.points
            && self.recipe.orientation == other.recipe.orientation
            && self.recipe.reference_face == other.recipe.reference_face
            && same_base
            && self.recipe.target_body == other.recipe.target_body
            && self.recipe.compute_method == other.recipe.compute_method
    }

    /// Attribute reads to source features, point sketch, reference face, base vertex, and body.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        for source in &self.recipe.sources {
            keys.insert(FeatureReadKey::Feature(*source));
        }
        keys.insert(FeatureReadKey::Sketch(self.recipe.point_sketch.0));
        if let Some(source) = self.reference_face_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        if let Some(source) = self.base_point_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        if let Some(source) = self.target_body_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        FeatureReadFootprint::new(keys, false)
    }
}

fn validate_point_entities(points: &[SketchEntityId]) -> Result<(), String> {
    if points.is_empty() {
        return Err("sketch driven pattern points: expected at least one sketch point".into());
    }
    let mut unique = BTreeSet::new();
    for id in points {
        if *id == SketchEntityId(0) || !unique.insert(*id) {
            return Err(format!(
                "sketch driven pattern points {points:?}: expected distinct nonzero sketch point IDs"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "sketch_driven_pattern_tests.rs"]
mod tests;
