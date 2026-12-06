// SPDX-License-Identifier: GPL-2.0-only
//! Documented option-window state models for Primary Class-A Surface tools
//! (Square, Revolve, and NURBS Primitives; Milestone M49, #4251).

use crate::surfacing::ContinuityOrder;
use serde::{Deserialize, Serialize};

/// Blend interpolation mode for Square (four-sided boundary surface) options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SquareBlendType {
    #[default]
    Linear,
    Cubic,
}

/// One of the four numbered boundary rows in the Square option window.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquareBoundaryRow {
    pub index: u8,
    pub continuity: ContinuityOrder,
    pub rebuild: bool,
    pub tangent_angle_deg: f64,
}

/// Initial and live option-window state for the Square (four-sided boundary surface) tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquareOptionWindowState {
    pub prompt: String,
    pub boundaries: [SquareBoundaryRow; 4],
    pub blend_type: SquareBlendType,
    pub boundary_blend_1_3: f64,
    pub boundary_blend_2_4: f64,
    pub selected_boundary_count: usize,
}

impl Default for SquareOptionWindowState {
    fn default() -> Self {
        let make_row = |index| SquareBoundaryRow {
            index,
            continuity: ContinuityOrder::FreeBoundary,
            rebuild: false,
            tangent_angle_deg: 0.0,
        };
        Self {
            prompt: "Select first boundary curve or snapped position".into(),
            boundaries: [make_row(1), make_row(2), make_row(3), make_row(4)],
            blend_type: SquareBlendType::Linear,
            boundary_blend_1_3: 0.5,
            boundary_blend_2_4: 0.5,
            selected_boundary_count: 0,
        }
    }
}

impl SquareOptionWindowState {
    /// Documented continuity choices offered for each Square boundary row.
    pub const CONTINUITY_CHOICES: [&'static str; 7] = [
        "Free Boundary",
        "G0 Position",
        "G1 Tangent",
        "G2 Curvature",
        "Implied Tangent",
        "Implied Curvature",
        "Tangent Angle",
    ];

    /// Documented Blend Type choices.
    pub const BLEND_TYPES: [&'static str; 2] = ["Linear", "Cubic"];

    /// Update button is unavailable until boundaries are selected.
    pub fn can_update(&self) -> bool {
        self.selected_boundary_count >= 2
    }
}

/// Axis source option in the Revolve option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RevolveAxisOption {
    LocalX,
    LocalY,
    LocalZ,
    GlobalX,
    GlobalY,
    #[default]
    GlobalZ,
    Picked,
}

/// Surface type offered in the Class-A Revolve option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RevolveSurfaceType {
    #[default]
    FreeformNonPeriodic,
    FreeformPeriodic,
    SideGlassBarrel,
    Helix,
}

/// Option-window state for Class-A Revolve.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevolveOptionWindowState {
    pub axis_option: RevolveAxisOption,
    pub surface_type: RevolveSurfaceType,
    pub per_segment_deg: f64,
    pub segments: usize,
    pub degree: usize,
}

impl Default for RevolveOptionWindowState {
    fn default() -> Self {
        Self {
            axis_option: RevolveAxisOption::GlobalZ,
            surface_type: RevolveSurfaceType::FreeformNonPeriodic,
            per_segment_deg: 90.0,
            segments: 4,
            degree: 2,
        }
    }
}

impl RevolveOptionWindowState {
    /// Documented option labels exposed by the Revolve option window.
    pub const DOCUMENTED_SETTINGS: [&'static str; 8] = [
        "Axis Options",
        "Local + X, Y or Z",
        "Global + X, Y or Z",
        "Surface Type : Freeform, Non-Periodic",
        "Sweep Angle",
        "Per Segment",
        "Segments",
        "Degree",
    ];

    /// Coupled sweep angle (`per_segment_deg * segments`).
    pub fn sweep_angle_deg(&self) -> f64 {
        self.per_segment_deg * (self.segments as f64)
    }
}

/// Sphere topology option in the NURBS Primitives option window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpherePrimitiveType {
    #[default]
    Surface,
    SelfInflatedCube,
    ShellTennisBall,
    ShellNoPole,
}

/// Torus options with radius validation (`major_radius > minor_radius > 0`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TorusPrimitiveOptions {
    pub major_radius: f64,
    pub minor_radius: f64,
}

impl Default for TorusPrimitiveOptions {
    fn default() -> Self {
        Self {
            major_radius: 1.0,
            minor_radius: 0.25,
        }
    }
}

impl TorusPrimitiveOptions {
    /// Go button is enabled only when radii are finite and `major_radius > minor_radius > 0`.
    pub fn can_go(&self) -> bool {
        self.major_radius.is_finite()
            && self.minor_radius.is_finite()
            && self.major_radius > 0.0
            && self.minor_radius > 0.0
            && self.minor_radius < self.major_radius
    }
}

/// Option-window state for NURBS Primitives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrimitivesOptionWindowState {
    pub sphere_type: SpherePrimitiveType,
    pub object_degree: usize,
    pub sweep_deg: f64,
    pub torus: TorusPrimitiveOptions,
    pub manipulator_position: Option<[f64; 3]>,
}

impl Default for PrimitivesOptionWindowState {
    fn default() -> Self {
        Self {
            sphere_type: SpherePrimitiveType::Surface,
            object_degree: 3,
            sweep_deg: 360.0,
            torus: TorusPrimitiveOptions::default(),
            manipulator_position: None,
        }
    }
}

impl PrimitivesOptionWindowState {
    /// Documented option labels exposed by the Primitives (NURBS) option window.
    pub const DOCUMENTED_SETTINGS: [&'static str; 8] = [
        "Working with the manipulator",
        "Sphere Type",
        "Surface",
        "Self Inflated Cube",
        "Shell Tennis Ball",
        "Shell No-Pole",
        "Object Degree",
        "Sweep",
    ];
}
