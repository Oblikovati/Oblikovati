// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch::SketchCodec` for `model.planarSketches`.

use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::{document_sketch::DocumentSketches, history::SketchReservationMarks};
use oblikovati_sketch::SketchCodec;

pub use oblikovati_sketch::RestoredDocumentSketches;

impl DocumentPackage {
    /// Restore schema-3 `model.planarSketches` and permanent reservation allocators.
    pub fn restore_sketches(&self) -> Result<RestoredDocumentSketches, PackageCodecError> {
        SketchCodec::restore_sketches(&self.raw)
    }

    /// Capture sketches without dropping other model sections.
    pub fn with_sketches(
        &self,
        sketches: &DocumentSketches,
        sketch_high_water: u64,
        entity_high_water: u64,
    ) -> Result<Self, PackageCodecError> {
        let raw = SketchCodec::with_sketches(
            &self.raw,
            sketches,
            sketch_high_water,
            entity_high_water,
        )?;
        Ok(Self {
            raw,
            resources: self.resources.clone(),
        })
    }

    /// Capture sketches and explicit permanent reservation marks without dropping other sections.
    pub fn with_sketch_reservations(
        &self,
        sketches: &DocumentSketches,
        marks: SketchReservationMarks,
    ) -> Result<Self, PackageCodecError> {
        let raw = SketchCodec::with_sketch_reservations(&self.raw, sketches, marks)?;
        Ok(Self {
            raw,
            resources: self.resources.clone(),
        })
    }
}

#[allow(dead_code)]
pub(super) fn require_monotonic_mark(
    kind: &str,
    supplied: u64,
    retained: u64,
) -> Result<(), PackageCodecError> {
    if supplied < retained {
        return Err(PackageCodecError(format!(
            "{kind} reservation mark {supplied}: expected at least retained mark {retained}"
        )));
    }
    Ok(())
}
