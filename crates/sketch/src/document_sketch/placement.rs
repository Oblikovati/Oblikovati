// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentSketchId, DocumentSketches, PlacedSketch, PlacedSketchRecipe};
use crate::{
    feature::{FeatureId, FeatureReadFootprint, FeatureReadKey},
    sketch::{Sketch2D, SketchError, SketchPlane},
};
use oblikovati_foundation::{SharedCause, WorkPlaneFaceReference};
use std::{error::Error, fmt};

pub use oblikovati_foundation::WorkPlaneOrigin;

/// Failure resolving a sketch's datum plane or named face support.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchPlaneLookupError {
    Frame(SketchError),
    Unavailable {
        feature: FeatureId,
        expected: &'static str,
    },
    BodyReference(String),
    Other(SharedCause),
}

impl fmt::Display for SketchPlaneLookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(cause) => fmt::Display::fmt(cause, f),
            Self::Unavailable { feature, expected } => {
                write!(f, "{expected} {feature:?}: expected an evaluated datum")
            }
            Self::BodyReference(cause) => f.write_str(cause),
            Self::Other(cause) => fmt::Display::fmt(cause, f),
        }
    }
}

impl Error for SketchPlaneLookupError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Frame(cause) => Some(cause),
            Self::Other(cause) => Some(cause.as_error()),
            Self::Unavailable { .. } | Self::BodyReference(_) => None,
        }
    }
}

/// Project-owned seam for resolving current datum planes and named face frames for sketches.
pub trait SketchPlaneResolver {
    fn resolve_plane(&self, feature: FeatureId) -> Result<SketchPlane, SketchPlaneLookupError>;
    fn resolve_face(
        &self,
        reference: &WorkPlaneFaceReference,
    ) -> Result<SketchPlane, SketchPlaneLookupError> {
        Err(unavailable_face(reference))
    }
}

/// Construct a standardized unavailable named-face error.
pub fn unavailable_face(reference: &WorkPlaneFaceReference) -> SketchPlaneLookupError {
    SketchPlaneLookupError::BodyReference(format!(
        "face key {:?}: expected a current named-face resolver",
        reference.key()
    ))
}

impl DocumentSketches {
    /// Report inputs that can require ordered recompute after a part feature changes.
    /// Example: `sketches.requires_part_dependency_recompute()` before reusing a part result.
    pub fn requires_part_dependency_recompute(&self) -> bool {
        self.sketches.iter().any(|sketch| {
            !matches!(
                sketch.placement,
                SketchPlacement::Fixed(_) | SketchPlacement::OriginPlane(_)
            ) || sketch.orientation.is_some()
                || sketch
                    .frame_edit
                    .as_ref()
                    .is_some_and(|edit| edit.requires_datums())
                || !sketch.point_projections.is_empty()
        })
    }
}

/// Authored wrapped cylindrical sketch support: a stable named face and explicit seam angle (radians).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrappedCylinderPlacement {
    face: WorkPlaneFaceReference,
    seam_angle: f64,
}
impl WrappedCylinderPlacement {
    /// Validate a named cylindrical face and finite seam angle in radians.
    /// Example: `WrappedCylinderPlacement::new(face_ref, 0.0)?`.
    pub fn new(face: WorkPlaneFaceReference, seam_angle: f64) -> Result<Self, SketchError> {
        if !seam_angle.is_finite() {
            return Err(SketchError::Definition(format!(
                "wrapped cylinder seam angle {seam_angle}: expected a finite radian value"
            )));
        }
        Ok(Self { face, seam_angle })
    }
    /// Stable support face reference on the parent cylindrical part body.
    pub fn face(&self) -> &WorkPlaneFaceReference {
        &self.face
    }
    /// Explicit unwrapped seam angle in radians assigned developed arc-length zero.
    pub fn seam_angle(&self) -> f64 {
        self.seam_angle
    }
    pub(super) fn same_recipe(&self, other: &Self) -> bool {
        self.face == other.face && self.seam_angle.to_bits() == other.seam_angle.to_bits()
    }
}

