// SPDX-License-Identifier: GPL-2.0-only
//! Authored plane, mode, options, and source identities for Part Pattern Mirror (v1/v2, #3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    chamfer_options::ResolvedChamfer,
    draft::ResolvedDraft,
    extrusion_pattern::{ExtrusionPatternOccurrence, validate_sources},
    fillet::reference_identity,
    fillet_options::ResolvedFillet,
    move_body::ResolvedBodyMotion,
    sketch_emboss::ResolvedSketchEmboss,
};
use std::collections::BTreeSet;

fn default_mirror_version() -> u32 {
    1
}
fn is_version_one(version: &u32) -> bool {
    *version == 1
}
fn is_default_mode(mode: &MirrorMode) -> bool {
    *mode == MirrorMode::Features
}
fn is_default_compute(method: &MirrorComputeMethod) -> bool {
    *method == MirrorComputeMethod::Identical
}
fn is_default_solid_op(op: &MirrorSolidOperation) -> bool {
    *op == MirrorSolidOperation::NewSolid
}
fn is_false(value: &bool) -> bool {
    !*value
}

/// Mirror target mode: individual features or an entire solid body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MirrorMode {
    #[default]
    Features,
    Solid,
}

/// Creation / compute method offered for feature mirrors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MirrorComputeMethod {
    Optimized,
    #[default]
    Identical,
    Adjust,
}

impl MirrorComputeMethod {
    /// UI caption for the Creation Method selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Optimized => "Optimized",
            Self::Identical => "Identical",
            Self::Adjust => "Adjust",
        }
    }
}

/// Solid-body mirror output mode when retaining the original body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MirrorSolidOperation {
    #[default]
    NewSolid,
    Join,
}

/// Built-in origin plane shortcut for a mirror plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MirrorOriginPlane {
    Xy,
    Yz,
    Xz,
}

impl MirrorOriginPlane {
    /// Display name matching the Model Browser Origin folder.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Xy => "XY Plane",
            Self::Yz => "YZ Plane",
            Self::Xz => "XZ Plane",
        }
    }

    /// Analytic plane normal in model space.
    pub const fn normal(self) -> [f64; 3] {
        match self {
            Self::Xy => [0.0, 0.0, 1.0],
            Self::Yz => [1.0, 0.0, 0.0],
            Self::Xz => [0.0, 1.0, 0.0],
        }
    }

    /// Analytic SketchPlane for datum preview rendering.
    pub fn sketch_plane(self) -> crate::sketch::SketchPlane {
        match self {
            Self::Xy => crate::sketch::SketchPlane::xy(),
            Self::Yz => crate::sketch::SketchPlane::yz(),
            Self::Xz => crate::sketch::SketchPlane::xz(),
        }
    }
}

/// Authored mirror plane reference (origin plane, work plane, or custom frame).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MirrorPlaneRef {
    Origin(MirrorOriginPlane),
    WorkPlane(FeatureId),
    Custom { origin: [f64; 3], normal: [f64; 3] },
}

/// Authored feature or solid mirror inputs in model units (v1: Program v27 / Source v22; v2: Program v79 / Source v69).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRecipe {
    #[serde(
        default = "default_mirror_version",
        skip_serializing_if = "is_version_one"
    )]
    pub version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<FeatureId>,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    #[serde(default, skip_serializing_if = "is_default_mode")]
    pub mode: MirrorMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_body: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_target_bodies: Vec<Vec<u8>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub remove_original: bool,
    #[serde(default, skip_serializing_if = "is_default_solid_op")]
    pub solid_operation: MirrorSolidOperation,
    #[serde(default, skip_serializing_if = "is_default_compute")]
    pub compute_method: MirrorComputeMethod,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub included_surfaces: Vec<FeatureId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane_ref: Option<MirrorPlaneRef>,
}

impl MirrorRecipe {
    /// Construct a backward-compatible v1 feature-mirror recipe.
    pub fn v1_features(sources: Vec<FeatureId>, origin: [f64; 3], normal: [f64; 3]) -> Self {
        Self {
            version: 1,
            sources,
            origin,
            normal,
            mode: MirrorMode::Features,
            target_body: None,
            additional_target_bodies: Vec::new(),
            remove_original: false,
            solid_operation: MirrorSolidOperation::NewSolid,
            compute_method: MirrorComputeMethod::Identical,
            included_surfaces: Vec::new(),
            plane_ref: None,
        }
    }

    /// True when any v2-only field is populated.
    pub fn uses_v2_fields(&self) -> bool {
        self.mode != MirrorMode::Features
            || self.target_body.is_some()
            || !self.additional_target_bodies.is_empty()
            || self.remove_original
            || self.solid_operation != MirrorSolidOperation::NewSolid
            || self.compute_method != MirrorComputeMethod::Identical
            || !self.included_surfaces.is_empty()
            || self.plane_ref.is_some()
    }
}

/// Resolved mirror plane coordinates for kernel evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedMirrorPlane {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
}

