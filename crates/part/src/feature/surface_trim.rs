// SPDX-License-Identifier: GPL-2.0-only
//! Authored Surface Trim feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity,
    hole::HoleOriginPlane,
};
use crate::sketch::SketchPlane;
use std::{collections::BTreeSet, fmt};

/// Cutting tool reference for trimming an open surface body.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SurfaceTrimTool {
    OriginPlane(HoleOriginPlane),
    WorkPlane(FeatureId),
    SurfaceFace { body: Vec<u8>, face: Vec<u8> },
}

/// Which half of the split surface region to remove relative to the cutting tool normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SurfaceTrimSide {
    /// Remove the region on the positive-normal side of the cutting tool.
    #[default]
    Positive,
    /// Remove the region on the negative-normal side of the cutting tool.
    Negative,
}

impl SurfaceTrimSide {
    /// Flip to the opposite removal region; example: `side.opposite()`.
    pub fn opposite(self) -> Self {
        match self {
            Self::Positive => Self::Negative,
            Self::Negative => Self::Positive,
        }
    }
}

impl fmt::Display for SurfaceTrimSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Positive => f.write_str("Positive"),
            Self::Negative => f.write_str("Negative"),
        }
    }
}

/// Persisted Surface Trim recipe (Part program version 75, source version 65).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceTrimRecipe {
    pub version: u32,
    pub tool: SurfaceTrimTool,
    pub target_body: Vec<u8>,
    #[serde(default)]
    pub remove_side: SurfaceTrimSide,
}

/// Validated authored Surface Trim definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceTrimDefinition {
    recipe: SurfaceTrimRecipe,
    body_source: FeatureId,
    tool_plane_source: Option<FeatureId>,
    tool_body_source: Option<FeatureId>,
    tool_face_source: Option<FeatureId>,
}

/// Resolved cutting tool geometry ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedSurfaceTrimTool {
    Plane(SketchPlane),
    SurfaceFace { face_key: Vec<u8> },
}

/// Resolved Surface Trim inputs ready for Martensite B-rep evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSurfaceTrim {
    pub tool: ResolvedSurfaceTrimTool,
    pub remove_side: SurfaceTrimSide,
}

type TrimToolSources = (Option<FeatureId>, Option<FeatureId>, Option<FeatureId>);

fn validate_trim_surface_face(
    body: &[u8],
    face: &[u8],
    document: oblikovati_foundation::DocumentGuid,
) -> Result<TrimToolSources, String> {
    let (body_doc, body_src) = reference_identity(body, 4, "surface trim tool body")?;
    let (face_doc, face_src) = reference_identity(face, 1, "surface trim tool face")?;
    if body_doc != document || face_doc != document {
        return Err(format!(
            "surface trim tool document ({body_doc:?}, {face_doc:?}): expected target document {document:?}"
        ));
    }
    Ok((None, Some(body_src), Some(face_src)))
}

fn validate_trim_tool(
    tool: &SurfaceTrimTool,
    document: oblikovati_foundation::DocumentGuid,
) -> Result<TrimToolSources, String> {
    match tool {
        SurfaceTrimTool::OriginPlane(_) => Ok((None, None, None)),
        SurfaceTrimTool::WorkPlane(id) if id.0 == 0 => {
            Err("surface trim tool work plane: expected nonzero feature id".into())
        }
        SurfaceTrimTool::WorkPlane(id) => Ok((Some(*id), None, None)),
        SurfaceTrimTool::SurfaceFace { body, face } => {
            validate_trim_surface_face(body, face, document)
        }
    }
}

impl SurfaceTrimDefinition {
    /// Validate and construct a Surface Trim definition from its serialized recipe.
    /// Example: `SurfaceTrimDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: SurfaceTrimRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "surface trim recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (doc, body_source) =
            reference_identity(&recipe.target_body, 4, "surface trim target body")?;
        let (tool_plane_source, tool_body_source, tool_face_source) =
            validate_trim_tool(&recipe.tool, doc)?;
        Ok(Self {
            recipe,
            body_source,
            tool_plane_source,
            tool_body_source,
            tool_face_source,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> SurfaceTrimRecipe {
        self.recipe.clone()
    }

    /// Selected cutting tool; example: `definition.tool()`.
    pub fn tool(&self) -> &SurfaceTrimTool {
        &self.recipe.tool
    }

    /// Borrow the target surface body reference key; example: `definition.target_body()`.
    pub fn target_body(&self) -> &[u8] {
        &self.recipe.target_body
    }

    /// Producer feature of the target surface body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Producer feature of the cutting tool body when trimming with a surface face.
    pub fn tool_body_source(&self) -> Option<FeatureId> {
        self.tool_body_source
    }

    /// Side of the cutting tool removed by this trim; example: `definition.remove_side()`.
    pub fn remove_side(&self) -> SurfaceTrimSide {
        self.recipe.remove_side
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        if let Some(source) = self.tool_plane_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        if let Some(source) = self.tool_body_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        if let Some(source) = self.tool_face_source {
            keys.insert(FeatureReadKey::Feature(source));
        }
        FeatureReadFootprint::new(keys, false)
    }
}

#[cfg(test)]
#[path = "surface_trim_tests.rs"]
mod tests;
