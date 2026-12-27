// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the context menu for the relations of the open 3D sketch (#4431).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SketchAnnotation;
use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

const TRANSFORM: &str = "Sketch3D.Transform";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The rows for the clicked mark or the clicked item, and the rows for all marks.
    pub(in crate::runtime) fn spatial_mark_rows(&self) -> Vec<GuiViewportMenuRow> {
        let clicked = self.frame.viewport_menu.relation;
        let mut rows = match clicked.or(self.selected_spatial_mark()) {
            Some(relation) => vec![
                row("Hide", GuiShellAction::HideSketchConstraint(relation)),
                row(
                    "Delete",
                    GuiShellAction::RemoveSpatialRelations(vec![relation]),
                ),
            ],
            None => self.item_relation_rows(),
        };
        let marks = GuiShellAction::SetSketchConstraintMarks;
        rows.extend([
            row("3D Transform", GuiShellAction::RunCommand(TRANSFORM.into())),
            row("Show All Constraints", marks(true)),
            row("Hide All Constraints", marks(false)),
        ]);
        rows
    }

    /// The rows for the point or the curve below the click. An item without relations has only
    /// the row that asks for an item.
    fn item_relation_rows(&self) -> Vec<GuiViewportMenuRow> {
        let show = GuiShellAction::Command("Sketch3D.ShowConstraints");
        let mut rows = vec![row("Show Constraints", show)];
        rows.extend(self.center_point_row());
        let Some(item) = self.clicked_spatial_entity() else {
            return rows;
        };
        let all: Vec<u64> = self.relations_of_item(item).into_iter().collect();
        let fixed: Vec<u64> = all.iter().copied().filter(|id| self.is_fix(*id)).collect();
        let remove = GuiShellAction::RemoveSpatialRelations;
        if !fixed.is_empty() {
            rows.push(row("Remove Fix Constraints", remove(fixed)));
        }
        if !all.is_empty() {
            rows.push(row("Delete Constraints", remove(all)));
        }
        rows
    }

    fn center_point_row(&self) -> Option<GuiViewportMenuRow> {
        let is_point = self
            .selected_model_items()
            .iter()
            .any(|item| item.starts_with("point:"));
        is_point.then(|| GuiViewportMenuRow {
            checked: true,
            ..row("Center Point", GuiShellAction::ToggleCenterPointFormat)
        })
    }

    fn is_fix(&self, relation: u64) -> bool {
        self.frame.annotations.iter().any(|row| {
            matches!(row, SketchAnnotation::Relation { constraint, text: "Fix", .. }
                if *constraint == relation)
        })
    }

    /// Remove relations as one step of Undo; the geometry stays.
    pub(in crate::runtime) fn remove_relations(&mut self, relations: &[u64]) -> Result<(), String> {
        let ids = relations.iter().copied().collect();
        let removed = self.workspace.remove_spatial_relations(&ids);
        let removed = removed.map_err(|cause| cause.to_string())?;
        self.drop_spatial_mark();
        self.sync_display_from_workspace()?;
        self.status_message = match removed {
            1 => "Deleted 1 constraint".into(),
            count => format!("Deleted {count} constraints"),
        };
        Ok(())
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}
