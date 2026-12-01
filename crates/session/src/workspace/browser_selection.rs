// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{TransactionObserver, selection::SelectionClickMode};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchError};
impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Change the same transient selection read by the API and desktop.
    /// Example: `commands.set_browser_sketch_selection(Some(sketch), mode, false)?;`.
    pub fn set_browser_sketch_selection(
        &mut self,
        sketch: Option<DocumentSketchId>,
        mode: SelectionClickMode,
        tool_active: bool,
    ) -> Result<Option<usize>, SketchError> {
        self.session
            .set_browser_sketch_selection(sketch, mode, tool_active)
    }
    /// Choose one feature row, read by the desktop for its accent and the solid's edges.
    /// Example: `commands.set_browser_feature_selection(feature)?;`.
    pub fn set_browser_feature_selection(
        &mut self,
        feature: oblikovati_model::feature::FeatureId,
    ) -> Result<(), SketchError> {
        self.session.set_browser_feature_selection(feature)
    }
    /// Toggle one feature row while preserving other selected browser sketches and features.
    /// Example: `commands.toggle_browser_feature_selection(feature)?;`.
    pub fn toggle_browser_feature_selection(
        &mut self,
        feature: oblikovati_model::feature::FeatureId,
    ) -> Result<bool, SketchError> {
        self.session.toggle_browser_feature_selection(feature)
    }
}
