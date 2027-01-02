// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the 2D sketch menu for the selected points and curves (#4430).

use super::{
    close_loop::CLOSE_LOOP, sketch_doctor::SKETCH_DOCTOR, spatial_curve_style::ITEM_PROPERTIES,
};
use crate::runtime::{
    DesktopRuntime, cut_edges::PROJECT_CUT_EDGES, planar_projection::PROJECT_TO_3D_SKETCH,
    surface_shading::CURVATURE_COMB,
};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_gui::{GuiBrowserChoice, GuiCurvatureChange, GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

/// The commands of the 2D sketch have identities with this start.
const SKETCH_COMMAND: &str = "Sketch.";
/// Keep the selected geometry for Paste.
const COPY: &str = "Edit.Copy";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The row that starts the last sketch tool again, such as "Repeat Three Point Arc" or
    /// "Repeat Coincident".
    pub(in crate::runtime) fn repeat_row(&self) -> Option<GuiViewportMenuRow> {
        let repl = self.workspace.repl();
        let last = repl.scrollback().last_command()?;
        let command = repl.catalog().resolve_id_or_alias(last)?;
        let is_tool = command.id.starts_with(SKETCH_COMMAND) && repl.has_tool(&command.id);
        is_tool.then(|| {
            let label = command
                .display_name
                .strip_suffix(" Constraint")
                .unwrap_or(&command.display_name);
            let again = GuiShellAction::RunCommand(command.id.clone());
            row(&format!("Repeat {label}"), again)
        })
    }

    /// The rows that change the selected items. Without a selection there is no row.
    pub(in crate::runtime) fn sketch_item_rows(&self) -> Vec<GuiViewportMenuRow> {
        if !self.has_sketch_selection() {
            return Vec::new();
        }
        let mut rows = vec![GuiViewportMenuRow {
            enabled: self.selection_can_be_deleted() && !self.only_joints_are_selected(),
            ..row("Delete", GuiShellAction::DeleteSketchSelection)
        }];
        // A relation has no geometry to copy.
        let has_geometry = !self.workspace.selected_sketch_entities().is_empty();
        rows.extend(has_geometry.then(|| row("Copy", GuiShellAction::Command(COPY))));
        rows.extend(self.edit_equation_row());
        rows.extend(self.format_rows());
        rows.extend(self.curve_rows());
        rows.extend(self.relation_rows());
        rows.extend(self.item_information_rows());
        rows
    }

    /// The rows that only some types of curves have.
    fn curve_rows(&self) -> Vec<GuiViewportMenuRow> {
        let mut rows = self.curvature_rows();
        rows.extend(self.spline_item_rows());
        rows.extend(self.close_loop_row());
        rows.extend(self.projection_rows());
        rows
    }

    /// The editor of an equation curve needs exactly one curve.
    fn edit_equation_row(&self) -> Option<GuiViewportMenuRow> {
        let [curve] = self.workspace.selected_sketch_entities()[..] else {
            return None;
        };
        self.workspace.equation_curve_values(curve)?;
        let document = self.workspace.active_document_id()?.raw();
        let choice = GuiBrowserChoice::EditEquationCurve(SketchLocalEntityId(curve));
        let edit = GuiShellAction::BrowserChoice { document, choice };
        Some(row("Edit Equation Curve", edit))
    }

    /// Keep the selected geometry for Paste. Its middle comes to the pointer then.
    fn copy_selected_geometry(&mut self) -> Result<bool, String> {
        let selected = self.workspace.selected_sketch_entities();
        let Some(middle) = self.workspace.middle_of_sketch_entities(&selected) else {
            return Ok(false);
        };
        let copied = self.workspace.copy_sketch_geometry(&selected, middle);
        copied.map_err(|cause| cause.to_string())?;
        self.status_message = format!("Copied {} sketch entities", selected.len());
        Ok(true)
    }

    fn relation_rows(&self) -> Vec<GuiViewportMenuRow> {
        let mut rows: Vec<_> = self.remove_fix_row().into_iter().collect();
        let coincident = self.coincident_relations_of_selected_items();
        if !coincident.is_empty() {
            let remove = GuiShellAction::RemoveSketchRelations(coincident);
            rows.push(row("Delete Coincident Constraint", remove));
        }
        let relations = self.relations_of_selected_items();
        if !relations.is_empty() {
            let remove = GuiShellAction::RemoveSketchRelations(relations);
            rows.push(row("Delete Constraints", remove));
        }
        rows
    }

    /// A center point is a part of its curve, thus the user must delete the curve.
    pub(in crate::runtime) fn selection_can_be_deleted(&self) -> bool {
        self.has_deletable_items() && !self.workspace.only_curve_centers_are_selected()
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

    /// Only Coincident relations are selected. The menu of their point or curve has the row "Delete
    /// Coincident Constraint" for them, thus Delete is gray (#4430).
    fn only_joints_are_selected(&self) -> bool {
        let chosen = self.workspace.selected_sketch_constraints();
        let joints = self.coincident_relation_places();
        let is_joint = |id: &u64| joints.iter().any(|(joint, _)| joint == id);
        let has_geometry = !self.workspace.selected_sketch_entities().is_empty();
        !has_geometry && !chosen.is_empty() && chosen.iter().all(is_joint)
    }

    /// Coincident relations (`text == "C"`) attached to the selected points or curves.
    fn coincident_relations_of_selected_items(&self) -> Vec<u64> {
        let open = self.active_sketch().map(|sketch| sketch.0);
        let selected = self.workspace.selected_sketch_entities_with_anchors();
        let ids: std::collections::BTreeSet<u64> = self
            .frame
            .annotations
            .iter()
            .filter_map(|ann| coincident_id(ann, open, &selected))
            .collect();
        ids.into_iter().collect()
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

    /// Open curves (such as an arc or line) offer Close Loop in their context menu (#4430).
    fn close_loop_row(&self) -> Option<GuiViewportMenuRow> {
        self.workspace
            .selected_curves_can_close_loop()
            .then(|| row("Close Loop", GuiShellAction::Command(CLOSE_LOOP)))
    }

    /// Projected curves offer Break Link and Replace Reference in their context menu.
    fn projection_rows(&self) -> Vec<GuiViewportMenuRow> {
        if self.workspace.selected_projected_entities().is_empty() {
            return Vec::new();
        }
        vec![
            row("Break Link", GuiShellAction::Command("Sketch.BreakLink")),
            row(
                "Replace Reference",
                GuiShellAction::Command("Sketch.ReplaceReference"),
            ),
        ]
    }

    /// Built-in 2D sketch projection and loop commands (`Sketch.BreakLink`, `Sketch.ReplaceReference`, `Sketch.CloseLoop`).
    pub(in crate::runtime) fn try_sketch_projection_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            COPY => self.copy_selected_geometry(),
            PROJECT_CUT_EDGES => self.project_cut_edges().map(|()| true),
            PROJECT_TO_3D_SKETCH => self.open_planar_projection().map(|()| true),
            "Sketch.BreakLink" => self.break_selected_projection_links().map(|()| true),
            "Sketch.ReplaceReference" => self.start_replace_projection_reference().map(|()| true),
            CLOSE_LOOP => self.ask_close_loop().map(|()| true),
            SKETCH_DOCTOR => self.open_sketch_doctor().map(|()| true),
            ITEM_PROPERTIES => self.open_item_properties().map(|()| true),
            _ => Ok(false),
        }
    }

    fn break_selected_projection_links(&mut self) -> Result<(), String> {
        let count = self
            .workspace
            .break_selected_sketch_projection_links()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = match count {
            1 => "Broke 1 projection link".into(),
            n => format!("Broke {n} projection links"),
        };
        Ok(())
    }

    fn start_replace_projection_reference(&mut self) -> Result<(), String> {
        let Some(target) = self
            .workspace
            .selected_projected_entities()
            .into_iter()
            .next()
        else {
            return Err("Replace Reference: select a projected sketch entity first".into());
        };
        self.frame.replace_projection_target = Some(target.0);
        self.workspace.clear_selection();
        let _ = self.try_start_repl_tool("Sketch.ProjectGeometry");
        self.status_message = "Select an edge or curve to replace the reference with".into();
        Ok(())
    }

    /// Offer a Model Browser row (such as `origin/axis/y`) to an active `Sketch.ReplaceReference`.
    pub(in crate::runtime) fn try_complete_replace_projection_row(
        &mut self,
        row: &str,
    ) -> Option<Result<(), String>> {
        let target_id = self.frame.replace_projection_target?;
        let source_ref = map_browser_row_to_projection_source(row)?;
        Some(self.finish_replace_projection_reference(target_id, source_ref))
    }

    /// Offer a viewport pick on the open sketch plane to an active `Sketch.ReplaceReference`.
    pub(in crate::runtime) fn try_complete_replace_projection_pick(
        &mut self,
        point: [f64; 2],
        radius: f64,
    ) -> bool {
        let Some(target) = self.frame.replace_projection_target else {
            return false;
        };
        let Some((picked_id, sketch)) = self.replace_projection_candidate(target, point, radius)
        else {
            return false;
        };
        let source = format!("sketch:{sketch}:entity:{picked_id}");
        if let Err(err) = self.finish_replace_projection_reference(target, &source) {
            self.status_message = err;
        }
        true
    }

    fn replace_projection_candidate(
        &self,
        target: u64,
        point: [f64; 2],
        radius: f64,
    ) -> Option<(u64, u64)> {
        let (picked_id, _) = self
            .workspace
            .sketch_entity_near(point, radius)
            .filter(|(id, _)| *id != target)?;
        Some((picked_id, self.active_sketch()?.0))
    }

    fn finish_replace_projection_reference(
        &mut self,
        target_id: u64,
        source_ref: &str,
    ) -> Result<(), String> {
        let replaced = self
            .workspace
            .replace_sketch_projection_source_id(target_id, source_ref)
            .map_err(|cause| cause.to_string())?;
        self.frame.replace_projection_target = None;
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        self.sync_display_from_workspace()?;
        self.status_message = if replaced {
            "Ready".into()
        } else {
            "Projection reference unchanged".into()
        };
        Ok(())
    }

    /// Replace the associative source reference of the first selected projected 2D sketch entity.
    #[cfg(test)]
    pub(in crate::runtime) fn replace_selected_projection_reference(
        &mut self,
        source_ref: &str,
    ) -> Result<bool, String> {
        let entity = self
            .workspace
            .selected_projected_entities()
            .into_iter()
            .next()
            .ok_or_else(|| {
                "Replace Reference: select a projected sketch entity first".to_owned()
            })?;
        let replaced = self
            .workspace
            .replace_sketch_projection_source(entity, source_ref)
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = if replaced {
            "Replaced projection reference".into()
        } else {
            "Projection reference unchanged".into()
        };
        Ok(replaced)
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

fn coincident_id(ann: &SketchAnnotation, open: Option<u64>, selected: &[u64]) -> Option<u64> {
    match ann {
        SketchAnnotation::Relation {
            sketch,
            constraint,
            text: "C",
            related,
            ..
        } if Some(*sketch) == open
            && *constraint != 0
            && related.iter().any(|id| selected.contains(id)) =>
        {
            Some(*constraint)
        }
        _ => None,
    }
}

fn map_browser_row_to_projection_source(row: &str) -> Option<&'static str> {
    match row.trim() {
        "origin/axis/x" | "X Axis" => Some("X Axis"),
        "origin/axis/y" | "Y Axis" => Some("Y Axis"),
        "origin/axis/z" | "Z Axis" => Some("Z Axis"),
        "origin/center" | "origin" | "Center Point" => Some("origin"),
        _ => None,
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}
