// SPDX-License-Identifier: GPL-2.0-only
//! Authored sources for a Sweep, with current geometry resolved during replay.
mod boolean;
mod paths;
#[path = "sketch_sweep_resolve.rs"]
mod resolve;
#[path = "sketch_sweep_spatial.rs"]
pub(crate) mod spatial;
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    sketch_prism::{SketchDirectedCurve, SketchPrismSelection, validation::validate_selection},
    thin_feature::{ResolvedThinFeature, ThinFeatureSpec},
    work_geometry::{DatumAngle, DatumLength},
};
use crate::{
    document_sketch::DocumentSketchId,
    history::{DocumentSketchPlacementError, ResolvedDocumentSketch},
    sketch::SketchError,
};
pub use boolean::SweepBooleanRecipe;
use boolean::target_version;
pub use paths::{planar_sweep_paths, resolve_sweep_path_by_index};
use std::{collections::BTreeSet, fmt};

const VERSION: u32 = 1;
const TAPER_VERSION: u32 = 2;
const FIXED_VERSION: u32 = 3;
const TWIST_VERSION: u32 = 4;
const SURFACE_VERSION: u32 = 7;
const THIN_VERSION: u32 = 8;

/// How the source profile is transported along a Sweep path.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SketchSweepOrientation {
    #[default]
    FollowPath,
    Fixed,
}
impl SketchSweepOrientation {
    fn follows_path(&self) -> bool {
        *self == Self::FollowPath
    }
}

/// Persisted profile boundaries and path traversal, independent of browser order.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchSweepRecipe {
    pub version: u32,
    pub profile_sketch: DocumentSketchId,
    pub profile: SketchPrismSelection,
    pub path_sketch: DocumentSketchId,
    pub path: Vec<SketchDirectedCurve>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taper: Option<DatumAngle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twist: Option<DatumAngle>,
    #[serde(default, skip_serializing_if = "SketchSweepOrientation::follows_path")]
    pub orientation: SketchSweepOrientation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_target: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boolean_target: Option<SweepBooleanRecipe>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub surface: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thin_feature: Option<ThinFeatureSpec>,
}

/// A validated Sweep recipe without evaluated or cached geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSweepDefinition(SketchSweepRecipe, Option<FeatureId>);

/// Resolved path source for a Sweep: either a placed 2D sketch or a 3D spatial sketch.
#[derive(Debug)]
pub enum ResolvedSweepPath<'a> {
    Planar(ResolvedDocumentSketch<'a>),
    Spatial(&'a crate::spatial_sketch::SpatialSketch),
}

impl<'a> ResolvedSweepPath<'a> {
    /// Return the owning document sketch identity for either planar or 3D paths.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::ResolvedSweepPath;
    /// # fn id(path: &ResolvedSweepPath<'_>) { let _id = path.sketch_id(); }
    /// ```
    pub fn sketch_id(&self) -> DocumentSketchId {
        match self {
            Self::Planar(resolved) => resolved.sketch.id(),
            Self::Spatial(spatial) => spatial.id(),
        }
    }

    /// Borrow the planar sketch when the sweep path lives in a 2D sketch.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::ResolvedSweepPath;
    /// # fn planar(path: &ResolvedSweepPath<'_>) { let _sk = path.planar(); }
    /// ```
    pub fn planar(&self) -> Option<&ResolvedDocumentSketch<'a>> {
        match self {
            Self::Planar(resolved) => Some(resolved),
            Self::Spatial(_) => None,
        }
    }

    /// Consume the sweep path when it lives in a 2D sketch.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::ResolvedSweepPath;
    /// # fn into_planar(path: ResolvedSweepPath<'_>) { let _sk = path.into_planar(); }
    /// ```
    pub fn into_planar(self) -> Option<ResolvedDocumentSketch<'a>> {
        match self {
            Self::Planar(resolved) => Some(resolved),
            Self::Spatial(_) => None,
        }
    }
}

