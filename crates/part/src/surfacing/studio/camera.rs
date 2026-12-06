// SPDX-License-Identifier: GPL-2.0-only
//! Camera bookmarks unified with document `NamedViews` and turntable orbital animation (#4260).

use super::StudioError;
use crate::named_view::{NamedViewCamera, NamedViews};
use crate::vec3;
use oblikovati_api::types::{PERSPECTIVE_PROJECTION, ProjectionTypeEnum};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

const VEC_EPS: f64 = 1e-12;
const MIN_FOV_DEG: f64 = 1.0;
const MAX_FOV_DEG: f64 = 179.0;

fn default_projection_type() -> ProjectionTypeEnum {
    PERSPECTIVE_PROJECTION
}

mod projection_serde {
    use super::*;

    pub fn serialize<S: Serializer>(
        value: &ProjectionTypeEnum,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(value.0)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<ProjectionTypeEnum, D::Error> {
        i32::deserialize(deserializer).map(ProjectionTypeEnum)
    }
}

/// Saved camera bookmark for Studio visualization workflows, convertible to/from `NamedViewCamera`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraBookmark {
    pub name: String,
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub fov_deg: f64,
    #[serde(default = "default_projection_type", with = "projection_serde")]
    pub projection: ProjectionTypeEnum,
}

impl CameraBookmark {
    /// Construct and validate a perspective camera bookmark, normalizing its `up` vector.
    ///
    /// Example: `let cam = CameraBookmark::new("Front", [0.0, -10.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], 35.0)?;`
    pub fn new(
        name: impl Into<String>,
        eye: [f64; 3],
        target: [f64; 3],
        up: [f64; 3],
        fov_deg: f64,
    ) -> Result<Self, StudioError> {
        Self::with_projection(name, eye, target, up, fov_deg, PERSPECTIVE_PROJECTION)
    }

    /// Construct and validate a camera bookmark with an explicit `ProjectionTypeEnum`.
    pub fn with_projection(
        name: impl Into<String>,
        eye: [f64; 3],
        target: [f64; 3],
        up: [f64; 3],
        fov_deg: f64,
        projection: ProjectionTypeEnum,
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
            projection,
        })
    }

    /// Build a Studio camera bookmark from a persisted document `NamedViewCamera`.
    ///
    /// Converts `NamedViewCamera.fov` (radians) to degrees and preserves `projection`.
    pub fn from_named_view(
        name: impl Into<String>,
        camera: NamedViewCamera,
    ) -> Result<Self, StudioError> {
        camera
            .validate()
            .map_err(|reason| StudioError::InvalidCamera { reason })?;
        Self::with_projection(
            name,
            camera.eye,
            camera.target,
            camera.up,
            camera.fov.to_degrees(),
            camera.projection,
        )
    }

    /// Convert this bookmark into a validated document `NamedViewCamera` (radians + projection).
    pub fn to_named_view(&self) -> Result<NamedViewCamera, StudioError> {
        let camera = NamedViewCamera {
            eye: self.eye,
            target: self.target,
            up: self.up,
            fov: self.fov_deg.to_radians(),
            projection: self.projection,
        };
        camera
            .validate()
            .map_err(|reason| StudioError::InvalidCamera { reason })?;
        Ok(camera)
    }
}

