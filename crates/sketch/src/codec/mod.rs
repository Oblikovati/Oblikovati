// SPDX-License-Identifier: GPL-2.0-only
//! Private `.opd` persistence codec facade owned by `oblikovati-sketch`.

mod settings;

use crate::document::DocumentSketches;
use oblikovati_api::types::SketchSettings;
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};

const SKETCHES_SECTION_KEY: &str = "oblikovatiSketches";

/// Service facade encoding and restoring sketch sections on [`RawDocumentPackage`].
pub struct SketchCodec;

impl SketchCodec {
    /// Restore explicit `sketchSettings`, keeping absent/null distinct from document defaults.
    pub fn restore_sketch_settings(
        package: &RawDocumentPackage,
    ) -> Result<Option<SketchSettings>, PackageCodecError> {
        settings::restore_sketch_settings(package)
    }

    /// Replace `sketchSettings` while preserving extension fields and unrelated sections.
    pub fn with_sketch_settings(
        package: &RawDocumentPackage,
        value: Option<&SketchSettings>,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        settings::with_sketch_settings(package, value)
    }

    /// Restore a [`DocumentSketches`] aggregate from the package's sketch section.
    pub fn restore_sketches(
        package: &RawDocumentPackage,
    ) -> Result<DocumentSketches, PackageCodecError> {
        let mut restored = match package
            .root()
            .get(SKETCHES_SECTION_KEY)
            .filter(|v| !v.is_null())
        {
            Some(section) => serde_yaml_ng::from_value(section.clone()).map_err(|err| {
                PackageCodecError(format!("{SKETCHES_SECTION_KEY} decode failed: {err}"))
            })?,
            None => DocumentSketches::default(),
        };
        restored.set_settings(Self::restore_sketch_settings(package)?);
        Ok(restored)
    }

    /// Write a [`DocumentSketches`] aggregate and its explicit `sketchSettings` into a package.
    pub fn with_sketches(
        package: &RawDocumentPackage,
        sketches: &DocumentSketches,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        let mut updated = Self::with_sketch_settings(package, sketches.explicit_settings())?;
        let encoded = serde_yaml_ng::to_value(sketches).map_err(|err| {
            PackageCodecError(format!("{SKETCHES_SECTION_KEY} encode failed: {err}"))
        })?;
        updated
            .root_mut()
            .insert(SKETCHES_SECTION_KEY.into(), encoded);
        Ok(updated)
    }
}
