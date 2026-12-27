// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the 2D sketch menu for the selected points and curves (#4430).

use crate::runtime::{DesktopRuntime, surface_shading::CURVATURE_COMB};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_gui::{
    GuiCurvatureChange, GuiShellAction, GuiViewportMenuRow,
    declarative::view_models::sketch::GuiSketchCurveFormat,
};
use oblikovati_workspace::DocumentFiles;

/// The commands of the 2D sketch have identities with this start.
const SKETCH_COMMAND: &str = "Sketch.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The row that starts the last sketch tool again, such as "Repeat Three Point Arc".
    pub(in crate::runtime) fn repeat_row(&self) -> Option<GuiViewportMenuRow> {
        let repl = self.workspace.repl();
        let last = repl.scrollback().last_command()?;
        let command = repl.catalog().resolve_id_or_alias(last)?;
        let is_tool = command.id.starts_with(SKETCH_COMMAND) && repl.has_tool(&command.id);
        is_tool.then(|| {
            let again = GuiShellAction::RunCommand(command.id.clone());
            row(&format!("Repeat {}", command.display_name), again)
        })
    }

    /// The rows that change the selected items. Without a selection there is no row.
    pub(in crate::runtime) fn sketch_item_rows(&self) -> Vec<GuiViewportMenuRow> {
        if !self.has_sketch_selection() {
            return Vec::new();
        }
        let mut rows = vec![GuiViewportMenuRow {
            enabled: self.selection_can_be_deleted(),
            ..row("Delete", GuiShellAction::DeleteSketchSelection)
        }];
        rows.extend(self.format_row());
        rows.extend(self.curvature_rows());
        let relations = self.relations_of_selected_items();
        if !relations.is_empty() {
            let remove = GuiShellAction::RemoveSketchRelations(relations);
            rows.push(row("Delete Constraints", remove));
        }
        rows
    }

    /// A center point is a part of its curve, thus the user must delete the curve.
    pub(in crate::runtime) fn selection_can_be_deleted(&self) -> bool {
        self.has_sketch_selection() && !self.workspace.only_curve_centers_are_selected()
    }

    /// Points can become center points, and curves can become construction geometry.
    fn format_row(&self) -> Option<GuiViewportMenuRow> {
        let [points, curves] = self.workspace.selected_points_and_curves();
        match (points, curves) {
            (0, 0) => None,
            (_, 0) => Some(row("Center Point", GuiShellAction::ToggleCenterPointFormat)),
            _ => {
                let format = GuiSketchCurveFormat::Construction;
                Some(row(
                    "Construction",
                    GuiShellAction::ToggleSketchFormat(format),
                ))
            }
        }
    }

    /// The comb of the selected curves, and its settings while it is visible. A line and a point
    /// have no curvature.
    fn curvature_rows(&self) -> Vec<GuiViewportMenuRow> {
        let Some(shown) = self.workspace.selected_curves_show_combs() else {
            return Vec::new();
        };
        let mut rows = vec![GuiViewportMenuRow {
            checked: shown,
            ..row(
                "Display Curvature",
                GuiShellAction::RunCommand(CURVATURE_COMB.into()),
            )
        }];
        if shown {
            let open = GuiShellAction::CurvatureSettings(GuiCurvatureChange::Open);
            rows.push(row("Setup Curvature Display", open));
        }
        rows
    }

    /// The geometric relations of the selected points and curves; a dimension is not one of them.
    fn relations_of_selected_items(&self) -> Vec<u64> {
        let open = self.active_sketch().map(|sketch| sketch.0);
        let selected = self.workspace.selected_sketch_entities();
        let rows = self.frame.annotations.iter();
        let ids = rows.filter_map(|row| match row {
            SketchAnnotation::Relation {
                sketch,
                constraint,
                related,
                ..
            } if Some(*sketch) == open && related.iter().any(|id| selected.contains(id)) => {
                Some(*constraint)
            }
            _ => None,
        });
        // A relation can have two marks.
        let ids: std::collections::BTreeSet<u64> = ids.collect();
        ids.into_iter().collect()
    }

    /// Remove relations of the open 2D sketch as one step of Undo; the geometry stays.
    pub(in crate::runtime) fn remove_sketch_relations(
        &mut self,
        relations: &[u64],
    ) -> Result<(), String> {
        let removed = self.workspace.delete_sketch_relations(relations);
        removed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = match relations.len() {
            1 => "Deleted 1 constraint".into(),
            count => format!("Deleted {count} constraints"),
        };
        Ok(())
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}
