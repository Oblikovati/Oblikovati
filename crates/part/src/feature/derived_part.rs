// SPDX-License-Identifier: GPL-2.0-only
//! Authored Derived Part feature inputs, separate from kernel results.
use crate::feature::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    mirror::{MirrorOriginPlane, MirrorPlaneRef, ResolvedMirrorPlane, validate_plane_ref},
};
pub(crate) mod component;
pub use component::DerivedComponent;
pub(crate) use component::without_details;

/// Derive style options offered in the Derived Part Objects tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DeriveStyle {
    #[default]
    SingleSolid,
    SolidWithSeams,
    MaintainSolids,
    SingleComposite,
}

/// Mirror plane when Mirror part is enabled in Options: an origin plane or a work plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DeriveMirrorPlane {
    #[default]
    XY,
    YZ,
    XZ,
    WorkPlane(FeatureId),
}

impl DeriveMirrorPlane {
    /// The same plane as a Mirror feature refers to it, thus both features resolve it with the
    /// same code. Example: `DeriveMirrorPlane::XY.reference()`.
    pub fn reference(self) -> MirrorPlaneRef {
        match self {
            Self::XY => MirrorPlaneRef::Origin(MirrorOriginPlane::Xy),
            Self::YZ => MirrorPlaneRef::Origin(MirrorOriginPlane::Yz),
            Self::XZ => MirrorPlaneRef::Origin(MirrorOriginPlane::Xz),
            Self::WorkPlane(plane) => MirrorPlaneRef::WorkPlane(plane),
        }
    }
}

/// Serialized Derived Part recipe stored inside the Part feature program (v47).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DerivedPartRecipe {
    pub version: u32,
    pub source_path: String,
    pub source_name: String,
    pub style: DeriveStyle,
    pub include_bodies: bool,
    pub include_sketches: bool,
    pub include_work_geometry: bool,
    pub include_parameters: bool,
    pub scale: f64,
    pub mirror: bool,
    pub mirror_plane: DeriveMirrorPlane,
    pub link_face_color: bool,
    pub link_sketch_format: bool,
    pub show_all_objects: bool,
    pub linked: bool,
    pub model_state: String,
    pub design_view: String,
    /// The source is a component of an assembly, and the body goes to its place there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<DerivedComponent>,
}

/// Validated authored Derived Part definition.
#[derive(Clone, Debug)]
pub struct DerivedPartDefinition {
    recipe: DerivedPartRecipe,
}

/// Resolved Derived Part inputs ready for certified Martensite evaluation.
#[derive(Clone, Debug)]
pub struct ResolvedDerivedPart {
    pub source_path: String,
    pub source_name: String,
    pub style: DeriveStyle,
    pub include_bodies: bool,
    pub scale: f64,
    pub mirror: Option<ResolvedMirrorPlane>,
    pub component: Option<DerivedComponent>,
}

fn validate_derived_text(recipe: &DerivedPartRecipe) -> Result<(), String> {
    if recipe.source_path.trim().is_empty() || recipe.source_path.contains('\0') {
        return Err("derived part source_path: expected a non-empty path without NUL".into());
    }
    if recipe.source_name.trim().is_empty() || recipe.source_name.contains('\0') {
        return Err("derived part source_name: expected a non-empty name without NUL".into());
    }
    if recipe.model_state.contains('\0') || recipe.design_view.contains('\0') {
        return Err("derived part representation: expected text without NUL".into());
    }
    Ok(())
}

fn validate_derived_scale(scale: f64) -> Result<(), String> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(format!(
            "derived part scale {scale:?}: expected a positive finite scale factor"
        ));
    }
    Ok(())
}

