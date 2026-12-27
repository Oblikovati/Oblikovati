// SPDX-License-Identifier: GPL-2.0-only
//! Authored Rib inputs (open profile web/fin with thickness, direction, draft, and extension).
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId, FeatureReadFootprint, FeatureReadKey,
        fillet::reference_identity,
        work_geometry::{DatumAngle, DatumLength, WorkGeometryEvaluation},
    },
    history::{DocumentSnapshot, ResolvedDocumentSketch},
    sketch::SketchEntityId,
};

/// Orientation of the rib wall relative to its profile sketch plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RibDirection {
    /// Normal to the sketch plane (web extruded normal to the profile plane).
    #[default]
    NormalToSketchPlane,
    /// Parallel to the sketch plane (fin extruded in the sketch plane, thickened normal to it).
    ParallelToSketchPlane,
}

/// Which side of the open profile curve the rib thickness grows on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RibThickenSide {
    #[default]
    Symmetric,
    Side1,
    Side2,
}

/// Which end holds the nominal rib thickness when draft is applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RibThicknessPlane {
    #[default]
    AtTop,
    AtRoot,
}

/// Serialized Rib recipe stored inside the Part feature program (v48).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRibRecipe {
    pub version: u32,
    pub sketch: DocumentSketchId,
    pub profile_curves: Vec<SketchEntityId>,
    pub thickness: DatumLength,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<DatumLength>,
    #[serde(default = "default_true")]
    pub to_next: bool,
    #[serde(default)]
    pub direction: RibDirection,
    #[serde(default)]
    pub flip_direction: bool,
    #[serde(default)]
    pub thicken_side: RibThickenSide,
    #[serde(default = "default_true")]
    pub extend_profile: bool,
    pub draft: DatumAngle,
    #[serde(default)]
    pub thickness_plane: RibThicknessPlane,
    pub target_body: Vec<u8>,
}

fn default_true() -> bool {
    true
}

/// Validated authored Rib definition referencing an open sketch profile and a target solid body.
#[derive(Clone, Debug)]
pub struct SketchRibDefinition {
    recipe: SketchRibRecipe,
    target_feature: FeatureId,
}

/// Resolved Rib inputs ready for certified Martensite evaluation.
#[derive(Debug)]
pub struct ResolvedSketchRib<'a> {
    pub sketch: ResolvedDocumentSketch<'a>,
    pub profile_curves: &'a [SketchEntityId],
    pub thickness: f64,
    pub depth: Option<f64>,
    pub to_next: bool,
    pub direction: RibDirection,
    pub flip_direction: bool,
    pub thicken_side: RibThickenSide,
    pub extend_profile: bool,
    pub draft: f64,
    pub thickness_plane: RibThicknessPlane,
}