/// Collection of named camera bookmarks with smoothstep interpolation and `NamedViews` unification.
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

    /// Populate a bookmark manager from persisted document `NamedViews`.
    pub fn from_named_views(views: &NamedViews) -> Result<Self, StudioError> {
        let mut mgr = Self::new();
        for (name, camera) in views.entries() {
            mgr.save(CameraBookmark::from_named_view(name, camera)?)?;
        }
        Ok(mgr)
    }

    /// Persist all bookmarks into a document's `NamedViews` store.
    pub fn sync_to_named_views(&self, views: &mut NamedViews) -> Result<(), StudioError> {
        for bookmark in self.bookmarks.values() {
            let camera = bookmark.to_named_view()?;
            views
                .capture(&bookmark.name, camera)
                .map_err(|reason| StudioError::InvalidCamera { reason })?;
        }
        Ok(())
    }

    /// Save or replace a validated camera bookmark by name.
    ///
    /// Example: `mgr.save(cam)?;`
    pub fn save(&mut self, bookmark: CameraBookmark) -> Result<(), StudioError> {
        let validated = CameraBookmark::with_projection(
            bookmark.name,
            bookmark.eye,
            bookmark.target,
            bookmark.up,
            bookmark.fov_deg,
            bookmark.projection,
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
        validate_unit_t(t)?;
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
        let projection = if t < 0.5 {
            from.projection
        } else {
            to.projection
        };
        Ok(CameraBookmark {
            name: format!("{from_name}->{to_name}@{t:.3}"),
            eye,
            target,
            up,
            fov_deg,
            projection,
        })
    }
}

/// Smoothstep-interpolate directly between two persisted document `NamedViews`, preserving projection.
pub fn interpolate_named_views(
    views: &NamedViews,
    from_name: &str,
    to_name: &str,
    t: f64,
) -> Result<NamedViewCamera, StudioError> {
    validate_unit_t(t)?;
    let from = views
        .get(from_name)
        .ok_or_else(|| StudioError::BookmarkNotFound {
            name: from_name.to_string(),
        })?;
    let to = views
        .get(to_name)
        .ok_or_else(|| StudioError::BookmarkNotFound {
            name: to_name.to_string(),
        })?;
    let s = smoothstep(t);
    let eye = vec3::lerp(from.eye, to.eye, s);
    let target = vec3::lerp(from.target, to.target, s);
    let raw_up = vec3::lerp(from.up, to.up, s);
    let up = vec3::normalize(raw_up, VEC_EPS).unwrap_or(from.up);
    let fov = from.fov + (to.fov - from.fov) * s;
    let projection = if t < 0.5 {
        from.projection
    } else {
        to.projection
    };
    let camera = NamedViewCamera {
        eye,
        target,
        up,
        fov,
        projection,
    };
    camera
        .validate()
        .map_err(|reason| StudioError::InvalidCamera { reason })?;
    Ok(camera)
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

    /// Orbit a persisted document `NamedViewCamera` at `frame_index`, preserving projection and FOV.
    pub fn sample_named_view_frame(
        &self,
        base: NamedViewCamera,
        frame_index: usize,
    ) -> Result<NamedViewCamera, StudioError> {
        base.validate()
            .map_err(|reason| StudioError::InvalidCamera { reason })?;
        let eye = self.sample_turntable_frame(base.eye, frame_index)?;
        let frame = NamedViewCamera { eye, ..base };
        frame
            .validate()
            .map_err(|reason| StudioError::InvalidCamera { reason })?;
        Ok(frame)
    }
}

fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn validate_unit_t(t: f64) -> Result<(), StudioError> {
    if !t.is_finite() || !(0.0..=1.0).contains(&t) {
        return Err(StudioError::InvalidParameter {
            name: "t",
            detail: format!("got {t}, expected finite value in [0.0, 1.0]"),
        });
    }
    Ok(())
}

fn rotate_around_unit_axis(v: [f64; 3], k: [f64; 3], theta: f64) -> [f64; 3] {
    let (sin_t, cos_t) = theta.sin_cos();
    let term1 = vec3::scale(v, cos_t);
    let term2 = vec3::scale(vec3::cross(k, v), sin_t);
    let term3 = vec3::scale(k, vec3::dot(k, v) * (1.0 - cos_t));
    vec3::add(vec3::add(term1, term2), term3)
}

pub(super) fn validate_finite_vec3(name: &'static str, v: [f64; 3]) -> Result<(), StudioError> {
    if v.iter().any(|c| !c.is_finite()) {
        return Err(StudioError::InvalidParameter {
            name,
            detail: format!("got {v:?}, expected finite coordinates"),
        });
    }
    Ok(())
}
