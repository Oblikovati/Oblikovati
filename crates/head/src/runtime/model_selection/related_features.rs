// SPDX-License-Identifier: GPL-2.0-only
//! The direct inputs and dependents of the features that the user selects in the browser (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::GuiRelatedFeatures;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The selected features are not in the result: their rows already have the selection mark.
    pub(super) fn related_features(&self, selected: &[DatumFeatureId]) -> GuiRelatedFeatures {
        let document = self.workspace.active_document();
        let Some(part) = document.and_then(|it| it.as_part()) else {
            return GuiRelatedFeatures::default();
        };
        let mut related = GuiRelatedFeatures::default();
        for feature in part.document().features().features() {
            let id = DatumFeatureId(feature.id().0);
            let drivers = feature.reads().feature_drivers();
            if selected.contains(&id) {
                related.inputs.extend(drivers);
            } else if drivers.iter().any(|it| selected.contains(it)) {
                related.dependents.push(id);
            }
        }
        related.inputs.retain(|it| !selected.contains(it));
        related
    }
}

#[cfg(test)]
#[path = "related_features_tests.rs"]
mod tests;
