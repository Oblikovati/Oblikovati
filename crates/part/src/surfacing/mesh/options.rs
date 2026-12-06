// SPDX-License-Identifier: GPL-2.0-only
//! Documented option-window state models for Hybrid Mesh tools
//! (`Mesh Hole Fill`, `Mesh Smooth`, `Mesh Reduce`; Milestone M49 Step 9B, #4258, #4261).

use serde::{Deserialize, Serialize};

/// Quality mode in the Mesh Hole Fill option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MeshHoleFillQuality {
    Planar,
    #[default]
    Faired,
}

/// Option-window state for the `Mesh Hole Fill` tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshHoleFillOptionWindowState {
    pub title: String,
    pub quality: MeshHoleFillQuality,
    pub maximum_hole_size: usize,
    pub prompt: String,
}

impl Default for MeshHoleFillOptionWindowState {
    fn default() -> Self {
        Self {
            title: "Mesh Hole Fill Control".into(),
            quality: MeshHoleFillQuality::Faired,
            maximum_hole_size: 150,
            prompt: "Pick a mesh.".into(),
        }
    }
}

impl MeshHoleFillOptionWindowState {
    /// Documented action buttons in the Mesh Hole Fill option window.
    pub const BUTTONS: [&'static str; 2] = ["Reset", "Fill All"];

    /// Reset all controls back to their documented defaults.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Region selection mode in the Mesh Smooth option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MeshSmoothSelectionMode {
    #[default]
    NormalAngle,
    Brush,
    Lasso,
}

/// Option-window state for the `Mesh Smooth` tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshSmoothOptionWindowState {
    pub title: String,
    pub preserve_features: bool,
    pub radius: f64,
    pub fix_boundaries: bool,
    pub number_of_iterations: usize,
    pub show_deviation_map: bool,
    pub greatest_vertex_movement: f64,
    pub restrict_vertex_movement: bool,
    pub selection_mode: MeshSmoothSelectionMode,
    pub max_angle_deg: f64,
    pub prompt: String,
}

impl Default for MeshSmoothOptionWindowState {
    fn default() -> Self {
        Self {
            title: "Mesh Smooth Control".into(),
            preserve_features: true,
            radius: 5.0,
            fix_boundaries: true,
            number_of_iterations: 4,
            show_deviation_map: false,
            greatest_vertex_movement: 0.0,
            restrict_vertex_movement: false,
            selection_mode: MeshSmoothSelectionMode::NormalAngle,
            max_angle_deg: 3.0,
            prompt: "Select a mesh.".into(),
        }
    }
}

impl MeshSmoothOptionWindowState {
    /// Documented Selection Mode choices in the Mesh Smooth option window.
    pub const SELECTION_MODES: [&'static str; 3] = ["Normal Angle", "Brush", "Lasso"];

    /// Documented viewport buttons for the Mesh Smooth tool.
    pub const VIEWPORT_BUTTONS: [&'static str; 2] = ["Smooth", "Done"];
}

/// Reduction mode in the Mesh Reduce option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MeshReduceMode {
    #[default]
    ChordalDeviation,
    Percent,
    TargetCount,
}

/// Option-window state for the `Mesh Reduce` tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshReduceOptionWindowState {
    pub title: String,
    pub num_triangles: usize,
    pub num_vertices: usize,
    pub deviation: f64,
    pub mode: MeshReduceMode,
    pub max_deviation: f64,
    pub show_deviation_map: bool,
    pub prompt: String,
}

impl Default for MeshReduceOptionWindowState {
    fn default() -> Self {
        Self {
            title: "Mesh Reduce Control".into(),
            num_triangles: 0,
            num_vertices: 0,
            deviation: 0.0,
            mode: MeshReduceMode::ChordalDeviation,
            max_deviation: 0.05,
            show_deviation_map: false,
            prompt: "Select a mesh to reduce.".into(),
        }
    }
}

impl MeshReduceOptionWindowState {
    /// Documented read-only statistic fields in the Mesh Reduce option window.
    pub const READ_ONLY_STATS: [&'static str; 3] = ["Num Triangles", "Num Vertices", "Deviation"];

    /// Documented viewport buttons for the Mesh Reduce tool.
    pub const VIEWPORT_BUTTONS: [&'static str; 1] = ["Reduce"];
}
