// SPDX-License-Identifier: GPL-2.0-only
//! 3D paint/markup annotation layers and deterministic JSON-serializable parametric
//! surfacing script pipelines (Milestone M49 P4, #4259).

use super::{DeformError, LatticeFfdBox, SpaceDeformer, apply_space_deformer_to_surface};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::fillets_blends::{FreeformBlendSpec, SurfaceEdgeSide, build_freeform_blend};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane, skin_surface};
use crate::surfacing::tool_contract::ContinuityOrder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A single 3D paint/markup annotation stroke with RGBA color, pixel width, polyline points,
/// and optional text label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkupStroke {
    pub id: String,
    pub color_rgba: [f32; 4],
    pub width_px: f32,
    pub points_3d: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Named visibility-toggled layer holding 3D paint and markup annotation strokes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkupLayer {
    pub name: String,
    pub visible: bool,
    pub strokes: Vec<MarkupStroke>,
}

impl MarkupLayer {
    /// Construct a new visible markup layer with no strokes.
    ///
    /// Example: `let layer = MarkupLayer::new("Class-A Review");`
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            visible: true,
            strokes: Vec::new(),
        }
    }

    /// Add a validated stroke to the layer, rejecting duplicate IDs or non-finite geometry.
    ///
    /// Example: `layer.add_stroke(stroke)?;`
    pub fn add_stroke(&mut self, stroke: MarkupStroke) -> Result<(), DeformError> {
        if stroke.id.trim().is_empty() {
            return Err(DeformError::InvalidInput(
                "markup stroke id must not be empty".into(),
            ));
        }
        if self.strokes.iter().any(|s| s.id == stroke.id) {
            return Err(DeformError::DuplicateId(stroke.id));
        }
        if !stroke.width_px.is_finite() || stroke.width_px <= 0.0 {
            return Err(DeformError::InvalidInput(format!(
                "markup stroke width_px ({}) must be finite and > 0",
                stroke.width_px
            )));
        }
        if stroke
            .color_rgba
            .iter()
            .any(|c| !c.is_finite() || !(0.0..=1.0).contains(c))
        {
            return Err(DeformError::InvalidInput(
                "markup stroke color_rgba channels must be finite in [0.0, 1.0]".into(),
            ));
        }
        if stroke
            .points_3d
            .iter()
            .any(|pt| pt.iter().any(|c| !c.is_finite()))
        {
            return Err(DeformError::InvalidInput(
                "markup stroke points_3d must be finite".into(),
            ));
        }
        self.strokes.push(stroke);
        Ok(())
    }

    /// Remove and return the stroke matching `id`, if present.
    ///
    /// Example: `let removed = layer.remove_stroke("s1");`
    pub fn remove_stroke(&mut self, id: &str) -> Option<MarkupStroke> {
        let pos = self.strokes.iter().position(|s| s.id == id)?;
        Some(self.strokes.remove(pos))
    }

    /// Remove all strokes from this layer.
    ///
    /// Example: `layer.clear();`
    pub fn clear(&mut self) {
        self.strokes.clear();
    }

    /// Toggle layer visibility and return the new visibility state.
    ///
    /// Example: `let now_visible = layer.toggle_visibility();`
    pub fn toggle_visibility(&mut self) -> bool {
        self.visible = !self.visible;
        self.visible
    }

    /// Look up a stroke by its unique `id`.
    ///
    /// Example: `let s = layer.stroke("s1");`
    pub fn stroke(&self, id: &str) -> Option<&MarkupStroke> {
        self.strokes.iter().find(|s| s.id == id)
    }

    /// Serialize this markup layer to a JSON string.
    ///
    /// Example: `let json = layer.to_json()?;`
    pub fn to_json(&self) -> Result<String, DeformError> {
        serde_json::to_string(self).map_err(|e| DeformError::Serialization(e.to_string()))
    }

    /// Deserialize a markup layer from a JSON string.
    ///
    /// Example: `let restored = MarkupLayer::from_json(&json)?;`
    pub fn from_json(json: &str) -> Result<Self, DeformError> {
        serde_json::from_str(json).map_err(|e| DeformError::Serialization(e.to_string()))
    }
}

/// A single deterministic step in a parametric surfacing script pipeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingScriptStep {
    /// Generate an exact bilinear planar NURBS patch.
    PrimitivePlane {
        output: String,
        origin: [f64; 3],
        u_vec: [f64; 3],
        v_vec: [f64; 3],
        width: f64,
        height: f64,
    },
    /// Generate a multi-section lofted NURBS skin surface.
    Skin {
        output: String,
        sections: Vec<NurbsCurve3D>,
    },
    /// Generate a Class-A freeform blend patch connecting edges of two named surfaces.
    Blend {
        output: String,
        surface_a: String,
        edge_a: SurfaceEdgeSide,
        surface_b: String,
        edge_b: SurfaceEdgeSide,
        continuity_a: ContinuityOrder,
        continuity_b: ContinuityOrder,
        scale_a: f64,
        scale_b: f64,
        #[serde(default)]
        crown: f64,
        #[serde(default)]
        flip_edge_b: bool,
    },
    /// Apply a global `SpaceDeformer` to a named surface.
    SpaceDeform {
        output: String,
        input: String,
        deformer: SpaceDeformer,
    },
    /// Apply a 3D `LatticeFfdBox` deformation to a named surface.
    LatticeDeform {
        output: String,
        input: String,
        lattice: LatticeFfdBox,
    },
}

