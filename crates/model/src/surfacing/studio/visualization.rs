// SPDX-License-Identifier: GPL-2.0-only
//! Camera bookmarks, turntable orbital animation, studio material presets,
//! environment light rigs, and unified `StudioShellState` persistence (#4260).

use super::{DisplayLayerManager, StudioError};
use crate::surfacing::diagnostics::DiagnosticShaderMode;
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

const VEC_EPS: f64 = 1e-12;
const MIN_FOV_DEG: f64 = 1.0;
const MAX_FOV_DEG: f64 = 179.0;

/// Saved perspective camera bookmark for Studio visualization workflows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraBookmark {
    pub name: String,
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub fov_deg: f64,
}

impl CameraBookmark {
    /// Construct and validate a camera bookmark, normalizing its `up` vector.
    ///
    /// Example: `let cam = CameraBookmark::new("Front", [0.0, -10.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], 35.0)?;`
    pub fn new(
        name: impl Into<String>,
        eye: [f64; 3],
        target: [f64; 3],
        up: [f64; 3],
        fov_deg: f64,
    ) -> Result<Self, StudioError> {
        let clean_name = name.into().trim().to_string();
        if clean_name.is_empty() {
            return Err(StudioError::EmptyName {
                kind: "camera bookmark",
            });
        }
        validate_finite_vec3("eye", eye)?;
        validate_finite_vec3("target", target)?;
        validate_finite_vec3("up", up)?;
        if vec3::dist(eye, target) <= VEC_EPS {
            return Err(StudioError::InvalidCamera {
                reason: format!("eye {eye:?} and target {target:?} must be distinct"),
            });
        }
        let unit_up = vec3::normalize(up, VEC_EPS).ok_or_else(|| StudioError::InvalidCamera {
            reason: format!("up vector {up:?} must be non-zero"),
        })?;
        if !fov_deg.is_finite() || !(MIN_FOV_DEG..=MAX_FOV_DEG).contains(&fov_deg) {
            return Err(StudioError::InvalidCamera {
                reason: format!(
                    "fov_deg {fov_deg} out of valid range [{MIN_FOV_DEG}, {MAX_FOV_DEG}]"
                ),
            });
        }
        Ok(Self {
            name: clean_name,
            eye,
            target,
            up: unit_up,
            fov_deg,
        })
    }
}

/// Collection of named camera bookmarks with smoothstep interpolation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkManager {
    bookmarks: BTreeMap<String, CameraBookmark>,
}

impl BookmarkManager {
    /// Create an empty camera bookmark manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Save or replace a validated camera bookmark by name.
    ///
    /// Example: `mgr.save(cam)?;`
    pub fn save(&mut self, bookmark: CameraBookmark) -> Result<(), StudioError> {
        let validated = CameraBookmark::new(
            bookmark.name,
            bookmark.eye,
            bookmark.target,
            bookmark.up,
            bookmark.fov_deg,
        )?;
        self.bookmarks.insert(validated.name.clone(), validated);
        Ok(())
    }

    /// Retrieve a saved camera bookmark by name.
    pub fn restore(&self, name: &str) -> Option<&CameraBookmark> {
        self.bookmarks.get(name)
    }

    /// Delete and return a saved camera bookmark by name.
    pub fn delete(&mut self, name: &str) -> Option<CameraBookmark> {
        self.bookmarks.remove(name)
    }

    /// Number of stored bookmarks.
    pub fn len(&self) -> usize {
        self.bookmarks.len()
    }

    /// Returns `true` when no bookmarks are stored.
    pub fn is_empty(&self) -> bool {
        self.bookmarks.is_empty()
    }

    /// Sorted list of saved bookmark names.
    pub fn names(&self) -> Vec<&str> {
        self.bookmarks.keys().map(String::as_str).collect()
    }

