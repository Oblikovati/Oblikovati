// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentEditHistory, DocumentSnapshot, HistoryError, RecipeReservations, sketch_ids};
use crate::{feature::FeatureId, identity::RecipeIdError};

impl RecipeReservations<'_> {
    /// Reserve a permanent feature identity; example: `let id = ids.allocate_feature()?;`.
    pub fn allocate_feature(&mut self) -> Result<FeatureId, RecipeIdError> {
        self.feature_ids.allocate().map(FeatureId)
    }
}
impl DocumentEditHistory {
    /// Read the mark required by save and copy; example: `history.feature_high_water()`.
    pub fn feature_high_water(&self) -> u64 {
        self.feature_ids.high_water()
    }
    /// Restore reservations without rewinding deleted IDs; example: `history.with_feature_reservations(mark)?`.
    pub fn with_feature_reservations(mut self, mark: u64) -> Result<Self, RecipeIdError> {
        self.feature_ids = sketch_ids::restore_mark(
            mark,
            datum_feature_ids(&self.current),
            self.feature_high_water(),
        )?;
        Ok(self)
    }
    pub(super) fn validate_feature_ids(
        &self,
        candidate: &DocumentSnapshot,
        before: u64,
    ) -> Result<(), HistoryError> {
        let prev = self.current.work_geometry.features();
        let next = candidate.work_geometry.features();
        if next.len() == prev.len() + 1
            && prev
                .iter()
                .zip(next.iter())
                .all(|(a, b)| a.id() == b.id())
        {
            let added = next[prev.len()].id().0;
            if added <= before || added > self.feature_high_water() {
                return Err(HistoryError::UnreservedFeatureId(added));
            }
            return Ok(());
        }
        sketch_ids::require_reserved(
            datum_feature_ids(candidate),
            datum_feature_ids(&self.current),
            before,
            self.feature_high_water(),
            HistoryError::UnreservedFeatureId,
        )
    }
}
pub(super) fn datum_feature_ids(snapshot: &DocumentSnapshot) -> Vec<u64> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .map(|feature| feature.id().0)
        .collect()
}