/// JSON-serializable deterministic parametric surfacing graph.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfacingScriptPipeline {
    pub name: String,
    pub steps: Vec<SurfacingScriptStep>,
}

impl SurfacingScriptPipeline {
    /// Construct an empty named surfacing script pipeline.
    ///
    /// Example: `let pipeline = SurfacingScriptPipeline::new("hood-concept");`
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            steps: Vec::new(),
        }
    }

    /// Append a step to the pipeline.
    ///
    /// Example: `pipeline.push_step(step);`
    pub fn push_step(&mut self, step: SurfacingScriptStep) {
        self.steps.push(step);
    }

    /// Deterministically evaluate all pipeline steps in order, returning every named output patch.
    ///
    /// Example: `let outputs = pipeline.evaluate()?;`
    pub fn evaluate(&self) -> Result<BTreeMap<String, NurbsSurfacePatch>, DeformError> {
        let mut outputs: BTreeMap<String, NurbsSurfacePatch> = BTreeMap::new();
        for step in &self.steps {
            match step {
                SurfacingScriptStep::PrimitivePlane {
                    output,
                    origin,
                    u_vec,
                    v_vec,
                    width,
                    height,
                } => {
                    validate_output_name(output)?;
                    let patch = primitive_plane(*origin, *u_vec, *v_vec, *width, *height)?;
                    outputs.insert(output.clone(), patch);
                }
                SurfacingScriptStep::Skin { output, sections } => {
                    validate_output_name(output)?;
                    let patch = skin_surface(sections)?;
                    outputs.insert(output.clone(), patch);
                }
                SurfacingScriptStep::Blend {
                    output,
                    surface_a,
                    edge_a,
                    surface_b,
                    edge_b,
                    continuity_a,
                    continuity_b,
                    scale_a,
                    scale_b,
                    crown,
                    flip_edge_b,
                } => {
                    validate_output_name(output)?;
                    let patch_a = outputs
                        .get(surface_a)
                        .ok_or_else(|| DeformError::MissingInput(surface_a.clone()))?
                        .clone();
                    let patch_b = outputs
                        .get(surface_b)
                        .ok_or_else(|| DeformError::MissingInput(surface_b.clone()))?
                        .clone();
                    let spec = FreeformBlendSpec {
                        surface_a: patch_a,
                        edge_a: *edge_a,
                        surface_b: patch_b,
                        edge_b: *edge_b,
                        continuity_a: *continuity_a,
                        continuity_b: *continuity_b,
                        scale_a: *scale_a,
                        scale_b: *scale_b,
                        crown: *crown,
                        flip_edge_b: *flip_edge_b,
                    };
                    let patch = build_freeform_blend(&spec).map_err(DeformError::BlendError)?;
                    outputs.insert(output.clone(), patch);
                }
                SurfacingScriptStep::SpaceDeform {
                    output,
                    input,
                    deformer,
                } => {
                    validate_output_name(output)?;
                    let src = outputs
                        .get(input)
                        .ok_or_else(|| DeformError::MissingInput(input.clone()))?;
                    let deformed = apply_space_deformer_to_surface(src, deformer)?;
                    outputs.insert(output.clone(), deformed);
                }
                SurfacingScriptStep::LatticeDeform {
                    output,
                    input,
                    lattice,
                } => {
                    validate_output_name(output)?;
                    let src = outputs
                        .get(input)
                        .ok_or_else(|| DeformError::MissingInput(input.clone()))?;
                    let deformed = lattice.deform_surface(src)?;
                    outputs.insert(output.clone(), deformed);
                }
            }
        }
        Ok(outputs)
    }

    /// Serialize this surfacing script pipeline to a JSON string.
    ///
    /// Example: `let json = pipeline.to_json()?;`
    pub fn to_json(&self) -> Result<String, DeformError> {
        serde_json::to_string(self).map_err(|e| DeformError::Serialization(e.to_string()))
    }

    /// Deserialize a surfacing script pipeline from a JSON string.
    ///
    /// Example: `let restored = SurfacingScriptPipeline::from_json(&json)?;`
    pub fn from_json(json: &str) -> Result<Self, DeformError> {
        serde_json::from_str(json).map_err(|e| DeformError::Serialization(e.to_string()))
    }
}

fn validate_output_name(output: &str) -> Result<(), DeformError> {
    if output.trim().is_empty() {
        return Err(DeformError::InvalidInput(
            "script step output name must not be empty".into(),
        ));
    }
    Ok(())
}
