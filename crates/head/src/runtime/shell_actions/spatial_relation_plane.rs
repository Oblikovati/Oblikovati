// SPDX-License-Identifier: GPL-2.0-only
//! The origin plane that the last relation of a 3D sketch uses. The view and the browser show it
//! until the command ends, because the line can look the same before and after the relation (#4405).

use crate::runtime::{DesktopRuntime, work_overlay::PREVIEW_COLOR};
use oblikovati_api::types::{
    GEO3_D_PARALLEL_TO_XY_PLANE, GEO3_D_PARALLEL_TO_XZ_PLANE, GEO3_D_PARALLEL_TO_YZ_PLANE,
    Geometric3DConstraintKind, Rgba,
};
use oblikovati_command_core::OriginItem;
use oblikovati_gui::GuiModelBrowser;
use oblikovati_workspace::DocumentFiles;

/// The origin plane of a relation; `None` for a relation without one.
///
/// # Example
/// `plane_of(&GEO3_D_PARALLEL_TO_XZ_PLANE) == Some(OriginItem::XzPlane)`
fn plane_of(kind: &Geometric3DConstraintKind) -> Option<OriginItem> {
    let planes = [
        (GEO3_D_PARALLEL_TO_XY_PLANE, OriginItem::XyPlane),
        (GEO3_D_PARALLEL_TO_XZ_PLANE, OriginItem::XzPlane),
        (GEO3_D_PARALLEL_TO_YZ_PLANE, OriginItem::YzPlane),
    ];
    let mut planes = planes.into_iter();
    planes.find(|(it, _)| it == kind).map(|(_, plane)| plane)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn note_related_plane(&mut self, kind: &Geometric3DConstraintKind) {
        if let Some(tool) = self.frame.spatial_relation.as_mut() {
            tool.applied_plane = plane_of(kind);
        }
    }

    fn related_plane(&self) -> Option<OriginItem> {
        self.frame.spatial_relation.as_ref()?.applied_plane
    }

    /// The highlight sets of the add-ins, and the plane of the last relation.
    pub(in crate::runtime) fn highlighted_with_related_plane(&self) -> Vec<(Rgba, Vec<String>)> {
        let mut sets = self.workspace.highlighted_items();
        let plane = self.related_plane();
        sets.extend(plane.map(|it| (PREVIEW_COLOR, vec![it.reference().to_owned()])));
        sets
    }

    /// The row of the plane reads as chosen.
    pub(in crate::runtime) fn mark_related_plane_row(&self, browser: &mut GuiModelBrowser) {
        let Some(plane) = self.related_plane() else {
            return;
        };
        let row = OriginItem::ALL.into_iter().position(|item| item == plane);
        browser.selected_origin_rows = row.into_iter().collect();
    }
}
