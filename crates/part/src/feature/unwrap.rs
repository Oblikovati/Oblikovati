// SPDX-License-Identifier: GPL-2.0-only
//! Authored Unwrap feature inputs (planar surface unfold, Part program v51).
use crate::feature::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};

/// Orientation alignment applied to the planar unwrapped surface result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UnwrapAlignment {
    #[default]
    OriginXY,
    OriginXZ,
    OriginYZ,
    FlippedXY,
}

impl UnwrapAlignment {
    /// Ordered list of alignment buttons displayed in the Unwrap Properties panel.
    pub const ALL: [Self; 4] = [
        Self::OriginXY,
        Self::OriginXZ,
        Self::OriginYZ,
        Self::FlippedXY,
    ];

    /// Short caption for each Alignment orientation button.
    pub const fn label(self) -> &'static str {
        match self {
            Self::OriginXY => "XY",
            Self::OriginXZ => "XZ",
            Self::OriginYZ => "YZ",
            Self::FlippedXY => "Flip",
        }
    }
}

/// Serialized Unwrap recipe stored inside the Part feature program (v51).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnwrapRecipe {
    pub version: u32,
    pub target_body: Vec<u8>,
    pub faces: Vec<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment_vertex: Option<Vec<u8>>,
    #[serde(default = "default_true")]
    pub auto_face_chain: bool,
    #[serde(default = "default_true")]
    pub merge_result_body: bool,
    #[serde(default)]
    pub alignment: UnwrapAlignment,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linear_result_edges: Vec<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rigid_result_edges: Vec<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seam_edges: Vec<Vec<u8>>,
}

fn default_true() -> bool {
    true
}

/// Validated authored Unwrap definition referencing one or more faces on a live solid.
#[derive(Clone, Debug)]
pub struct UnwrapDefinition {
    recipe: UnwrapRecipe,
    target_feature: FeatureId,
}

/// Resolved Unwrap inputs ready for certified Martensite evaluation.
#[derive(Clone, Debug)]
pub struct ResolvedUnwrap<'a> {
    pub faces: &'a [Vec<u8>],
    pub alignment: UnwrapAlignment,
    /// An input that asks for more than the unfold of one face, which the kernel cannot do.
    pub unsupported_option: Option<&'static str>,
}

fn validate_unwrap_refs(recipe: &UnwrapRecipe) -> Result<FeatureId, String> {
    if recipe.faces.is_empty() {
        return Err("unwrap faces: expected at least one selected face".into());
    }
    for face in &recipe.faces {
        reference_identity(face, 1, "unwrap face")?;
    }
    if let Some(vertex) = &recipe.alignment_vertex {
        reference_identity(vertex, 3, "unwrap alignment vertex")?;
    }
    reference_identity(&recipe.target_body, 4, "unwrap target body").map(|(_, id)| id)
}

impl UnwrapDefinition {
    /// Validate and construct an Unwrap definition from its versioned recipe.
    pub fn from_recipe(recipe: &UnwrapRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "unwrap recipe version {}: expected 1",
                recipe.version
            ));
        }
        let target_feature = validate_unwrap_refs(recipe)?;
        Ok(Self {
            recipe: recipe.clone(),
            target_feature,
        })
    }

    /// Return a clone of the underlying unwrap recipe.
    pub fn recipe(&self) -> UnwrapRecipe {
        self.recipe.clone()
    }

    /// Return the encoded target body reference and its producing feature identifier.
    pub fn target_body(&self) -> (&[u8], FeatureId) {
        (&self.recipe.target_body, self.target_feature)
    }

    /// Return the encoded references to faces selected for unwrapping.
    pub fn faces(&self) -> &[Vec<u8>] {
        &self.recipe.faces
    }

    /// Return the optional encoded alignment vertex reference.
    pub fn alignment_vertex(&self) -> Option<&[u8]> {
        self.recipe.alignment_vertex.as_deref()
    }

    /// Return whether tangent-adjacent faces are automatically chained.
    pub fn auto_face_chain(&self) -> bool {
        self.recipe.auto_face_chain
    }

    /// Return whether the unwrapped result is merged into a single body.
    pub fn merge_result_body(&self) -> bool {
        self.recipe.merge_result_body
    }

    /// Return the plane alignment mode for the unwrapped result.
    pub fn alignment(&self) -> UnwrapAlignment {
        self.recipe.alignment
    }

    /// Return the encoded references to edges constrained to be linear in the result.
    pub fn linear_result_edges(&self) -> &[Vec<u8>] {
        &self.recipe.linear_result_edges
    }

    /// Return the encoded references to edges constrained to be rigid in the result.
    pub fn rigid_result_edges(&self) -> &[Vec<u8>] {
        &self.recipe.rigid_result_edges
    }

    /// Return the encoded references to seam edges where the surface is cut open.
    pub fn seam_edges(&self) -> &[Vec<u8>] {
        &self.recipe.seam_edges
    }

    /// Return whether `other` has an identical unwrap recipe.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.recipe == other.recipe
    }

    /// Return the direct feature read footprint for this unwrap definition.
    pub fn source_reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::new(vec![FeatureReadKey::Feature(self.target_feature)], false)
    }

    /// Resolve this unwrap definition into kernel inputs.
    pub fn resolve(&self) -> ResolvedUnwrap<'_> {
        ResolvedUnwrap {
            faces: &self.recipe.faces,
            alignment: self.recipe.alignment,
            unsupported_option: self.unsupported_option(),
        }
    }

    fn unsupported_option(&self) -> Option<&'static str> {
        let recipe = &self.recipe;
        let options = [
            ("face chain", recipe.auto_face_chain),
            ("alignment vertex", recipe.alignment_vertex.is_some()),
            ("linear edges", !recipe.linear_result_edges.is_empty()),
            ("rigid edges", !recipe.rigid_result_edges.is_empty()),
            ("seam edges", !recipe.seam_edges.is_empty()),
        ];
        let mut set = options.into_iter().filter(|(_, is_set)| *is_set);
        set.next().map(|(name, _)| name)
    }
}

impl PartialEq for UnwrapDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.same_recipe(other)
    }
}