impl DerivedPartDefinition {
    /// Validate and construct a Derived Part definition from its versioned recipe.
    pub fn from_recipe(recipe: &DerivedPartRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "derived part version {}: expected 1",
                recipe.version
            ));
        }
        validate_derived_text(recipe)?;
        validate_derived_scale(recipe.scale)?;
        recipe
            .component
            .as_ref()
            .map_or(Ok(()), DerivedComponent::validate)?;
        validate_plane_ref(Some(recipe.mirror_plane.reference()))?;
        Ok(Self {
            recipe: recipe.clone(),
        })
    }

    /// Return a clone of the underlying derived-part recipe.
    pub fn recipe(&self) -> DerivedPartRecipe {
        self.recipe.clone()
    }

    /// Return the path to the source part file.
    pub fn source_path(&self) -> &str {
        &self.recipe.source_path
    }

    /// Return the display name of the source part.
    pub fn source_name(&self) -> &str {
        &self.recipe.source_name
    }

    /// Return the derive style (solid, surface, or composite).
    pub fn style(&self) -> DeriveStyle {
        self.recipe.style
    }

    /// Return whether source bodies are included.
    pub fn include_bodies(&self) -> bool {
        self.recipe.include_bodies
    }

    /// Return whether source sketches are included.
    pub fn include_sketches(&self) -> bool {
        self.recipe.include_sketches
    }

    /// Return whether source work geometry is included.
    pub fn include_work_geometry(&self) -> bool {
        self.recipe.include_work_geometry
    }

    /// Return whether source parameters are included.
    pub fn include_parameters(&self) -> bool {
        self.recipe.include_parameters
    }

    /// Return the uniform scale factor applied to derived geometry.
    pub fn scale(&self) -> f64 {
        self.recipe.scale
    }

    /// Return whether the derived geometry is mirrored.
    pub fn mirror(&self) -> bool {
        self.recipe.mirror
    }

    /// The plane of the mirror, or nothing when the body keeps its side.
    /// Example: `definition.mirror_plane()`.
    pub fn mirror_plane(&self) -> Option<DeriveMirrorPlane> {
        self.recipe.mirror.then_some(self.recipe.mirror_plane)
    }

    /// Return whether face colors remain linked to the source part.
    pub fn link_face_color(&self) -> bool {
        self.recipe.link_face_color
    }

    /// Return whether sketch formatting remains linked to the source part.
    pub fn link_sketch_format(&self) -> bool {
        self.recipe.link_sketch_format
    }

    /// Return whether all source objects are shown in the browser.
    pub fn show_all_objects(&self) -> bool {
        self.recipe.show_all_objects
    }

    /// Return whether the derived part remains associatively linked to its source.
    pub fn linked(&self) -> bool {
        self.recipe.linked
    }

    /// Return the selected model state name in the source part.
    pub fn model_state(&self) -> &str {
        &self.recipe.model_state
    }

    /// Return the selected design view name in the source part.
    pub fn design_view(&self) -> &str {
        &self.recipe.design_view
    }

    /// Return the feature read footprint for this derived-part definition.
    pub fn source_reads(&self) -> FeatureReadFootprint {
        let plane = match self.mirror_plane() {
            Some(DeriveMirrorPlane::WorkPlane(plane)) => Some(FeatureReadKey::Feature(plane)),
            _ => None,
        };
        FeatureReadFootprint::new(plane, false)
    }

    /// The inputs of the kernel, with the place of the mirror plane at this moment.
    /// Example: `definition.resolve(None)` for a definition without a mirror.
    pub fn resolve(&self, mirror: Option<ResolvedMirrorPlane>) -> ResolvedDerivedPart {
        ResolvedDerivedPart {
            source_path: self.recipe.source_path.clone(),
            source_name: self.recipe.source_name.clone(),
            style: self.recipe.style,
            include_bodies: self.recipe.include_bodies,
            scale: self.recipe.scale,
            mirror,
            component: self.recipe.component.clone(),
        }
    }

    /// Return whether `other` has an identical derived-part recipe, using bit-exact scale comparison.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.recipe.version == other.recipe.version
            && self.recipe.source_path == other.recipe.source_path
            && self.recipe.source_name == other.recipe.source_name
            && self.recipe.style == other.recipe.style
            && self.recipe.include_bodies == other.recipe.include_bodies
            && self.recipe.include_sketches == other.recipe.include_sketches
            && self.recipe.include_work_geometry == other.recipe.include_work_geometry
            && self.recipe.include_parameters == other.recipe.include_parameters
            && self.recipe.scale.to_bits() == other.recipe.scale.to_bits()
            && self.recipe.mirror == other.recipe.mirror
            && self.recipe.mirror_plane == other.recipe.mirror_plane
            && self.recipe.link_face_color == other.recipe.link_face_color
            && self.recipe.link_sketch_format == other.recipe.link_sketch_format
            && self.recipe.show_all_objects == other.recipe.show_all_objects
            && self.recipe.linked == other.recipe.linked
            && self.recipe.model_state == other.recipe.model_state
            && self.recipe.design_view == other.recipe.design_view
            && self.recipe.component == other.recipe.component
    }
}

impl PartialEq for DerivedPartDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.same_recipe(other)
    }
}