/// The current, converged geometry of both source sketches.
#[derive(Debug)]
pub struct ResolvedSketchSweep<'a> {
    pub profile: ResolvedDocumentSketch<'a>,
    pub boundary: &'a SketchPrismSelection,
    pub path: ResolvedSweepPath<'a>,
    pub traversal: &'a [SketchDirectedCurve],
    pub taper: f64,
    pub twist: f64,
    pub orientation: SketchSweepOrientation,
    pub surface: bool,
    pub thin_feature: Option<ResolvedThinFeature>,
}

/// Source and placement failures have different remedies when editing a Sweep.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchSweepError {
    Definition(String),
    Sketch {
        owner: DocumentSketchId,
        cause: SketchError,
    },
    Placement {
        owner: DocumentSketchId,
        cause: Box<DocumentSketchPlacementError>,
    },
}

impl fmt::Display for SketchSweepError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Definition(message) => output.write_str(message),
            Self::Sketch { owner, cause } => write!(output, "sweep source {owner:?}: {cause}"),
            Self::Placement { owner, cause } => {
                write!(output, "sweep placement {owner:?}: {cause}")
            }
        }
    }
}

impl std::error::Error for SketchSweepError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Definition(_) => None,
            Self::Sketch { cause, .. } => Some(cause),
            Self::Placement { cause, .. } => Some(cause.as_ref()),
        }
    }
}

impl SketchSweepDefinition {
    /// Store exact profile and path curve identities for a new Sweep feature.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{SketchDirectedCurve, SketchPrismSelection, feature::sketch_sweep::SketchSweepDefinition};
    /// # use oblikovati_sketch::DocumentSketchId;
    /// # fn build(p: DocumentSketchId, b: SketchPrismSelection, path: DocumentSketchId, chain: Vec<SketchDirectedCurve>) {
    /// let _sweep = SketchSweepDefinition::new(p, b, path, chain);
    /// # }
    /// ```
    pub fn new(
        profile_sketch: DocumentSketchId,
        profile: SketchPrismSelection,
        path_sketch: DocumentSketchId,
        path: Vec<SketchDirectedCurve>,
    ) -> Result<Self, SketchSweepError> {
        Self::from_recipe(default_sweep_recipe(
            profile_sketch,
            profile,
            path_sketch,
            path,
        ))
    }

    /// Follow the sweep path with the provided angular taper driver.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_sweep::SketchSweepDefinition, work_geometry::DatumAngle};
    /// # fn taper(sweep: SketchSweepDefinition, angle: DatumAngle) { let _t = sweep.with_taper(angle); }
    /// ```
    pub fn with_taper(self, angle: DatumAngle) -> Result<Self, SketchSweepError> {
        Self::from_recipe(SketchSweepRecipe {
            version: target_version(&self.0, follow_path_version(Some(angle), self.0.twist)),
            taper: Some(angle),
            orientation: SketchSweepOrientation::FollowPath,
            ..self.0
        })
    }

    /// Change the angular twist driver on a Follow Path Sweep.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_sweep::SketchSweepDefinition, work_geometry::DatumAngle};
    /// # fn twist(sweep: SketchSweepDefinition, angle: DatumAngle) { let _t = sweep.with_twist(angle); }
    /// ```
    pub fn with_twist(self, angle: DatumAngle) -> Result<Self, SketchSweepError> {
        if self.0.orientation == SketchSweepOrientation::Fixed {
            return Err(twist_error("Fixed orientation does not take a twist"));
        }
        let twist = (!matches!(angle.source(), DatumLength::Constant(value) if value == 0.))
            .then_some(angle);
        let version = target_version(&self.0, follow_path_version(self.0.taper, twist));
        Self::from_recipe(SketchSweepRecipe {
            version,
            twist,
            ..self.0
        })
    }

    /// Keep the source profile orientation fixed while translating it along the path.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::SketchSweepDefinition;
    /// # fn fixed(sweep: SketchSweepDefinition) -> SketchSweepDefinition { sweep.with_fixed_orientation() }
    /// ```
    pub fn with_fixed_orientation(self) -> Self {
        Self(
            SketchSweepRecipe {
                version: target_version(&self.0, FIXED_VERSION),
                taper: None,
                twist: None,
                orientation: SketchSweepOrientation::Fixed,
                ..self.0
            },
            self.1,
        )
    }

