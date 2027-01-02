// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the 2D sketch menu for the line format and the Fix constraints of the selection
//! (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_gui::{
    GuiShellAction, GuiViewportMenuRow, declarative::view_models::sketch::GuiSketchCurveFormat,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Points can become center points, curves can become construction geometry, and lines can
    /// become centerlines. A check mark tells the format that the selection has.
    pub(super) fn format_rows(&self) -> Vec<GuiViewportMenuRow> {
        use GuiSketchCurveFormat::{Centerline, Construction};
        if let Some(on) = self.workspace.selected_curves_are_construction() {
            let axes = self.workspace.selected_lines_are_centerlines();
            let mut rows = vec![format_row(Construction, on)];
            rows.extend(axes.map(|on| format_row(Centerline, on)));
            return rows;
        }
        if !self.workspace.selected_spline_parts().is_empty() {
            return vec![
                format_row(Construction, true),
                format_row(Centerline, false),
            ];
        }
        let centers = self.workspace.selected_points_are_centers();
        centers.map(center_point_row).into_iter().collect()
    }

    /// The row that frees the fixed items of the selection. A curve is also held by its fixed
    /// points, such as the center of a circle.
    pub(super) fn remove_fix_row(&self) -> Option<GuiViewportMenuRow> {
        let fixes = self.workspace.selected_fix_relations();
        (!fixes.is_empty()).then(|| {
            let remove = GuiShellAction::RemoveSketchRelations(fixes);
            GuiViewportMenuRow::new("Remove Fix Constraints", remove)
        })
    }
}

fn center_point_row(checked: bool) -> GuiViewportMenuRow {
    let toggle = GuiShellAction::ToggleCenterPointFormat;
    GuiViewportMenuRow {
        checked,
        ..GuiViewportMenuRow::new("Center Point", toggle)
    }
}

fn format_row(format: GuiSketchCurveFormat, checked: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        checked,
        ..GuiViewportMenuRow::new(format.label(), GuiShellAction::ToggleSketchFormat(format))
    }
}
