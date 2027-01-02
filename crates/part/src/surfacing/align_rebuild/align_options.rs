// SPDX-License-Identifier: GPL-2.0-only
//! The options of an alignment of two surfaces (#4254, #4405).
use super::{
    align_both::AlignIntersection, align_direction::AlignDirection, align_spread::AlignSpread,
    align_structure::AlignStructure,
};
use serde::{Deserialize, Serialize};

fn is_default_direction(direction: &AlignDirection) -> bool {
    *direction == AlignDirection::Default
}

fn default_align_scale() -> f64 {
    1.0
}

/// Strategy controlling how `align_surface_edge_with_options` modifies slave CVs (Section 5o).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlignModifyMode {
    /// Project boundary displacement smoothly into interior CV rows with falloff.
    #[default]
    Project,
    /// Modify only the boundary CV rows required for the requested continuity order.
    Edge,
}

/// Alias-parity alignment options for `align_surface_edge_with_options` (Section 5o).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlignSurfaceOptions {
    #[serde(default)]
    pub modify: AlignModifyMode,
    #[serde(default = "default_align_scale")]
    pub tangent_scale: f64,
    #[serde(default = "default_align_scale")]
    pub curvature_scale: f64,
    /// The CV row at the edge of the moved surface stays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lock_position: bool,
    /// The second CV row of the moved surface stays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lock_tangent: bool,
    /// The alignment changes the two surfaces, and what occurs with the edge of the fixed one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub both: Option<AlignIntersection>,
    /// The fixed surface goes this part of the way to the middle of the gap, from 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_influence: Option<f64>,
    /// What gives the direction of the second CV row of the moved surface.
    #[serde(default, skip_serializing_if = "is_default_direction")]
    pub direction: AlignDirection,
    /// The degree and the spans of the moved surface across its edge.
    #[serde(default, skip_serializing_if = "AlignStructure::is_automatic")]
    pub structure: AlignStructure,
    /// How far the change goes from the edge and along it.
    #[serde(default, skip_serializing_if = "AlignSpread::is_default")]
    pub spread: AlignSpread,
    /// The tangent scales at the start and at the end of the aligned part of the edge. They replace
    /// `tangent_scale`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tangent_scale_ends: Option<[f64; 2]>,
    /// The caller gave the moved surface as the second one. The alignment is the same.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moves_second: bool,
    /// The surface goes only this part of the way to its aligned shape. No recipe has it.
    #[serde(skip)]
    pub part: Option<f64>,
}

impl Default for AlignSurfaceOptions {
    fn default() -> Self {
        Self {
            modify: AlignModifyMode::Edge,
            tangent_scale: 1.0,
            curvature_scale: 1.0,
            lock_position: false,
            lock_tangent: false,
            both: None,
            position_influence: None,
            direction: AlignDirection::Default,
            structure: AlignStructure::default(),
            spread: AlignSpread::default(),
            tangent_scale_ends: None,
            moves_second: false,
            part: None,
        }
    }
}

impl AlignSurfaceOptions {
    /// The tangent scales at the start and at the end of the aligned part of the edge.
    ///
    /// # Example
    /// `assert_eq!(AlignSurfaceOptions::default().tangent_scales(), [1.0; 2]);`
    pub fn tangent_scales(&self) -> [f64; 2] {
        self.tangent_scale_ends.unwrap_or([self.tangent_scale; 2])
    }
}

pub(super) fn validate_align_options(options: AlignSurfaceOptions) -> Result<(), String> {
    let scales = options.tangent_scales();
    if let Some(scale) = scales.iter().find(|it| !it.is_finite() || **it <= 0.0) {
        return Err(format!(
            "align tangent_scale ({scale}) must be finite and > 0"
        ));
    }
    if !options.curvature_scale.is_finite() || options.curvature_scale <= 0.0 {
        return Err(format!(
            "align curvature_scale ({}) must be finite and > 0",
            options.curvature_scale
        ));
    }
    Ok(())
}