    /// Smoothstep-interpolate (`s = 3t^2 - 2t^3`) between two saved bookmarks for `t` in `[0, 1]`.
    ///
    /// Example: `let mid = mgr.interpolate("Front", "Side", 0.5)?;`
    pub fn interpolate(
        &self,
        from_name: &str,
        to_name: &str,
        t: f64,
    ) -> Result<CameraBookmark, StudioError> {
        if !t.is_finite() || !(0.0..=1.0).contains(&t) {
            return Err(StudioError::InvalidParameter {
                name: "t",
                detail: format!("got {t}, expected finite value in [0.0, 1.0]"),
            });
        }
        let from = self
            .restore(from_name)
            .ok_or_else(|| StudioError::BookmarkNotFound {
                name: from_name.to_string(),
            })?;
        let to = self
            .restore(to_name)
            .ok_or_else(|| StudioError::BookmarkNotFound {
                name: to_name.to_string(),
            })?;
        let s = smoothstep(t);
        let eye = vec3::lerp(from.eye, to.eye, s);
        let target = vec3::lerp(from.target, to.target, s);
        let raw_up = vec3::lerp(from.up, to.up, s);
        let up = vec3::normalize(raw_up, VEC_EPS).unwrap_or(from.up);
        let fov_deg = from.fov_deg + (to.fov_deg - from.fov_deg) * s;
        Ok(CameraBookmark {
            name: format!("{from_name}->{to_name}@{t:.3}"),
            eye,
            target,
            up,
            fov_deg,
        })
    }
}

/// Orbital turntable animation specification for Studio presentations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurntableAnimationSpec {
    pub center: [f64; 3],
    pub axis: [f64; 3],
    pub duration_sec: f64,
    pub fps: f64,
    pub revolutions: f64,
}

impl TurntableAnimationSpec {
    /// Construct and validate a turntable animation specification.
    ///
    /// Example: `let spec = TurntableAnimationSpec::new([0.0; 3], [0.0, 0.0, 1.0], 4.0, 30.0, 1.0)?;`
    pub fn new(
        center: [f64; 3],
        axis: [f64; 3],
        duration_sec: f64,
        fps: f64,
        revolutions: f64,
    ) -> Result<Self, StudioError> {
        validate_finite_vec3("center", center)?;
        validate_finite_vec3("axis", axis)?;
        let unit_axis =
            vec3::normalize(axis, VEC_EPS).ok_or_else(|| StudioError::InvalidParameter {
                name: "axis",
                detail: format!("turntable axis {axis:?} must be non-zero"),
            })?;
        if !duration_sec.is_finite() || duration_sec <= 0.0 {
            return Err(StudioError::InvalidParameter {
                name: "duration_sec",
                detail: format!("got {duration_sec}, expected finite value > 0"),
            });
        }
        if !fps.is_finite() || fps <= 0.0 {
            return Err(StudioError::InvalidParameter {
                name: "fps",
                detail: format!("got {fps}, expected finite value > 0"),
            });
        }
        if !revolutions.is_finite() {
            return Err(StudioError::InvalidParameter {
                name: "revolutions",
                detail: format!("got {revolutions}, expected finite value"),
            });
        }
        Ok(Self {
            center,
            axis: unit_axis,
            duration_sec,
            fps,
            revolutions,
        })
    }

    /// Total discrete frame count for the animation (`>= 1`).
    pub fn total_frames(&self) -> usize {
        (self.duration_sec * self.fps).round().max(1.0) as usize
    }

    /// Compute the exact orbital camera eye position at `frame_index` via Rodrigues' rotation.
    ///
    /// Example: `let eye = spec.sample_turntable_frame([10.0, 0.0, 2.0], 30)?;`
    pub fn sample_turntable_frame(
        &self,
        base_eye: [f64; 3],
        frame_index: usize,
    ) -> Result<[f64; 3], StudioError> {
        validate_finite_vec3("base_eye", base_eye)?;
        let unit_axis =
            vec3::normalize(self.axis, VEC_EPS).ok_or_else(|| StudioError::InvalidParameter {
                name: "axis",
                detail: format!("turntable axis {:?} must be non-zero", self.axis),
            })?;
        let total = self.total_frames() as f64;
        let theta = TAU * self.revolutions * (frame_index as f64 / total);
        let offset = vec3::sub(base_eye, self.center);
        let rotated = rotate_around_unit_axis(offset, unit_axis, theta);
        Ok(vec3::add(self.center, rotated))
    }
}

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

fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn rotate_around_unit_axis(v: [f64; 3], k: [f64; 3], theta: f64) -> [f64; 3] {
    let (sin_t, cos_t) = theta.sin_cos();
    let term1 = vec3::scale(v, cos_t);
    let term2 = vec3::scale(vec3::cross(k, v), sin_t);
    let term3 = vec3::scale(k, vec3::dot(k, v) * (1.0 - cos_t));
    vec3::add(vec3::add(term1, term2), term3)
}

fn validate_finite_vec3(name: &'static str, v: [f64; 3]) -> Result<(), StudioError> {
    if v.iter().any(|c| !c.is_finite()) {
        return Err(StudioError::InvalidParameter {
            name,
            detail: format!("got {v:?}, expected finite coordinates"),
        });
    }
    Ok(())
}
