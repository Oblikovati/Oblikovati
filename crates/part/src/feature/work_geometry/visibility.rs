// SPDX-License-Identifier: GPL-2.0-only
use super::{WorkGeometryDefinition, WorkGeometryError, WorkGeometryKindMismatch};
use crate::feature::{AuthoredFeature, FeatureId, FeatureSequence, FeatureSequenceError};

impl AuthoredFeature<WorkGeometryDefinition> {
    /// Inspect viewport visibility independently of construction state; example: `datum.is_visible()`.
    pub fn is_visible(&self) -> bool {
        self.datum_visible
    }

    /// Whether the view shows the name of the datum (#4430); example: `datum.shows_name()`.
    pub fn shows_name(&self) -> bool {
        self.shows_name
    }

    pub(crate) fn validate_shown_name(&self) -> Result<(), WorkGeometryError> {
        match self.shows_name && !has_shown_name(&self.definition) {
            true => Err(WorkGeometryError::Kind(WorkGeometryKindMismatch {
                feature: self.id,
                expected: "a work plane, a work axis, or a work point with a shown name",
                actual: self.definition.kind(),
            })),
            false => Ok(()),
        }
    }
}

/// The view has a place for the name of these datums only.
fn has_shown_name(definition: &WorkGeometryDefinition) -> bool {
    matches!(definition.kind(), "work-plane" | "work-axis" | "work-point")
}
impl FeatureSequence<WorkGeometryDefinition> {
    /// Change only authored visibility; example: `datums.set_datum_visible(id, false)?`.
    pub fn set_datum_visible(
        &mut self,
        id: FeatureId,
        visible: bool,
    ) -> Result<(), FeatureSequenceError> {
        let position = self.position(id)?;
        let feature = &mut std::sync::Arc::make_mut(&mut self.features)[position];
        feature.datum_visible = visible;
        // The recipe of a coordinate system has its own flag, and the view needs both (#4432).
        if let WorkGeometryDefinition::Ucs(ucs) = &mut feature.definition {
            **ucs = ucs.with_visible(visible);
        }
        Ok(())
    }

    /// Show the name of a datum in the view, or hide it; example: `datums.set_shows_name(id, true)?`.
    pub fn set_shows_name(
        &mut self,
        id: FeatureId,
        shows_name: bool,
    ) -> Result<(), WorkGeometryError> {
        let position = self
            .position(id)
            .map_err(|_| WorkGeometryError::Unavailable {
                feature: id,
                expected: "a work feature with a name",
            })?;
        let mut edited = self.features[position].clone();
        edited.shows_name = shows_name;
        edited.validate_shown_name()?;
        std::sync::Arc::make_mut(&mut self.features)[position] = edited;
        Ok(())
    }
}

#[cfg(test)]
#[path = "visibility_tests.rs"]
mod tests;
