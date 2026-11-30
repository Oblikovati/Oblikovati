// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::TransactionObserver;
use oblikovati_model::feature::FeatureId;

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Change one built-in origin item; example: `commands.set_origin_visibility(item, true)?`.
    pub fn set_origin_visibility(
        &mut self,
        item: oblikovati_model::origin_visibility::OriginItem,
        visible: bool,
    ) -> Result<bool, String> {
        self.session.set_origin_visibility(item, visible)
    }
    /// Change one authored datum's visibility; example: `commands.set_datum_visibility(id, false)?`.
    pub fn set_datum_visibility(&mut self, id: FeatureId, visible: bool) -> Result<bool, String> {
        self.session.set_datum_visibility(id, visible)
    }
}