/// Authored placement; a feature reference stores no derived frame.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchPlacement {
    OriginPlane(WorkPlaneOrigin),
    Fixed(SketchPlane),
    WorkPlane(FeatureId),
    Face(WorkPlaneFaceReference),
    WrappedCylinder(WrappedCylinderPlacement),
}
impl SketchPlacement {
    pub(super) fn same_recipe(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::OriginPlane(first), Self::OriginPlane(second)) => first == second,
            (Self::Fixed(first), Self::Fixed(second)) => first.same_recipe(*second),
            (Self::WorkPlane(first), Self::WorkPlane(second)) => first == second,
            (Self::Face(first), Self::Face(second)) => first == second,
            (Self::WrappedCylinder(first), Self::WrappedCylinder(second)) => {
                first.same_recipe(second)
            }
            _ => false,
        }
    }
    pub(super) fn from_recipe(
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<Self, SketchError> {
        if let Some(placement) = Self::decode_recipe_shape(recipe, version)? {
            return Ok(placement);
        }
        Err(invalid_placement_recipe(recipe, version))
    }

    fn decode_recipe_shape(
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<Option<Self>, SketchError> {
        if let Some(fixed) = Self::decode_fixed_or_work_plane(recipe, version)? {
            return Ok(Some(fixed));
        }
        if recipe.plane.is_none()
            && recipe.plane_options.is_none()
            && recipe.plane_feature.is_none()
        {
            return Self::decode_surface_placement(recipe, version);
        }
        Ok(None)
    }

    fn decode_fixed_or_work_plane(
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<Option<Self>, SketchError> {
        if has_surface_placement(recipe) {
            return Ok(None);
        }
        match (recipe.plane, recipe.plane_options, recipe.plane_feature) {
            (Some(f), Some(o), None) => Ok(Some(SketchPlane::from_recipe(f, o).map(Self::Fixed)?)),
            (None, None, Some(f)) if version >= 2 && f.0 != 0 => Ok(Some(Self::WorkPlane(f))),
            _ => Ok(None),
        }
    }

    fn decode_surface_placement(
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<Option<Self>, SketchError> {
        match (
            &recipe.plane_face,
            recipe.plane_origin,
            &recipe.wrapped_cylinder,
        ) {
            (Some(r), None, None) if version >= 12 => Ok(Some(Self::Face(r.clone()))),
            (None, Some(o), None) if version >= 13 => Ok(Some(Self::OriginPlane(o))),
            (None, None, Some(w)) if version >= 21 => {
                let placed = WrappedCylinderPlacement::new(w.face().clone(), w.seam_angle())?;
                Ok(Some(Self::WrappedCylinder(placed)))
            }
            _ => Ok(None),
        }
    }
}
fn has_surface_placement(recipe: &PlacedSketchRecipe) -> bool {
    recipe.plane_face.is_some()
        || recipe.plane_origin.is_some()
        || recipe.wrapped_cylinder.is_some()
}

impl PlacedSketch {
    /// Inspect the authored reference; example: `placed.placement()` for dependency queries.
    pub fn placement(&self) -> SketchPlacement {
        self.placement.clone()
    }
    /// Inspect wrapped cylindrical support when this sketch lives in developed cylinder coordinates.
    pub fn wrapped_cylinder(&self) -> Option<&WrappedCylinderPlacement> {
        match &self.placement {
            SketchPlacement::WrappedCylinder(wrapped) => Some(wrapped),
            _ => None,
        }
    }
    /// True when this sketch is wrapped on a named cylindrical face.
    pub fn is_wrapped_cylinder(&self) -> bool {
        self.wrapped_cylinder().is_some()
    }
    /// Attribute local dimensions and the host feature; example: `placed.read_footprint()` for feature replay.
    pub fn read_footprint(&self) -> FeatureReadFootprint {
        let mut keys: Vec<FeatureReadKey> = self
            .geometry
            .parameter_dependencies()
            .into_iter()
            .map(FeatureReadKey::Parameter)
            .collect();
        keys.extend(self.placement_read_keys());
        keys.extend(
            self.point_projections
                .iter()
                .filter_map(|binding| binding.read_key()),
        );
        FeatureReadFootprint::new(keys, false)
    }
    /// Collect feature read keys referenced by the sketch placement, orientation, and frame edit.
    pub fn placement_read_keys(&self) -> Vec<FeatureReadKey> {
        let mut keys = Vec::new();
        match &self.placement {
            SketchPlacement::WorkPlane(feature) => keys.push(FeatureReadKey::Feature(*feature)),
            SketchPlacement::Face(reference) => {
                keys.push(FeatureReadKey::Feature(reference.source()))
            }
            SketchPlacement::WrappedCylinder(wrapped) => {
                keys.push(FeatureReadKey::Feature(wrapped.face().source()))
            }
            SketchPlacement::Fixed(_) | SketchPlacement::OriginPlane(_) => {}
        }
        if let Some(orientation) = self.orientation {
            keys.extend(orientation.read_keys());
        }
        if let Some(edit) = &self.frame_edit {
            keys.extend(edit.read_keys());
        }
        keys
    }
    /// Resolve with caller-supplied current planes; the caller must verify their source freshness.
    /// Example: `placed.plane(Some(&current_planes))?`.
    pub fn plane(
        &self,
        planes: Option<&dyn SketchPlaneResolver>,
    ) -> Result<SketchPlane, SketchPlaneLookupError> {
        self.plane_with_axes(planes, &super::orientation::UnavailableSketchAxes)
    }
    /// Resolve using optional plane and axis resolvers without exposing internal axis fallbacks.
    pub fn plane_with_optional_axes(
        &self,
        planes: Option<&dyn SketchPlaneResolver>,
        axes: Option<&dyn super::SketchAxisResolver>,
    ) -> Result<SketchPlane, SketchPlaneLookupError> {
        let fallback = super::orientation::UnavailableSketchAxes;
        self.plane_with_axes(planes, axes.unwrap_or(&fallback))
    }

    /// Check whether this sketch's placement or orientation requires evaluated part datums.
    pub fn needs_datum_placement(&self, owned_axes: bool) -> bool {
        let needs_axis = owned_axes
            && self.orientation().is_some_and(|definition| {
                matches!(definition.reference, super::SketchAxisReference::Feature(_))
            });
        needs_axis
            || (owned_axes && self.frame_edit().is_some_and(|edit| edit.requires_datums()))
            || !matches!(
                self.placement(),
                SketchPlacement::Fixed(_) | SketchPlacement::OriginPlane(_)
            )
    }

    /// Resolve using caller-supplied current resolvers; callers must ensure their data is fresh for this sketch.
    /// Example: `placed.plane_with_axes(Some(&planes), &axes)?`.
    pub fn plane_with_axes(
        &self,
        planes: Option<&dyn SketchPlaneResolver>,
        axes: &dyn super::SketchAxisResolver,
    ) -> Result<SketchPlane, SketchPlaneLookupError> {
        let base = self.base_plane(planes)?;
        let frame = super::orientation::orient_current(base, self.orientation, axes)
            .map_err(SketchPlaneLookupError::Frame)?;
        match &self.frame_edit {
            Some(edit) => edit
                .resolve(frame, axes)
                .map_err(SketchPlaneLookupError::Frame),
            None => Ok(frame),
        }
    }
    fn base_plane(
        &self,
        planes: Option<&dyn SketchPlaneResolver>,
    ) -> Result<SketchPlane, SketchPlaneLookupError> {
        match &self.placement {
            SketchPlacement::Fixed(plane) => Ok(*plane),
            SketchPlacement::OriginPlane(origin) => Ok(SketchPlane::from_origin(*origin)),
            SketchPlacement::WorkPlane(id) => resolve_work_plane(planes, *id),
            SketchPlacement::Face(reference) => planes
                .ok_or_else(|| unavailable_face(reference))?
                .resolve_face(reference),
            SketchPlacement::WrappedCylinder(wrapped) => Err(wrapped_cylinder_frame_error(wrapped)),
        }
    }
}
impl DocumentSketches {
    /// Create a sketch attached to a durable face name; example: `sketches.add_on_face(id, "Sketch", face, geometry)?`.
    pub fn add_on_face(
        &mut self,
        id: DocumentSketchId,
        name: &str,
        face: WorkPlaneFaceReference,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        self.insert_placed(id, name, SketchPlacement::Face(face), geometry)
    }
    /// Create a wrapped sketch on a named cylindrical face in developed coordinates.
    /// Example: `sketches.add_on_wrapped_cylinder(id, "Sketch", wrapped, geometry)?`.
    pub fn add_on_wrapped_cylinder(
        &mut self,
        id: DocumentSketchId,
        name: &str,
        wrapped: WrappedCylinderPlacement,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        self.insert_placed(
            id,
            name,
            SketchPlacement::WrappedCylinder(wrapped),
            geometry,
        )
    }
    /// Attach without changing local geometry or retaining a frame; example: `sketches.attach_work_plane(sketch, feature)?`.
    pub fn attach_work_plane(
        &mut self,
        sketch: DocumentSketchId,
        feature: FeatureId,
    ) -> Result<(), SketchError> {
        require_work_plane_id(sketch, feature)?;
        let index = self.index(sketch)?;
        self.sketches[index].placement = SketchPlacement::WorkPlane(feature);
        Ok(())
    }
    /// Create on an origin plane by stable identity; example: `sketches.add_on_origin_plane(id, "Sketch", origin, geometry)?`.
    pub fn add_on_origin_plane(
        &mut self,
        id: DocumentSketchId,
        name: &str,
        origin: WorkPlaneOrigin,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        self.insert_placed(id, name, SketchPlacement::OriginPlane(origin), geometry)
    }
    /// Create directly on an authored reference; example: `sketches.add_on_work_plane(id, "Sketch", feature, geometry)?`.
    pub fn add_on_work_plane(
        &mut self,
        id: DocumentSketchId,
        name: &str,
        feature: FeatureId,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        require_work_plane_id(id, feature)?;
        self.insert_placed(id, name, SketchPlacement::WorkPlane(feature), geometry)
    }
}
fn require_work_plane_id(sketch: DocumentSketchId, feature: FeatureId) -> Result<(), SketchError> {
    if feature.0 == 0 {
        return Err(SketchError::Definition(format!(
            "sketch {sketch:?} work plane {feature:?}: expected a nonzero feature ID"
        )));
    }
    Ok(())
}

fn invalid_placement_recipe(recipe: &PlacedSketchRecipe, version: u32) -> SketchError {
    let shape = (
        recipe.plane,
        recipe.plane_options,
        recipe.plane_feature,
        &recipe.plane_face,
        recipe.plane_origin,
        &recipe.wrapped_cylinder,
    );
    SketchError::Definition(format!(
        "sketch {:?} placement {shape:?} in recipe version {version}: expected one fixed frame, work-plane feature, version 12 face, version 13 origin-plane, or version 21 wrapped-cylinder reference",
        recipe.id
    ))
}

fn resolve_work_plane(
    planes: Option<&dyn SketchPlaneResolver>,
    id: FeatureId,
) -> Result<SketchPlane, SketchPlaneLookupError> {
    planes
        .ok_or(SketchPlaneLookupError::Unavailable {
            feature: id,
            expected: "plane",
        })?
        .resolve_plane(id)
}

fn wrapped_cylinder_frame_error(wrapped: &WrappedCylinderPlacement) -> SketchPlaneLookupError {
    SketchPlaneLookupError::Frame(SketchError::Definition(format!(
        "wrapped cylindrical sketch on face {:?}: expected cylindrical support, not a planar frame",
        wrapped.face().source()
    )))
}
