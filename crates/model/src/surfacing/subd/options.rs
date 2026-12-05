// SPDX-License-Identifier: GPL-2.0-only
//! Documented option-window state models for SubD modeling tools
//! (`Subdiv Extrude`, `Subdiv Bridge`; Milestone M49 Step 9B, #4257, #4261).

use serde::{Deserialize, Serialize};

/// Pick-type filter in the Subdiv Extrude option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubdExtrudePickType {
    SubdivFaces,
    SubdivEdges,
    #[default]
    CurvesOrSurfaceEdges,
    All,
}

/// Option-window state for the `Subdiv Extrude` tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubdExtrudeOptionWindowState {
    pub title: String,
    pub direction_type: String,
    pub weld_together: bool,
    pub weld_together_enabled: bool,
    pub edges_as_new_bodies: bool,
    pub edges_as_new_bodies_enabled: bool,
    pub pick_type: SubdExtrudePickType,
    pub rebuild_curve_enabled: bool,
    pub rebuild_divisions: usize,
    pub rebuild_mode: String,
    pub rebuild_curvature_bias: f64,
    pub prompt: String,
}

impl Default for SubdExtrudeOptionWindowState {
    fn default() -> Self {
        Self {
            title: "Subdiv Extrude".into(),
            direction_type: "Normal".into(),
            weld_together: true,
            weld_together_enabled: false,
            edges_as_new_bodies: false,
            edges_as_new_bodies_enabled: false,
            pick_type: SubdExtrudePickType::CurvesOrSurfaceEdges,
            rebuild_curve_enabled: false,
            rebuild_divisions: 16,
            rebuild_mode: "Uniform".into(),
            rebuild_curvature_bias: 0.0,
            prompt: "Select any number of curves to extrude.".into(),
        }
    }
}

impl SubdExtrudeOptionWindowState {
    /// Documented Pick Type choices in the Subdiv Extrude option window.
    pub const PICK_TYPE_CHOICES: [&'static str; 5] = [
        "Subdiv Faces",
        "Subdiv Edges",
        "Curves",
        "Surface Edges",
        "All",
    ];

    /// Documented action buttons in the Subdiv Extrude option window.
    pub const BUTTONS: [&'static str; 1] = ["Reset"];

    /// Reset all controls back to their documented defaults.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Pick-type filter in the Subdiv Bridge option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubdBridgePickType {
    Faces,
    #[default]
    Edges,
}

/// Option-window state for the `Subdiv Bridge` tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubdBridgeOptionWindowState {
    pub title: String,
    pub pick_type: SubdBridgePickType,
    pub divisions: usize,
}

impl Default for SubdBridgeOptionWindowState {
    fn default() -> Self {
        Self {
            title: "Subdiv Bridge".into(),
            pick_type: SubdBridgePickType::Edges,
            divisions: 1,
        }
    }
}

impl SubdBridgeOptionWindowState {
    /// Documented Pick Type choices in the Subdiv Bridge option window.
    pub const PICK_TYPE_CHOICES: [&'static str; 2] = ["Faces", "Edges"];

    /// Documented action buttons in the Subdiv Bridge option window.
    pub const BUTTONS: [&'static str; 1] = ["Reset"];

    /// Reset all controls back to their documented defaults.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