/// Resolved solid-body mirror inputs for Martensite evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedMirrorSolid {
    pub plane: ResolvedMirrorPlane,
    pub remove_original: bool,
    pub operation: MirrorSolidOperation,
}

/// One resolved non-extrusion feature target for feature mirroring.
#[derive(Debug)]
pub enum ResolvedMirrorFeatureKind<'a> {
    Emboss {
        source: FeatureId,
        emboss: ResolvedSketchEmboss<'a>,
    },
    Chamfer {
        source: FeatureId,
        edges: Vec<Vec<u8>>,
        chamfer: ResolvedChamfer,
    },
    Fillet {
        source: FeatureId,
        edges: Vec<Vec<u8>>,
        fillet: ResolvedFillet,
    },
    Draft {
        source: FeatureId,
        draft: ResolvedDraft,
    },
    Surfacing {
        source: FeatureId,
    },
}

/// Resolved feature-mirror inputs ready for Martensite evaluation.
#[derive(Debug)]
pub struct ResolvedMirrorFeature<'a> {
    pub plane: ResolvedMirrorPlane,
    pub compute_method: MirrorComputeMethod,
    pub target: ResolvedMirrorFeatureKind<'a>,
}

/// A validated mirror definition (feature mode or solid-body mode).
#[derive(Clone, Debug, PartialEq)]
pub struct MirrorDefinition {
    recipe: MirrorRecipe,
    solid_body_sources: Vec<FeatureId>,
}

impl MirrorDefinition {
    /// Admit a validated v1 or v2 mirror recipe.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::feature::{
    ///     FeatureId,
    ///     mirror::{MirrorDefinition, MirrorRecipe},
    /// };
    /// let recipe = MirrorRecipe::v1_features(vec![FeatureId(1)], [0.0; 3], [1.0, 0.0, 0.0]);
    /// let def = MirrorDefinition::new(recipe).unwrap();
    /// assert!(def.target_bodies().is_empty());
    /// ```
    pub fn new(mut recipe: MirrorRecipe) -> Result<Self, String> {
        normalize_mirror_version(&mut recipe)?;
        validate_plane(recipe.origin, recipe.normal)?;
        validate_plane_ref(recipe.plane_ref)?;
        let solid_body_sources = validate_mirror_mode(&recipe)?;
        Ok(Self {
            recipe,
            solid_body_sources,
        })
    }

    /// Inspect authored recipe. Example: `definition.recipe()`.
    pub fn recipe(&self) -> &MirrorRecipe {
        &self.recipe
    }

    /// Mirror mode (individual features vs solid body).
    pub fn mode(&self) -> MirrorMode {
        self.recipe.mode
    }

    /// Primary target solid body reference key in Solid mode.
    pub fn target_body(&self) -> Option<&[u8]> {
        self.recipe.target_body.as_deref()
    }

