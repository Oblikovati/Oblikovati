// SPDX-License-Identifier: GPL-2.0-only
//! What the view of a document shows in addition to its camera, under `displaySettings.viewOptics`.
//!
//! The values have a key beside the camera. Thus an application that does not know them still reads
//! the camera, and a file without them does not change (#4405).

use crate::{
    PackageCodecError, RawDocumentPackage,
    saved_camera::{DISPLAY_SETTINGS_SECTION, write_display_setting},
};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;

const OPTICS_KEY: &str = "viewOptics";

/// The groups of objects that a view does not show. They are not hidden in the document itself.
///
/// # Example
/// ```
/// let optics = oblikovati_storage::ViewOptics::default();
/// assert!(!optics.hidden.grid);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HiddenKinds {
    /// The bodies and the curves.
    pub model: bool,
    pub curves: bool,
    pub grid: bool,
    /// The work planes, axes, and points.
    pub construction: bool,
    /// The icons of the cameras of the document.
    pub cameras: bool,
}

impl HiddenKinds {
    fn is_none(&self) -> bool {
        *self == Self::default()
    }
}

/// Another scale in the vertical direction, the clipping planes, the Xray look, and the hidden
/// groups of one view.
///
/// # Example
/// ```
/// let usual = oblikovati_storage::ViewOptics::default();
/// assert!(usual.is_usual() && usual.scales.is_none());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ViewOptics {
    /// The horizontal and the vertical scale that the window shows now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scales: Option<[f64; 2]>,
    /// The last scales, for the command that shows them again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept_scales: Option<[f64; 2]>,
    /// The distances of the near and the far plane in centimeters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planes: Option<[f64; 2]>,
    /// How opaque the curves behind the faces are, from 0 to 1, while Xray is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xray: Option<f64>,
    #[serde(skip_serializing_if = "HiddenKinds::is_none")]
    pub hidden: HiddenKinds,
}

impl ViewOptics {
    /// The view shows only what its camera tells.
    ///
    /// Example: `ViewOptics::default().is_usual()` is true.
    pub fn is_usual(&self) -> bool {
        *self == Self::default()
    }

    fn validate(&self) -> Result<(), PackageCodecError> {
        let is_positive = |pair: [f64; 2]| pair.iter().all(|it| it.is_finite() && *it > 0.0);
        let scales = [self.scales, self.kept_scales];
        let has_scales = scales.into_iter().flatten().all(is_positive);
        let has_planes = self
            .planes
            .is_none_or(|it| is_positive(it) && it[0] < it[1]);
        let has_opacity = self.xray.is_none_or(|it| (0.0..=1.0).contains(&it));
        if has_scales && has_planes && has_opacity {
            return Ok(());
        }
        Err(PackageCodecError(format!(
            "view optics {self:?}: expected scales larger than zero, a far plane behind the \
             near plane, and an Xray opacity from 0 to 1"
        )))
    }
}

impl RawDocumentPackage {
    /// The scales and the clipping planes of the view. A file without them has the usual ones.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentKind;
    /// use oblikovati_storage::RawDocumentPackage;
    /// let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    /// assert!(pkg.restore_view_optics().unwrap().is_usual());
    /// ```
    pub fn restore_view_optics(&self) -> Result<ViewOptics, PackageCodecError> {
        let display = self.section(DISPLAY_SETTINGS_SECTION);
        let stored = display.and_then(|display| display.get(OPTICS_KEY));
        let Some(raw) = stored.filter(|raw| !raw.is_null()) else {
            return Ok(ViewOptics::default());
        };
        let read = serde_yaml_ng::from_value(raw.clone());
        let optics: ViewOptics = read.map_err(|err| {
            PackageCodecError(format!(
                "{DISPLAY_SETTINGS_SECTION}.{OPTICS_KEY} {raw:?}: expected view optics: {err}"
            ))
        })?;
        optics.validate().map(|()| optics)
    }

    /// Store the scales and the planes of the view; the usual ones remove the key.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentKind;
    /// use oblikovati_storage::{RawDocumentPackage, ViewOptics};
    /// let optics = ViewOptics { scales: Some([1.0, 5.0]), ..ViewOptics::default() };
    /// let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    /// let pkg = pkg.with_view_optics(&optics).unwrap();
    /// assert_eq!(pkg.restore_view_optics().unwrap(), optics);
    /// ```
    pub fn with_view_optics(&self, optics: &ViewOptics) -> Result<Self, PackageCodecError> {
        optics.validate()?;
        let encoded = (!optics.is_usual()).then(|| serde_yaml_ng::to_value(optics));
        let encoded: Option<Value> = encoded
            .transpose()
            .map_err(|err| PackageCodecError(format!("encode view optics {optics:?}: {err}")))?;
        let mut next = self.clone();
        write_display_setting(next.root_mut(), OPTICS_KEY, encoded)?;
        Ok(next)
    }
}

#[cfg(test)]
#[path = "view_optics_tests.rs"]
mod tests;
