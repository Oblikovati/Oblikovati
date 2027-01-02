// SPDX-License-Identifier: GPL-2.0-only
//! The names and the values of sketch dimensions. New names are `d0`, `d1` and so on for each
//! sketch. A name is not used again after its dimension is deleted, because a formula or a note can
//! still refer to it.

use super::PartDocument;
use oblikovati_foundation::{Document, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketchId, SketchDimensionNameReservations};

impl PartDocument {
    /// The name that the next dimension of `sketch` gets; the name stays free.
    pub(super) fn next_dimension_name(
        &self,
        sketch: DocumentSketchId,
    ) -> Result<String, DomainError> {
        let mut names = self.extras.dimension_names.clone();
        self.take_name(&mut names, sketch)
    }

    /// Take the next name for a dimension of `sketch`.
    pub(super) fn reserve_dimension_name(
        &mut self,
        sketch: DocumentSketchId,
    ) -> Result<String, DomainError> {
        let mut names = std::mem::take(&mut self.extras.dimension_names);
        let name = self.take_name(&mut names, sketch);
        self.extras.dimension_names = names;
        name
    }

    /// Keep the names that dimensions of `live` had: an undone dimension does not free its name.
    pub(super) fn keep_dimension_names_of(&mut self, live: &Self) {
        let given = &live.extras.dimension_names;
        self.extras.dimension_names.keep_marks_of(given);
    }

    /// Refuse parameters that give a dimension a value which it cannot have: the sketch could not
    /// be solved or read again. A dimension that has such a value already does not block a change
    /// of the other parameters.
    pub(super) fn require_dimension_values(
        &self,
        changed: &ParameterSheet,
    ) -> Result<(), DomainError> {
        let sketches = self.sketches.sketches().iter();
        let mut good_now = sketches
            .map(|placed| placed.geometry())
            .filter(|sketch| sketch.require_dimension_values(&self.parameters).is_ok());
        good_now
            .try_for_each(|sketch| sketch.require_dimension_values(changed))
            .map_err(super::sketch_relations::invalid)
    }

    fn take_name(
        &self,
        names: &mut SketchDimensionNameReservations,
        sketch: DocumentSketchId,
    ) -> Result<String, DomainError> {
        let highest = self.base().reservations().high_water().max(sketch.0);
        let name = names.allocate(sketch, highest, &self.parameters);
        name.map_err(|cause| super::validation_err("name of a new dimension", cause))
    }
}
