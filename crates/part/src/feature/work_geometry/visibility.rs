// SPDX-License-Identifier: GPL-2.0-only
use super::WorkGeometryDefinition;
use crate::feature::{AuthoredFeature, FeatureId, FeatureSequence, FeatureSequenceError};

impl AuthoredFeature<WorkGeometryDefinition> {
    /// Inspect viewport visibility independently of construction state; example: `datum.is_visible()`.
    pub fn is_visible(&self) -> bool {
        self.datum_visible
    }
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
}
