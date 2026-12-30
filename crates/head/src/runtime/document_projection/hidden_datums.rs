// SPDX-License-Identifier: GPL-2.0-only
//! Which work features of the browser are hidden. The browser had no value for this, thus the
//! Visibility row always had a mark and a second click could not show the item again (#4432).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{GuiBrowserFeature, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The start of the API text of a work feature, such as `plane` for `plane/4`; nothing for a
/// row that is not a work feature.
///
/// # Example
/// `datum_prefix("Work Axis") == Some("axis")`
pub(in crate::runtime) fn datum_prefix(kind: &str) -> Option<&'static str> {
    match kind {
        "Work Plane" => Some("plane"),
        "Work Axis" => Some("axis"),
        "Work Point" => Some("point"),
        "UCS" => Some("ucs"),
        _ => None,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn read_hidden_datums(&mut self, browser: &mut GuiModelBrowser) {
        let rows = browser.features.iter();
        let datums = rows.filter(|row| datum_prefix(row.kind).is_some());
        browser.hidden_datums = match self.workspace.active_document().and_then(|it| it.as_part()) {
            Some(part) => {
                let features = part.document().features();
                let is_hidden = |id| features.get(id).is_ok_and(|it| !it.is_visible());
                datums
                    .map(|row| row.id)
                    .filter(|id| is_hidden(*id))
                    .collect()
            }
            None => self.hidden_in_assembly(datums),
        };
    }

    /// A part and an assembly keep the size of the origin items, and only a part tells the
    /// display settings of its work planes.
    pub(super) fn read_plane_settings(&self, browser: &mut GuiModelBrowser) {
        browser.fixed_origin_items = self.fixed_origin_items();
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else { return };
        let features = part.document().features();
        let rows = browser.features.iter();
        let planes = rows.filter(|row| row.kind == "Work Plane");
        let settings = planes.filter_map(|row| {
            let plane = features.get(row.id).ok()?;
            Some((row.id, plane.plane_display_settings()))
        });
        let settings: Vec<_> = settings.collect();
        let automatic = settings.iter().map(|(id, it)| (*id, it.auto_resize()));
        browser.plane_auto_resize = automatic.collect();
        let grounded = settings.iter().filter(|(_, it)| it.grounded());
        browser.grounded_planes = grounded.map(|(id, _)| *id).collect();
    }

    fn fixed_origin_items(&self) -> Option<BTreeSet<OriginItem>> {
        let document = self.workspace.active_document()?;
        if let Some(part) = document.as_part() {
            return Some(part.document().origin_fixed_sizes().clone());
        }
        let own = document.as_assembly()?.document();
        Some(own.origin_fixed_sizes().clone())
    }

    /// An assembly tells only which work features it shows. A feature with a problem has no shape,
    /// and this does not make it hidden.
    fn hidden_in_assembly<'a>(
        &mut self,
        datums: impl Iterator<Item = &'a GuiBrowserFeature>,
    ) -> BTreeSet<DatumFeatureId> {
        let shown = self.workspace.shown_datums().unwrap_or_default();
        let is_hidden = |row: &&GuiBrowserFeature| {
            let own = datum_prefix(row.kind).map(|word| format!("{word}/{}", row.id.0));
            let own = own.unwrap_or_default();
            let part_of_own = format!("{own}/");
            let is_own = |text: &str| text == own || text.starts_with(&part_of_own);
            row.extended.is_none() && !shown.iter().any(|(reference, _)| is_own(reference))
        };
        datums.filter(is_hidden).map(|row| row.id).collect()
    }
}
