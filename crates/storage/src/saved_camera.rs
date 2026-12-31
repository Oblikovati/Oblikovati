// SPDX-License-Identifier: GPL-2.0-only
//! Persisted viewport camera codec stored under `displaySettings.camera`.

use crate::{PackageCodecError, RawDocumentPackage};
use oblikovati_api::types::{
    ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
    PartDesignViewCamera, ProjectionTypeEnum,
};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

pub(crate) const DISPLAY_SETTINGS_SECTION: &str = "displaySettings";
const CAMERA_KEY: &str = "camera";
const CAMERA_VEC_NORM_SQ_MIN: f64 = 1.0e-18; // tol:camera-basis minimum squared vector norm

/// Persisted viewport camera frame saved with a 3D document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedDocumentCamera {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub scale: f64,
    pub near: f64,
    pub far: f64,
    pub projection: ProjectionTypeEnum,
}

impl SavedDocumentCamera {
    /// Convert a validated part design-view camera into a persisted document camera.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PartDesignViewCamera, Point, Vector};
    /// use oblikovati_storage::SavedDocumentCamera;
    /// let p = PartDesignViewCamera {
    ///     eye: Point { x: 10.0, y: 10.0, z: 10.0 },
    ///     target: Point { x: 0.0, y: 0.0, z: 0.0 },
    ///     up: Vector { x: 0.0, y: 1.0, z: 0.0 },
    ///     scale: 15.0, near: 0.1, far: 100.0, projection: ORTHOGRAPHIC_PROJECTION,
    /// };
    /// let saved = SavedDocumentCamera::from_part_view_camera(&p).unwrap();
    /// assert_eq!(saved.eye, [10.0, 10.0, 10.0]);
    /// ```
    pub fn from_part_view_camera(camera: &PartDesignViewCamera) -> Result<Self, PackageCodecError> {
        let saved = Self {
            eye: [camera.eye.x, camera.eye.y, camera.eye.z],
            target: [camera.target.x, camera.target.y, camera.target.z],
            up: [camera.up.x, camera.up.y, camera.up.z],
            scale: camera.scale,
            near: camera.near,
            far: camera.far,
            projection: camera.projection,
        };
        saved.validate()?;
        Ok(saved)
    }

    /// Resolve the initial camera for an opened document: prefer a valid persisted
    /// `displaySettings.camera`, otherwise fall back to the active part design-view camera.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PartDesignViewCamera, Point, Vector};
    /// use oblikovati_storage::SavedDocumentCamera;
    /// let fallback = PartDesignViewCamera {
    ///     eye: Point { x: 10.0, y: 10.0, z: 10.0 },
    ///     target: Point { x: 0.0, y: 0.0, z: 0.0 },
    ///     up: Vector { x: 0.0, y: 1.0, z: 0.0 },
    ///     scale: 15.0, near: 0.1, far: 100.0, projection: ORTHOGRAPHIC_PROJECTION,
    /// };
    /// assert!(SavedDocumentCamera::resolve_opened(None, Some(&fallback)).is_some());
    /// assert_eq!(SavedDocumentCamera::resolve_opened(None, None), None);
    /// ```
    pub fn resolve_opened(
        persisted: Option<Self>,
        fallback_part_camera: Option<&PartDesignViewCamera>,
    ) -> Option<Self> {
        if let Some(camera) = persisted.filter(|cam| cam.validate().is_ok()) {
            return Some(camera);
        }
        fallback_part_camera.and_then(|cam| Self::from_part_view_camera(cam).ok())
    }

    /// Validate that every scalar, basis vector, and projection value is usable for rendering.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::ORTHOGRAPHIC_PROJECTION;
    /// use oblikovati_storage::SavedDocumentCamera;
    /// let cam = SavedDocumentCamera {
    ///     eye: [10.0, 10.0, 10.0], target: [0.0, 0.0, 0.0], up: [0.0, 1.0, 0.0],
    ///     scale: 15.0, near: 0.1, far: 100.0, projection: ORTHOGRAPHIC_PROJECTION,
    /// };
    /// assert!(cam.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), PackageCodecError> {
        if !valid_scalars(self) || !valid_basis(self) {
            return Err(PackageCodecError(format!(
                "saved camera {self:?}: expected finite non-degenerate pose, bounds, and projection"
            )));
        }
        Ok(())
    }
}

impl RawDocumentPackage {
    /// Read the persisted viewport camera from `displaySettings.camera`, if present.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentKind;
    /// use oblikovati_storage::RawDocumentPackage;
    /// let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    /// assert_eq!(pkg.restore_saved_camera().unwrap(), None);
    /// ```
    pub fn restore_saved_camera(&self) -> Result<Option<SavedDocumentCamera>, PackageCodecError> {
        let Some(display) = self.section(DISPLAY_SETTINGS_SECTION) else {
            return Ok(None);
        };
        decode_saved_camera_section(display)
    }

