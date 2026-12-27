// SPDX-License-Identifier: GPL-2.0-only
//! What the active design view shows, apart from the visibility of the components (#4428).

use super::{AssemblyDocument, OccurrenceAssetOverride};
use crate::slices::wire_reps::StoredDesignView;
use oblikovati_api::types::SectionPlane;

impl AssemblyDocument {
    /// The section planes of the active design view; the normal side of each plane is cut away.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Ov");
    /// assert!(d.shown_sections().is_empty());
    /// ```
    pub fn shown_sections(&self) -> &[SectionPlane] {
        self.active_design_view()
            .map_or(&[], |view| view.sections.as_slice())
    }

    /// The appearance of a component: the active design view first, then the component itself.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Ov");
    /// assert_eq!(d.shown_appearance(1), None);
    /// ```
    pub fn shown_appearance(&self, session_id: u64) -> Option<&str> {
        let of_view = self.active_design_view().and_then(|view| {
            let mut rows = self.occurrences.iter();
            let row = rows.find(|row| row.session_id == session_id)?;
            view.appearance.get(&row.name)
        });
        let own = self.occurrence_assets.get(&session_id);
        of_view
            .or_else(|| own.and_then(|assets| assets.appearance_id.as_ref()))
            .map(String::as_str)
    }

    /// Material from the occurrence combined with the effective appearance from the active design view.
    pub(crate) fn effective_asset_override(
        &self,
        session_id: u64,
    ) -> Option<OccurrenceAssetOverride> {
        let material_id = self
            .occurrence_assets
            .get(&session_id)
            .and_then(|o| o.material_id.clone());
        let appearance_id = self.shown_appearance(session_id).map(str::to_owned);
        (material_id.is_some() || appearance_id.is_some()).then_some(OccurrenceAssetOverride {
            material_id,
            appearance_id,
        })
    }

    fn active_design_view(&self) -> Option<&StoredDesignView> {
        let mut views = self.wire_state.aux.reps.design_views.iter();
        views.find(|view| view.active)
    }
}
