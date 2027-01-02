// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Surface Stitch feature recipe, validation, and resolution (#3918).
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};
use std::collections::BTreeSet;

fn default_maintain_as_surface() -> bool {
    true
}

/// The tolerance of the document for gaps between surfaces, in millimeters. A document has no setting
/// for it.
pub(crate) const DOCUMENT_TOLERANCE_MM: f64 = 0.01; // tol:class-a-g0

/// What a stitch does with its input surfaces before and after the sewing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StitchOptions {
    /// The tolerance is the one of the document.
    pub use_document_tolerance: bool,
    /// Divide each closed surface at its seam.
    pub detach_periodic: bool,
    /// Divide each edge that is a closed curve.
    pub detach_single_curve_edges: bool,
    /// The input bodies stay in the part.
    pub keep_originals: bool,
}

impl StitchOptions {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Persisted Part Surface Stitch recipe (Part program version 74, source version 64).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StitchRecipe {
    pub version: u32,
    /// Selected surface body keys in authored order (at least two distinct surfaces).
    pub surfaces: Vec<Vec<u8>>,
    /// Keep the stitched shell as a surface body even when watertight.
    #[serde(default = "default_maintain_as_surface")]
    pub maintain_as_surface: bool,
    /// Maximum stitching gap tolerance in millimeters (e.g. `0.01`, `0.5`).
    pub maximum_tolerance_mm: f64,
    /// Analyze tab option: colorize free and stitched edge conditions.
    #[serde(default)]
    pub show_edge_conditions: bool,
    /// Analyze tab option: highlight near-tangent stitched boundaries.
    #[serde(default)]
    pub show_near_tangent: bool,
    /// A stitch from an older version has no options.
    #[serde(default, skip_serializing_if = "StitchOptions::is_default")]
    pub options: StitchOptions,
}

/// Validated authored Stitch definition.
#[derive(Clone, Debug, PartialEq)]
pub struct StitchDefinition {
    recipe: StitchRecipe,
    surface_sources: Vec<FeatureId>,
}

/// Resolved Stitch inputs ready for Martensite sewing evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedStitch {
    pub maintain_as_surface: bool,
    /// Maximum stitching tolerance converted to model units (cm).
    pub maximum_tolerance_cm: f64,
    /// Maximum stitching tolerance in millimeters for diagnostics.
    pub maximum_tolerance_mm: f64,
    pub show_edge_conditions: bool,
    pub show_near_tangent: bool,
    pub options: StitchOptions,
}

fn check_one_stitch_surface<'a>(
    surface: &'a [u8],
    expected_doc: &mut Option<oblikovati_foundation::DocumentGuid>,
    seen: &mut BTreeSet<&'a [u8]>,
) -> Result<FeatureId, String> {
    let (doc, source) = reference_identity(surface, 4, "stitch surface")?;
    if let Some(first_doc) = expected_doc.replace(doc)
        && doc != first_doc
    {
        return Err(format!(
            "stitch surface document {doc:?}: expected document {first_doc:?}"
        ));
    }
    if !seen.insert(surface) {
        return Err(format!(
            "stitch surface {surface:?}: expected distinct selected surfaces"
        ));
    }
    Ok(source)
}

fn validate_stitch_surfaces(surfaces: &[Vec<u8>]) -> Result<Vec<FeatureId>, String> {
    if surfaces.len() < 2 {
        return Err(format!(
            "stitch surfaces count {}: expected at least two selected surfaces",
            surfaces.len()
        ));
    }
    let (mut expected_doc, mut seen) = (None, BTreeSet::new());
    surfaces
        .iter()
        .map(|s| check_one_stitch_surface(s, &mut expected_doc, &mut seen))
        .collect()
}

fn require_tolerance(tolerance_mm: f64) -> Result<(), String> {
    match tolerance_mm.is_finite() && tolerance_mm > 0.0 {
        true => Ok(()),
        false => Err(format!(
            "stitch maximum_tolerance_mm {tolerance_mm}: expected a finite positive tolerance in mm"
        )),
    }
}

impl StitchDefinition {
    /// Validate and construct a Stitch definition from its serialized recipe.
    /// Example: `StitchDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(mut recipe: StitchRecipe) -> Result<Self, String> {
        if recipe.options.use_document_tolerance {
            recipe.maximum_tolerance_mm = DOCUMENT_TOLERANCE_MM;
        }
        if recipe.version != 1 {
            return Err(format!(
                "stitch recipe version {}: expected 1",
                recipe.version
            ));
        }
        let surface_sources = validate_stitch_surfaces(&recipe.surfaces)?;
        require_tolerance(recipe.maximum_tolerance_mm)?;
        Ok(Self {
            recipe,
            surface_sources,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> StitchRecipe {
        self.recipe.clone()
    }

    /// Selected surface body keys in authored order; example: `definition.surfaces()`.
    pub fn surfaces(&self) -> &[Vec<u8>] {
        &self.recipe.surfaces
    }

    /// Producer feature IDs of the selected surface bodies; example: `definition.surface_sources()`.
    pub fn surface_sources(&self) -> &[FeatureId] {
        &self.surface_sources
    }

    /// Whether the result must remain a surface body even if closed.
    pub fn maintain_as_surface(&self) -> bool {
        self.recipe.maintain_as_surface
    }

    /// Maximum stitching tolerance in millimeters.
    pub fn maximum_tolerance_mm(&self) -> f64 {
        self.recipe.maximum_tolerance_mm
    }

    /// How the stitch uses its input surfaces; example: `definition.options().keep_originals`.
    pub fn options(&self) -> StitchOptions {
        self.recipe.options
    }

    /// Whether Show Edge Conditions is enabled on the Analyze tab.
    pub fn show_edge_conditions(&self) -> bool {
        self.recipe.show_edge_conditions
    }

    /// Whether Show Near Tangent is enabled on the Analyze tab.
    pub fn show_near_tangent(&self) -> bool {
        self.recipe.show_near_tangent
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let keys: BTreeSet<FeatureReadKey> = self
            .surface_sources
            .iter()
            .copied()
            .map(FeatureReadKey::Feature)
            .collect();
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve authored fields for kernel sewing evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedStitch {
        ResolvedStitch {
            maintain_as_surface: self.recipe.maintain_as_surface,
            maximum_tolerance_cm: self.recipe.maximum_tolerance_mm * 0.1,
            maximum_tolerance_mm: self.recipe.maximum_tolerance_mm,
            show_edge_conditions: self.recipe.show_edge_conditions,
            show_near_tangent: self.recipe.show_near_tangent,
            options: self.recipe.options,
        }
    }
}

#[cfg(test)]
#[path = "stitch_tests.rs"]
mod tests;
