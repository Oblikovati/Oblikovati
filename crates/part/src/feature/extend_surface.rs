// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Surface Extend feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use crate::sketch::SketchPlane;
use std::{collections::BTreeSet, fmt};

/// Surface extension method (`More` / `Type` in the Extend Surface dialog).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ExtendSurfaceMethod {
    /// Create a contiguous tangent extension surface stitched to the selected boundary edge(s).
    #[default]
    Extend,
    /// Stretch the existing surface face boundary outward without adding an internal seam.
    Stretch,
}

impl ExtendSurfaceMethod {
    /// Display caption in the Extend Surface Properties panel.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Extend => "Extend",
            Self::Stretch => "Stretch",
        }
    }
}

impl fmt::Display for ExtendSurfaceMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Origin datum plane used as a `To` termination target for Extend Surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ExtendSurfaceOriginPlane {
    Xy,
    Xz,
    Yz,
}

impl ExtendSurfaceOriginPlane {
    /// Supporting plane in model coordinates.
    pub fn sketch_plane(self) -> SketchPlane {
        match self {
            Self::Xy => SketchPlane::xy(),
            Self::Xz => SketchPlane::xz(),
            Self::Yz => SketchPlane::yz(),
        }
    }
}

/// Termination target when Extend Surface uses the `To` extent.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ExtendSurfaceTermination {
    Face { body: Vec<u8>, face: Vec<u8> },
    WorkPlane(FeatureId),
    OriginPlane(ExtendSurfaceOriginPlane),
}

/// Extent mode for Extend Surface (`Distance` or `To`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ExtendSurfaceExtent {
    /// Extend by a positive distance in model units (cm).
    Distance(f64),
    /// Extend up to a selected planar face or work plane.
    To(ExtendSurfaceTermination),
}

impl ExtendSurfaceExtent {
    /// Distance in cm when `Distance` extent is active.
    pub const fn distance_cm(&self) -> Option<f64> {
        match self {
            Self::Distance(cm) => Some(*cm),
            Self::To(_) => None,
        }
    }
}

/// Persisted Part Surface Extend recipe (Part program version 71, source version 61).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtendSurfaceRecipe {
    pub version: u32,
    pub target_body: Vec<u8>,
    pub edges: Vec<Vec<u8>>,
    #[serde(default = "default_edge_chain")]
    pub edge_chain: bool,
    pub extent: ExtendSurfaceExtent,
    #[serde(default)]
    pub method: ExtendSurfaceMethod,
}

const fn default_edge_chain() -> bool {
    true
}

/// Validated authored Extend Surface definition.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtendSurfaceDefinition {
    recipe: ExtendSurfaceRecipe,
    body_source: FeatureId,
    termination_source: Option<FeatureId>,
}

/// Resolved extent ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedExtendSurfaceExtent {
    Distance(f64),
    ToPlane(SketchPlane),
}

/// Resolved Extend Surface inputs ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedExtendSurface {
    pub edges: Vec<Vec<u8>>,
    pub edge_chain: bool,
    pub extent: ResolvedExtendSurfaceExtent,
    pub method: ExtendSurfaceMethod,
}

fn validate_one_extend_edge<'a>(
    edge: &'a [u8],
    doc: oblikovati_foundation::DocumentGuid,
    seen: &mut BTreeSet<&'a [u8]>,
) -> Result<(), String> {
    let (edge_doc, _) = reference_identity(edge, 2, "extend surface edge")?;
    if edge_doc != doc {
        return Err(format!(
            "extend surface edge document {edge_doc:?}: expected body document {doc:?}"
        ));
    }
    if !seen.insert(edge) {
        return Err(format!(
            "extend surface edge {edge:?}: expected distinct selected edges"
        ));
    }
    Ok(())
}

fn validate_extend_edges(
    edges: &[Vec<u8>],
    doc: oblikovati_foundation::DocumentGuid,
) -> Result<(), String> {
    if edges.is_empty() {
        return Err("extend surface edges []: expected at least one selected boundary edge".into());
    }
    let mut seen = BTreeSet::new();
    edges
        .iter()
        .try_for_each(|e| validate_one_extend_edge(e, doc, &mut seen))
}

fn validate_termination_face(
    body: &[u8],
    face: &[u8],
    doc: oblikovati_foundation::DocumentGuid,
) -> Result<FeatureId, String> {
    let (body_doc, source) = reference_identity(body, 4, "extend surface termination body")?;
    let (face_doc, _) = reference_identity(face, 1, "extend surface termination face")?;
    if body_doc != doc || face_doc != doc {
        return Err(format!(
            "extend surface termination document {face_doc:?}: expected body document {doc:?}"
        ));
    }
    Ok(source)
}

fn validate_extend_extent(
    extent: &ExtendSurfaceExtent,
    doc: oblikovati_foundation::DocumentGuid,
) -> Result<Option<FeatureId>, String> {
    use ExtendSurfaceExtent as E;
    use ExtendSurfaceTermination as T;
    match extent {
        E::Distance(d) if !d.is_finite() || *d <= 0.0 => Err(format!(
            "extend surface distance {d}: expected a strictly positive finite distance"
        )),
        E::Distance(_) | E::To(T::OriginPlane(_)) => Ok(None),
        E::To(T::WorkPlane(id)) => Ok(Some(*id)),
        E::To(T::Face { body, face }) => validate_termination_face(body, face, doc).map(Some),
    }
}

impl ExtendSurfaceDefinition {
    /// Validate and construct an Extend Surface definition from its serialized recipe.
    /// Example: `ExtendSurfaceDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: ExtendSurfaceRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "extend surface recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, body_source) =
            reference_identity(&recipe.target_body, 4, "extend surface body")?;
        validate_extend_edges(&recipe.edges, document)?;
        let termination_source = validate_extend_extent(&recipe.extent, document)?;
        Ok(Self {
            recipe,
            body_source,
            termination_source,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> ExtendSurfaceRecipe {
        self.recipe.clone()
    }

    /// Borrow the authored target surface body key; example: `definition.target_body()`.
    pub fn target_body(&self) -> &[u8] {
        &self.recipe.target_body
    }

    /// Producer feature of the target surface body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Selected boundary edges in authored order; example: `definition.edges()`.
    pub fn edges(&self) -> &[Vec<u8>] {
        &self.recipe.edges
    }

    /// Whether Edge Chain was enabled when authored; example: `definition.edge_chain()`.
    pub fn edge_chain(&self) -> bool {
        self.recipe.edge_chain
    }

    /// Authored extent (`Distance` or `To`); example: `definition.extent()`.
    pub fn extent(&self) -> &ExtendSurfaceExtent {
        &self.recipe.extent
    }

    /// Authored extension method (`Extend` or `Stretch`); example: `definition.method()`.
    pub fn method(&self) -> ExtendSurfaceMethod {
        self.recipe.method
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        if let Some(source) = self.termination_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        FeatureReadFootprint::new(keys, false)
    }
}

/// Restore a serialized Extend Surface recipe into the shared Part feature enum.
pub(crate) fn restore_definition(
    recipe: ExtendSurfaceRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    ExtendSurfaceDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::ExtendSurface(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
#[path = "extend_surface_tests.rs"]
mod tests;