    /// Store or remove `displaySettings.camera` while preserving sibling display settings.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::ORTHOGRAPHIC_PROJECTION;
    /// use oblikovati_foundation::DocumentKind;
    /// use oblikovati_storage::{RawDocumentPackage, SavedDocumentCamera};
    /// let cam = SavedDocumentCamera {
    ///     eye: [10.0, 10.0, 10.0], target: [0.0, 0.0, 0.0], up: [0.0, 1.0, 0.0],
    ///     scale: 15.0, near: 0.1, far: 100.0, projection: ORTHOGRAPHIC_PROJECTION,
    /// };
    /// let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1")
    ///     .with_saved_camera(Some(&cam)).unwrap();
    /// assert_eq!(pkg.restore_saved_camera().unwrap(), Some(cam));
    /// ```
    pub fn with_saved_camera(
        &self,
        camera: Option<&SavedDocumentCamera>,
    ) -> Result<Self, PackageCodecError> {
        let mut next = self.clone();
        write_saved_camera_section(next.root_mut(), camera)?;
        Ok(next)
    }
}

/// Decode `camera` from a `displaySettings` YAML section value; `Value::Null` has no camera.
fn decode_saved_camera_section(
    display_settings: &Value,
) -> Result<Option<SavedDocumentCamera>, PackageCodecError> {
    if display_settings.is_null() {
        return Ok(None);
    }
    let mapping = display_settings.as_mapping().ok_or_else(|| {
        PackageCodecError(format!(
            "{DISPLAY_SETTINGS_SECTION} {display_settings:?}: expected a YAML mapping"
        ))
    })?;
    let Some(raw) = mapping.get(CAMERA_KEY).filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    decode_camera_value(raw).map(Some)
}

fn decode_camera_value(raw: &Value) -> Result<SavedDocumentCamera, PackageCodecError> {
    let camera: SavedDocumentCamera = serde_yaml_ng::from_value(raw.clone()).map_err(|err| {
        PackageCodecError(format!(
            "{DISPLAY_SETTINGS_SECTION}.{CAMERA_KEY}: expected a valid saved camera: {err}"
        ))
    })?;
    camera.validate()?;
    Ok(camera)
}

/// Write or clear `displaySettings.camera` in `root`, preserving sibling keys.
///
/// # Example
/// ```
/// use oblikovati_storage::write_saved_camera_section;
/// let mut root = serde_yaml_ng::Mapping::new();
/// write_saved_camera_section(&mut root, None).unwrap();
/// assert!(root.is_empty());
/// ```
pub fn write_saved_camera_section(
    root: &mut Mapping,
    camera: Option<&SavedDocumentCamera>,
) -> Result<(), PackageCodecError> {
    let encoded = camera.map(encode_camera_value).transpose()?;
    write_display_setting(root, CAMERA_KEY, encoded)
}

fn encode_camera_value(camera: &SavedDocumentCamera) -> Result<Value, PackageCodecError> {
    camera.validate()?;
    serde_yaml_ng::to_value(camera)
        .map_err(|err| PackageCodecError(format!("encode saved camera {camera:?}: {err}")))
}

/// Write or remove one display setting; the other settings stay as they are.
pub(crate) fn write_display_setting(
    root: &mut Mapping,
    key: &str,
    setting: Option<Value>,
) -> Result<(), PackageCodecError> {
    let mut display = existing_display_mapping(root)?;
    match setting {
        Some(setting) => drop(display.insert(key.into(), setting)),
        None => drop(display.remove(key)),
    }
    if display.is_empty() {
        root.remove(DISPLAY_SETTINGS_SECTION);
    } else {
        root.insert(DISPLAY_SETTINGS_SECTION.into(), Value::Mapping(display));
    }
    Ok(())
}

fn existing_display_mapping(root: &Mapping) -> Result<Mapping, PackageCodecError> {
    match root.get(DISPLAY_SETTINGS_SECTION) {
        None | Some(Value::Null) => Ok(Mapping::new()),
        Some(Value::Mapping(map)) => Ok(map.clone()),
        Some(other) => Err(PackageCodecError(format!(
            "{DISPLAY_SETTINGS_SECTION} {other:?}: expected a YAML mapping"
        ))),
    }
}

fn valid_scalars(cam: &SavedDocumentCamera) -> bool {
    let proj = cam.projection;
    let supported_projection = proj == ORTHOGRAPHIC_PROJECTION
        || proj == PERSPECTIVE_PROJECTION
        || proj == PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION;
    [cam.scale, cam.near, cam.far].iter().all(|v| v.is_finite())
        && cam.scale > 0.0
        && cam.near > 0.0
        && cam.far > cam.near
        && supported_projection
}

fn valid_basis(cam: &SavedDocumentCamera) -> bool {
    let finite = cam
        .eye
        .iter()
        .chain(&cam.target)
        .chain(&cam.up)
        .all(|v| v.is_finite());
    let dir = std::array::from_fn(|i| cam.target[i] - cam.eye[i]);
    let (dir_sq, up_sq) = (dot(dir, dir), dot(cam.up, cam.up));
    if !finite || dir_sq <= CAMERA_VEC_NORM_SQ_MIN || up_sq <= CAMERA_VEC_NORM_SQ_MIN {
        return false;
    }
    let cross = cross_product(dir, cam.up);
    dot(cross, cross) > CAMERA_VEC_NORM_SQ_MIN * dir_sq * up_sq
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross_product(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