    /// Compare exact persisted sources, including signed-zero angles, during replay planning.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::SketchSweepDefinition;
    /// # fn same(a: &SketchSweepDefinition, b: &SketchSweepDefinition) -> bool { a.same_recipe(b) }
    /// ```
    pub fn same_recipe(&self, other: &Self) -> bool {
        self == other
            && same_angle(self.0.taper, other.0.taper)
            && same_angle(self.0.twist, other.0.twist)
    }

    /// Validate a persisted Sweep recipe before adopting it into a feature graph.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::{SketchSweepDefinition, SketchSweepRecipe};
    /// # fn restore(recipe: SketchSweepRecipe) { let _sweep = SketchSweepDefinition::from_recipe(recipe); }
    /// ```
    pub fn from_recipe(recipe: SketchSweepRecipe) -> Result<Self, SketchSweepError> {
        let expected = recipe_version(&recipe)?;
        if recipe.version != expected || recipe.profile_sketch.0 == 0 || recipe.path_sketch.0 == 0 {
            return Err(SketchSweepError::Definition(format!(
                "sweep version {}, profile {:?}, path {:?}: expected version {expected} and nonzero sketch IDs",
                recipe.version, recipe.profile_sketch, recipe.path_sketch
            )));
        }
        validate_selection(&recipe.profile)
            .map_err(|cause| SketchSweepError::Definition(format!("sweep profile: {cause}")))?;
        require_path(&recipe.path)?;
        validate_optional_drivers(&recipe)?;
        let source = boolean::target_source(&recipe)?;
        Ok(Self(recipe, source))
    }

    /// Attach or clear thin-feature wall thickness on this Sweep (#4361).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::SketchSweepDefinition;
    /// # fn clear(sweep: SketchSweepDefinition) { let _s = sweep.with_thin_feature(None); }
    /// ```
    pub fn with_thin_feature(
        self,
        thin_feature: Option<ThinFeatureSpec>,
    ) -> Result<Self, SketchSweepError> {
        let mut recipe = SketchSweepRecipe {
            thin_feature,
            ..self.0
        };
        recipe.version = recipe_version(&recipe)?;
        Self::from_recipe(recipe)
    }

    /// Read the optional thin-feature wall specification (#4361).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::SketchSweepDefinition;
    /// # fn inspect(sweep: &SketchSweepDefinition) { let _t = sweep.thin_feature(); }
    /// ```
    pub fn thin_feature(&self) -> Option<ThinFeatureSpec> {
        self.0.thin_feature
    }

    /// Borrow the versioned persisted Sweep recipe.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::SketchSweepDefinition;
    /// # fn inspect(sweep: &SketchSweepDefinition) { let _r = sweep.recipe(); }
    /// ```
    pub fn recipe(&self) -> &SketchSweepRecipe {
        &self.0
    }

    /// Switch between solid output and open free-surface shell output.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_sweep::SketchSweepDefinition;
    /// # fn surface(sweep: SketchSweepDefinition) -> SketchSweepDefinition { sweep.with_surface_output(true) }
    /// ```
    pub fn with_surface_output(mut self, surface: bool) -> Self {
        self.0.surface = surface;
        self.without_boolean_target()
    }

    /// Replace the bounded profile selection on the source sketch.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{SketchPrismSelection, feature::sketch_sweep::SketchSweepDefinition};
    /// # fn update(sweep: SketchSweepDefinition, profile: SketchPrismSelection) { let _s = sweep.with_profile(profile); }
    /// ```
    pub fn with_profile(self, profile: SketchPrismSelection) -> Result<Self, SketchSweepError> {
        Self::from_recipe(SketchSweepRecipe { profile, ..self.0 })
    }

    pub(super) fn source_reads(&self) -> FeatureReadFootprint {
        let mut keys: BTreeSet<FeatureReadKey> = [self.0.profile_sketch, self.0.path_sketch]
            .into_iter()
            .map(|owner| FeatureReadKey::Sketch(owner.0))
            .chain(
                [self.0.taper, self.0.twist]
                    .into_iter()
                    .flatten()
                    .filter_map(DatumAngle::parameter_id)
                    .map(FeatureReadKey::Parameter),
            )
            .chain(self.1.map(FeatureReadKey::Feature))
            .collect();
        if let Some(thin) = self.0.thin_feature {
            thin.collect_reads(&mut keys);
        }
        FeatureReadFootprint::new(keys, false)
    }
}

