// SPDX-License-Identifier: GPL-2.0-only
//! Private `.opd` persistence codec facade owned by `oblikovati-sketch` (`model.planarSketches`,
//! legacy `model.sketches` import candidate, and `sketchSettings`).

mod legacy_sketch;
mod settings;
mod sketches;

pub use legacy_sketch::LegacySketchCandidate;
pub use sketches::RestoredDocumentSketches;

use crate::{
    document_sketch::DocumentSketches,
    reservations::{SketchDimensionNameReservations, SketchReservationMarks},
};
use oblikovati_api::types::SketchSettings;
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};

/// Service facade encoding and restoring canonical `.opd` sketch sections on [`RawDocumentPackage`].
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

    /// Restore schema-3 `model.planarSketches` and permanent reservation allocators.
    pub fn restore_sketches(
        package: &RawDocumentPackage,
    ) -> Result<RestoredDocumentSketches, PackageCodecError> {
        sketches::restore_sketches(package)
    }

    /// Write `model.planarSketches` with monotonic high-water marks without dropping other sections.
    pub fn with_sketches(
        package: &RawDocumentPackage,
        value: &DocumentSketches,
        sketch_high_water: u64,
        entity_high_water: u64,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        sketches::with_sketches(package, value, sketch_high_water, entity_high_water)
    }

    /// Write `model.planarSketches` with explicit permanent reservation marks.
    pub fn with_sketch_reservations(
        package: &RawDocumentPackage,
        value: &DocumentSketches,
        marks: SketchReservationMarks,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        sketches::with_sketch_reservations(package, value, marks)
    }

    /// Write the next dimension names into a package that has the sketches already. A name that a
    /// deleted dimension had thus stays used after the document is opened again.
    /// Example: `SketchCodec::with_dimension_names(&package, &names)?` when `d3` was deleted; the next name is then `d4`.
    pub fn with_dimension_names(
        package: &RawDocumentPackage,
        names: &SketchDimensionNameReservations,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        sketches::with_dimension_names(package, names)
    }

    /// Convert supported legacy `model.sketches` without mutating or adopting the source package.
    pub fn prepare_legacy_sketch_candidate(
        package: &RawDocumentPackage,
    ) -> Result<LegacySketchCandidate, PackageCodecError> {
        legacy_sketch::prepare_legacy_sketch_candidate(package)
    }
}
