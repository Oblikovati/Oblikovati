// SPDX-License-Identifier: GPL-2.0-only
//! The cameras that a document keeps under a name, in the root section `namedViews` (#4405).

use crate::{PackageCodecError, RawDocumentPackage};
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_foundation::{NamedViewCamera, NamedViews};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;

const SECTION: &str = "namedViews";

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredNamedView {
    name: String,
    eye: [f64; 3],
    target: [f64; 3],
    up: [f64; 3],
    fov: f64,
    projection: i32,
}

impl StoredNamedView {
    fn new((name, camera): (&str, NamedViewCamera)) -> Self {
        Self {
            name: name.into(),
            eye: camera.eye,
            target: camera.target,
            up: camera.up,
            fov: camera.fov,
            projection: camera.projection.0,
        }
    }

    fn camera(&self) -> NamedViewCamera {
        NamedViewCamera {
            eye: self.eye,
            target: self.target,
            up: self.up,
            fov: self.fov,
            projection: ProjectionTypeEnum(self.projection),
        }
    }
}

fn codec_err(cause: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!("{SECTION}: {cause}"))
}

impl RawDocumentPackage {
    /// The cameras of the file; a file without the section has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentKind;
    /// use oblikovati_storage::RawDocumentPackage;
    /// let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    /// assert_eq!(pkg.read_named_views().unwrap().entries().count(), 0);
    /// ```
    pub fn read_named_views(&self) -> Result<NamedViews, PackageCodecError> {
        let mut views = NamedViews::default();
        let section = self.root().get(SECTION).filter(|it| !it.is_null());
        let Some(section) = section else {
            return Ok(views);
        };
        let stored: Vec<StoredNamedView> =
            serde_yaml_ng::from_value(section.clone()).map_err(codec_err)?;
        for view in stored {
            let kept = views.capture(&view.name, view.camera());
            kept.map_err(codec_err)?;
        }
        Ok(views)
    }

    /// Store the cameras. Without a camera the section goes away, thus a deleted one stays deleted.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentKind, NamedViews};
    /// use oblikovati_storage::RawDocumentPackage;
    /// let mut pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    /// pkg.write_named_views(&NamedViews::default()).unwrap();
    /// assert!(pkg.section("namedViews").is_none());
    /// ```
    pub fn write_named_views(&mut self, views: &NamedViews) -> Result<(), PackageCodecError> {
        let stored: Vec<_> = views.entries().map(StoredNamedView::new).collect();
        if stored.is_empty() {
            self.root_mut().remove(SECTION);
            return Ok(());
        }
        let section: Value = serde_yaml_ng::to_value(stored).map_err(codec_err)?;
        self.root_mut().insert(SECTION.into(), section);
        Ok(())
    }
}

#[cfg(test)]
#[path = "named_views_tests.rs"]
mod tests;