impl SketchRibDefinition {
    /// Validate and construct a Rib definition from its versioned recipe.
    pub fn from_recipe(recipe: &SketchRibRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!("rib recipe version {}: expected 1", recipe.version));
        }
        if recipe.profile_curves.is_empty() {
            return Err("rib profile: expected at least one open sketch curve".into());
        }
        validate_rib_sources(recipe)?;
        let (_, target_feature) = reference_identity(&recipe.target_body, 4, "rib target body")?;
        Ok(Self {
            recipe: recipe.clone(),
            target_feature,
        })
    }

    /// Return a clone of the underlying sketch rib recipe.
    pub fn recipe(&self) -> SketchRibRecipe {
        self.recipe.clone()
    }

    /// Return the driving sketch identifier.
    pub fn sketch(&self) -> DocumentSketchId {
        self.recipe.sketch
    }

    /// Return the sketch entity identifiers forming the rib profile.
    pub fn profile_curves(&self) -> &[SketchEntityId] {
        &self.recipe.profile_curves
    }

    /// Return the rib wall thickness.
    pub fn thickness(&self) -> DatumLength {
        self.recipe.thickness
    }

    /// Return the finite rib depth, or `None` when extending to next.
    pub fn depth(&self) -> Option<DatumLength> {
        self.recipe.depth
    }

    /// Return whether the rib extends to the next target-body surface.
    pub fn to_next(&self) -> bool {
        self.recipe.to_next
    }

    /// Return the rib extrusion direction mode (parallel or normal to the sketch plane).
    pub fn direction(&self) -> RibDirection {
        self.recipe.direction
    }

    /// Return whether the rib extrusion direction is flipped.
    pub fn flip_direction(&self) -> bool {
        self.recipe.flip_direction
    }

    /// Return which side of the profile curves is thickened.
    pub fn thicken_side(&self) -> RibThickenSide {
        self.recipe.thicken_side
    }

    /// Return whether open profile ends are automatically extended to the target body.
    pub fn extend_profile(&self) -> bool {
        self.recipe.extend_profile
    }

    /// Return the rib draft angle.
    pub fn draft(&self) -> DatumAngle {
        self.recipe.draft
    }

    /// Return the reference plane where rib thickness is measured.
    pub fn thickness_plane(&self) -> RibThicknessPlane {
        self.recipe.thickness_plane
    }

    /// Return the encoded target body reference and its producing feature identifier.
    pub fn target_body(&self) -> (&[u8], FeatureId) {
        (&self.recipe.target_body, self.target_feature)
    }

    /// Return whether `other` has an identical rib recipe.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.recipe == other.recipe
    }

    /// Return the direct parameter and target-body read footprint for this rib.
    pub fn source_reads(&self) -> FeatureReadFootprint {
        let mut keys = vec![FeatureReadKey::Feature(self.target_feature)];
        if let Some(param) = self.recipe.thickness.parameter() {
            keys.push(FeatureReadKey::Parameter(param));
        }
        if let Some(param) = self.recipe.depth.and_then(DatumLength::parameter) {
            keys.push(FeatureReadKey::Parameter(param));
        }
        if let Some(param) = self.recipe.draft.parameter_id() {
            keys.push(FeatureReadKey::Parameter(param));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Return the combined sketch, parameter, and target-body read footprint for this rib.
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, String> {
        let part = snapshot.to_part_eval_snapshot();
        let snapshot = &part;
        let sketch = snapshot
            .sketches
            .get(self.recipe.sketch)
            .map_err(|cause| format!("rib sketch {:?}: {cause}", self.recipe.sketch))?;
        let mut keys = sketch.read_footprint().keys().clone();
        keys.extend(self.source_reads().keys().iter().copied());
        Ok(FeatureReadFootprint::new(
            keys,
            sketch.read_footprint().has_unattributed_reads(),
        ))
    }

    /// Resolve the sketch and scalar parameters for rib feature replay.
    pub fn resolve_for_replay<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchRib<'a>, String> {
        let sketch = snapshot
            .require_converged_sketch_with_datums(self.recipe.sketch, datums)
            .map_err(|cause| format!("rib sketch {}: {cause}", self.recipe.sketch.0))?;
        let scalars = self.resolve_scalars(&snapshot.parameters)?;
        Ok(build_resolved_rib(sketch, &self.recipe, scalars))
    }

    fn resolve_scalars(
        &self,
        params: &oblikovati_parameters::ParameterCollection<u64>,
    ) -> Result<(f64, Option<f64>, f64), String> {
        let thickness = resolve_rib_positive(self.recipe.thickness, params, "thickness")?;
        let depth = self
            .recipe
            .depth
            .map(|l| resolve_rib_positive(l, params, "depth"))
            .transpose()?;
        let draft = resolve_rib_draft(self.recipe.draft, params)?;
        Ok((thickness, depth, draft))
    }
}

fn validate_rib_sources(recipe: &SketchRibRecipe) -> Result<(), String> {
    recipe
        .thickness
        .validate_source()
        .map_err(|cause| format!("rib thickness: {cause}"))?;
    if let Some(depth) = recipe.depth {
        depth
            .validate_source()
            .map_err(|cause| format!("rib depth: {cause}"))?;
    }
    recipe
        .draft
        .validate_source()
        .map_err(|cause| format!("rib draft: {cause}"))
}

fn build_resolved_rib<'a>(
    sketch: ResolvedDocumentSketch<'a>,
    recipe: &'a SketchRibRecipe,
    (thickness, depth, draft): (f64, Option<f64>, f64),
) -> ResolvedSketchRib<'a> {
    ResolvedSketchRib {
        sketch,
        profile_curves: &recipe.profile_curves,
        thickness,
        depth,
        to_next: recipe.to_next,
        direction: recipe.direction,
        flip_direction: recipe.flip_direction,
        thicken_side: recipe.thicken_side,
        extend_profile: recipe.extend_profile,
        draft,
        thickness_plane: recipe.thickness_plane,
    }
}

fn resolve_rib_positive(
    length: DatumLength,
    params: &oblikovati_parameters::ParameterCollection<u64>,
    label: &str,
) -> Result<f64, String> {
    let value = length
        .resolve(params)
        .map_err(|c| format!("rib {label}: {c}"))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(format!(
            "The expression is out of the expected range: expected positive rib {label}, got {value:?}"
        ));
    }
    Ok(value)
}

fn resolve_rib_draft(
    angle: DatumAngle,
    params: &oblikovati_parameters::ParameterCollection<u64>,
) -> Result<f64, String> {
    let draft = angle
        .resolve(params)
        .map_err(|c| format!("rib draft: {c}"))?;
    if !draft.is_finite() || draft.abs() >= std::f64::consts::FRAC_PI_2 {
        return Err(format!(
            "rib draft {draft:?}: expected finite angle strictly within (-90 deg, 90 deg)"
        ));
    }
    Ok(draft)
}

impl PartialEq for SketchRibDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.same_recipe(other)
    }
}
