// SPDX-License-Identifier: GPL-2.0-only
//! Studio material presets, environment light rigs, and unified `StudioShellState` persistence (#4260).

use super::camera::validate_finite_vec3;
pub use super::camera::{
    BookmarkManager, CameraBookmark, TurntableAnimationSpec, interpolate_named_views,
};
use super::{DisplayLayerManager, StudioError};
use crate::surfacing::diagnostics::DiagnosticShaderMode;
use crate::vec3;
use serde::{Deserialize, Serialize};

const VEC_EPS: f64 = 1e-12;

/// Physically based studio shading material parameters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialProperties {
    pub albedo: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub clearcoat: f32,
    pub ior: f32,
}

/// Curated Alias Studio hardware-shade material presets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StudioMaterialPreset {
    #[default]
    Clay,
    GlossyCarPaint,
    BrushedAluminum,
    Chrome,
    MattePlastic,
    Glass,
}

impl StudioMaterialPreset {
    /// All built-in studio material presets in display order.
    pub const ALL: [Self; 6] = [
        Self::Clay,
        Self::GlossyCarPaint,
        Self::BrushedAluminum,
        Self::Chrome,
        Self::MattePlastic,
        Self::Glass,
    ];

    /// Return the PBR material properties (`albedo`, `roughness`, `metallic`, `clearcoat`, `ior`).
    ///
    /// Example: `let props = StudioMaterialPreset::GlossyCarPaint.properties();`
    pub fn properties(self) -> MaterialProperties {
        match self {
            Self::Clay => MaterialProperties {
                albedo: [0.68, 0.36, 0.28],
                roughness: 0.78,
                metallic: 0.0,
                clearcoat: 0.0,
                ior: 1.45,
            },
            Self::GlossyCarPaint => MaterialProperties {
                albedo: [0.08, 0.16, 0.42],
                roughness: 0.15,
                metallic: 0.35,
                clearcoat: 1.0,
                ior: 1.50,
            },
            Self::BrushedAluminum => MaterialProperties {
                albedo: [0.82, 0.84, 0.86],
                roughness: 0.28,
                metallic: 1.0,
                clearcoat: 0.0,
                ior: 1.39,
            },
            Self::Chrome => MaterialProperties {
                albedo: [0.95, 0.95, 0.96],
                roughness: 0.04,
                metallic: 1.0,
                clearcoat: 0.0,
                ior: 2.50,
            },
            Self::MattePlastic => MaterialProperties {
                albedo: [0.25, 0.26, 0.28],
                roughness: 0.65,
                metallic: 0.0,
                clearcoat: 0.0,
                ior: 1.49,
            },
            Self::Glass => MaterialProperties {
                albedo: [0.94, 0.98, 0.99],
                roughness: 0.02,
                metallic: 0.0,
                clearcoat: 0.20,
                ior: 1.52,
            },
        }
    }
}

/// Studio HDRI environment and key/fill lighting rig configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentLightRig {
    pub name: String,
    pub hdri_exposure: f64,
    pub rotation_deg: f64,
    pub key_dir: [f64; 3],
    pub fill_intensity: f64,
}

impl Default for EnvironmentLightRig {
    fn default() -> Self {
        let key_dir = vec3::normalize([0.45, -0.55, 0.70], VEC_EPS).unwrap_or([0.0, 0.0, 1.0]);
        Self {
            name: "Studio Softbox".to_string(),
            hdri_exposure: 1.0,
            rotation_deg: 0.0,
            key_dir,
            fill_intensity: 0.35,
        }
    }
}

impl EnvironmentLightRig {
    /// Construct and validate an environment lighting rig, normalizing `key_dir`.
    ///
    /// Example: `let rig = EnvironmentLightRig::new("Showroom", 1.2, 45.0, [1.0, -1.0, 1.0], 0.4)?;`
    pub fn new(
        name: impl Into<String>,
        hdri_exposure: f64,
        rotation_deg: f64,
        key_dir: [f64; 3],
        fill_intensity: f64,
    ) -> Result<Self, StudioError> {
        let clean_name = name.into().trim().to_string();
        if clean_name.is_empty() {
            return Err(StudioError::EmptyName { kind: "light rig" });
        }
        validate_finite_vec3("key_dir", key_dir)?;
        let unit_key =
            vec3::normalize(key_dir, VEC_EPS).ok_or_else(|| StudioError::InvalidParameter {
                name: "key_dir",
                detail: format!("key light direction {key_dir:?} must be non-zero"),
            })?;
        if !hdri_exposure.is_finite() || hdri_exposure < 0.0 {
            return Err(StudioError::InvalidParameter {
                name: "hdri_exposure",
                detail: format!("got {hdri_exposure}, expected finite value >= 0.0"),
            });
        }
        if !rotation_deg.is_finite() {
            return Err(StudioError::InvalidParameter {
                name: "rotation_deg",
                detail: format!("got {rotation_deg}, expected finite value"),
            });
        }
        if !fill_intensity.is_finite() || fill_intensity < 0.0 {
            return Err(StudioError::InvalidParameter {
                name: "fill_intensity",
                detail: format!("got {fill_intensity}, expected finite value >= 0.0"),
            });
        }
        Ok(Self {
            name: clean_name,
            hdri_exposure,
            rotation_deg,
            key_dir: unit_key,
            fill_intensity,
        })
    }
}

/// Unified serializable Studio shell state (layers, bookmarks, diagnostic shader, material, lighting, display toggles).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudioShellState {
    pub layers: DisplayLayerManager,
    pub bookmarks: BookmarkManager,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnostic_shader: Option<DiagnosticShaderMode>,
    pub material_preset: StudioMaterialPreset,
    pub light_rig: EnvironmentLightRig,
    pub show_cvs: bool,
    pub show_hulls: bool,
    pub show_grid: bool,
}

impl Default for StudioShellState {
    fn default() -> Self {
        Self {
            layers: DisplayLayerManager::default(),
            bookmarks: BookmarkManager::default(),
            diagnostic_shader: None,
            material_preset: StudioMaterialPreset::default(),
            light_rig: EnvironmentLightRig::default(),
            show_cvs: false,
            show_hulls: false,
            show_grid: true,
        }
    }
}

impl StudioShellState {
    /// Serialize the complete Studio shell state to pretty JSON.
    pub fn to_json(&self) -> Result<String, StudioError> {
        serde_json::to_string_pretty(self).map_err(|err| StudioError::Serialization {
            detail: err.to_string(),
        })
    }

    /// Deserialize a Studio shell state from JSON.
    pub fn from_json(json: &str) -> Result<Self, StudioError> {
        serde_json::from_str(json).map_err(|err| StudioError::Serialization {
            detail: err.to_string(),
        })
    }
}