    /// All target solid body reference keys in Solid mode, primary first (#4351).
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::feature::{
    ///     FeatureId,
    ///     mirror::{MirrorDefinition, MirrorRecipe},
    /// };
    /// let def = MirrorDefinition::new(
    ///     MirrorRecipe::v1_features(vec![FeatureId(1)], [0.0; 3], [1.0, 0.0, 0.0]),
    /// ).unwrap();
    /// assert!(def.target_bodies().is_empty());
    /// ```
    pub fn target_bodies(&self) -> Vec<&[u8]> {
        self.recipe
            .target_body
            .as_deref()
            .into_iter()
            .chain(
                self.recipe
                    .additional_target_bodies
                    .iter()
                    .map(Vec::as_slice),
            )
            .collect()
    }

    /// Producer feature of the primary target solid body in Solid mode.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::feature::{
    ///     FeatureId,
    ///     mirror::{MirrorDefinition, MirrorRecipe},
    /// };
    /// let def = MirrorDefinition::new(
    ///     MirrorRecipe::v1_features(vec![FeatureId(1)], [0.0; 3], [1.0, 0.0, 0.0]),
    /// ).unwrap();
    /// assert_eq!(def.solid_body_source(), None);
    /// ```
    pub fn solid_body_source(&self) -> Option<FeatureId> {
        self.solid_body_sources.first().copied()
    }

    /// Producer features for every target solid body in Solid mode (#4351).
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::feature::{
    ///     FeatureId,
    ///     mirror::{MirrorDefinition, MirrorRecipe},
    /// };
    /// let def = MirrorDefinition::new(
    ///     MirrorRecipe::v1_features(vec![FeatureId(1)], [0.0; 3], [1.0, 0.0, 0.0]),
    /// ).unwrap();
    /// assert!(def.solid_body_sources().is_empty());
    /// ```
    pub fn solid_body_sources(&self) -> &[FeatureId] {
        &self.solid_body_sources
    }

    /// Whether this mirror replaces its target body in-place rather than adding a separate body.
    pub fn replaces_target_body(&self) -> bool {
        match self.recipe.mode {
            MirrorMode::Features => true,
            MirrorMode::Solid => {
                self.recipe.remove_original
                    || self.recipe.solid_operation == MirrorSolidOperation::Join
            }
        }
    }

    /// Compare exact authored inputs. Example: `before.same_recipe(after)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.recipe.version == other.recipe.version
            && self.recipe.mode == other.recipe.mode
            && self.recipe.sources == other.recipe.sources
            && self.recipe.target_body == other.recipe.target_body
            && self.recipe.additional_target_bodies == other.recipe.additional_target_bodies
            && self.recipe.remove_original == other.recipe.remove_original
            && self.recipe.solid_operation == other.recipe.solid_operation
            && self.recipe.compute_method == other.recipe.compute_method
            && self.recipe.included_surfaces == other.recipe.included_surfaces
            && self.recipe.plane_ref == other.recipe.plane_ref
            && self.recipe.origin.map(f64::to_bits) == other.recipe.origin.map(f64::to_bits)
            && self.recipe.normal.map(f64::to_bits) == other.recipe.normal.map(f64::to_bits)
    }

    /// Attribute reads to all source features, target solids, included surfaces, and work plane.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        for source in &self.recipe.sources {
            keys.insert(FeatureReadKey::Feature(*source));
        }
        for &body_source in &self.solid_body_sources {
            keys.insert(FeatureReadKey::Feature(body_source));
        }
        for surface in &self.recipe.included_surfaces {
            keys.insert(FeatureReadKey::Feature(*surface));
        }
        if let Some(MirrorPlaneRef::WorkPlane(plane_id)) = self.recipe.plane_ref {
            keys.insert(FeatureReadKey::Feature(plane_id));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Place one reflected copy of each source tool. Example: `definition.occurrence()`.
    pub fn occurrence(&self) -> ExtrusionPatternOccurrence {
        ExtrusionPatternOccurrence {
            offset: [1, 0],
            motion: ResolvedBodyMotion::Reflection {
                origin: self.recipe.origin,
                normal: self.recipe.normal,
            },
        }
    }
}

fn normalize_mirror_version(recipe: &mut MirrorRecipe) -> Result<(), String> {
    if recipe.version != 1 && recipe.version != 2 {
        return Err(format!(
            "mirror recipe version {}: expected 1 or 2",
            recipe.version
        ));
    }
    if recipe.version == 1 && recipe.uses_v2_fields() {
        recipe.version = 2;
    }
    Ok(())
}

fn validate_plane_ref(plane_ref: Option<MirrorPlaneRef>) -> Result<(), String> {
    if let Some(MirrorPlaneRef::WorkPlane(id)) = plane_ref
        && id == FeatureId(0)
    {
        return Err("mirror work plane FeatureId(0): expected a nonzero work plane".into());
    }
    Ok(())
}

fn validate_mirror_mode(recipe: &MirrorRecipe) -> Result<Vec<FeatureId>, String> {
    match recipe.mode {
        MirrorMode::Features => {
            validate_sources(&recipe.sources)?;
            if recipe.target_body.is_some() || !recipe.additional_target_bodies.is_empty() {
                return Err("feature mirror: unexpected solid target_body".into());
            }
            if !recipe.included_surfaces.is_empty() {
                return Err("feature mirror: included_surfaces requires solid mirror mode".into());
            }
            Ok(Vec::new())
        }
        MirrorMode::Solid => validate_solid_targets(recipe),
    }
}

fn validate_solid_targets(recipe: &MirrorRecipe) -> Result<Vec<FeatureId>, String> {
    let Some(ref primary) = recipe.target_body else {
        return Err("solid mirror: expected a target solid body".into());
    };
    let mut seen = BTreeSet::new();
    let mut sources = Vec::with_capacity(1 + recipe.additional_target_bodies.len());
    for key in std::iter::once(primary).chain(&recipe.additional_target_bodies) {
        if !seen.insert(key.as_slice()) {
            return Err(format!(
                "solid mirror target body {key:?}: expected distinct body keys"
            ));
        }
        let (_, source) = reference_identity(key, 4, "mirror solid body")?;
        sources.push(source);
    }
    validate_optional_surfaces(&recipe.included_surfaces)?;
    Ok(sources)
}

fn validate_plane(origin: [f64; 3], normal: [f64; 3]) -> Result<(), String> {
    if normal == [0.; 3]
        || origin
            .into_iter()
            .chain(normal)
            .any(|value| !value.is_finite())
    {
        return Err(format!(
            "mirror plane origin {origin:?}, normal {normal:?}: expected a finite origin and nonzero finite normal"
        ));
    }
    Ok(())
}

fn validate_optional_surfaces(surfaces: &[FeatureId]) -> Result<(), String> {
    let mut unique = BTreeSet::new();
    for id in surfaces {
        if *id == FeatureId(0) || !unique.insert(*id) {
            return Err(format!(
                "mirror included surfaces {surfaces:?}: expected distinct nonzero surface feature identities"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