fn default_sweep_recipe(
    profile_sketch: DocumentSketchId,
    profile: SketchPrismSelection,
    path_sketch: DocumentSketchId,
    path: Vec<SketchDirectedCurve>,
) -> SketchSweepRecipe {
    SketchSweepRecipe {
        version: VERSION,
        profile_sketch,
        profile,
        path_sketch,
        path,
        taper: None,
        twist: None,
        orientation: SketchSweepOrientation::FollowPath,
        join_target: None,
        boolean_target: None,
        surface: false,
        thin_feature: None,
    }
}

fn validate_optional_thin(
    surface: bool,
    thin: Option<ThinFeatureSpec>,
) -> Result<(), SketchSweepError> {
    let Some(thin) = thin else {
        return Ok(());
    };
    if surface {
        return Err(SketchSweepError::Definition(
            "surface Sweep: expected no thin_feature on a surface output".into(),
        ));
    }
    thin.validate_sources()
        .map_err(|cause| SketchSweepError::Definition(format!("sweep thin: {cause}")))
}

fn validate_optional_drivers(recipe: &SketchSweepRecipe) -> Result<(), SketchSweepError> {
    if let Some(taper) = recipe.taper {
        taper.validate_source().map_err(taper_error)?;
        if let DatumLength::Constant(angle) = taper.source() {
            require_taper_range(angle)?;
        }
    }
    if let Some(twist) = recipe.twist {
        twist.validate_source().map_err(twist_error)?;
    }
    validate_optional_thin(recipe.surface, recipe.thin_feature)
}

fn recipe_version(recipe: &SketchSweepRecipe) -> Result<u32, SketchSweepError> {
    let base = match (recipe.orientation, recipe.taper, recipe.twist) {
        (SketchSweepOrientation::FollowPath, taper, twist) => Ok(follow_path_version(taper, twist)),
        (SketchSweepOrientation::Fixed, None, None) => Ok(FIXED_VERSION),
        (SketchSweepOrientation::Fixed, _, Some(_)) => {
            Err(twist_error("Fixed orientation does not take a twist"))
        }
        (SketchSweepOrientation::Fixed, Some(_), None) => {
            Err(taper_error("Fixed orientation does not take a taper"))
        }
    }?;
    Ok(target_version(recipe, base))
}

fn follow_path_version(taper: Option<DatumAngle>, twist: Option<DatumAngle>) -> u32 {
    match (taper, twist) {
        (_, Some(_)) => TWIST_VERSION,
        (Some(_), None) => TAPER_VERSION,
        (None, None) => VERSION,
    }
}

fn same_angle(first: Option<DatumAngle>, second: Option<DatumAngle>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => first.same_recipe(second),
        _ => first == second,
    }
}

fn twist_error(cause: impl fmt::Display) -> SketchSweepError {
    SketchSweepError::Definition(format!("sweep twist: {cause}"))
}

fn require_taper_range(radians: f64) -> Result<(), SketchSweepError> {
    if radians.abs() >= std::f64::consts::FRAC_PI_2 {
        return Err(taper_error(format!(
            "{} degrees: expected an angle strictly between -90 and 90 degrees",
            radians.to_degrees()
        )));
    }
    Ok(())
}

fn taper_error(cause: impl fmt::Display) -> SketchSweepError {
    SketchSweepError::Definition(format!("sweep taper: {cause}"))
}

fn require_path(path: &[SketchDirectedCurve]) -> Result<(), SketchSweepError> {
    let mut seen = BTreeSet::new();
    if path.is_empty()
        || path
            .iter()
            .any(|member| member.curve.0 == 0 || !seen.insert(member.curve))
    {
        return Err(SketchSweepError::Definition(format!(
            "sweep path {path:?}: expected a nonempty traversal with unique nonzero curve IDs"
        )));
    }
    Ok(())
}
