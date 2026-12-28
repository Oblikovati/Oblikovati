// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the context menu for the relations of the open 3D sketch (#4431).

use crate::runtime::{DesktopRuntime, surface_shading::CURVATURE_COMB};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
use oblikovati_sketch::{SketchEntityId, SpatialSketch};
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
        if let Some(item) = self.clicked_spatial_entity() {
            self.push_relation_removal_rows(&mut rows, item);
        }
        rows.extend(self.selected_spatial_entity_rows());
        rows
    }

    fn push_relation_removal_rows(&self, rows: &mut Vec<GuiViewportMenuRow>, item: u64) {
        let all: Vec<u64> = self.relations_of_item(item).into_iter().collect();
        let fixed: Vec<u64> = all.iter().copied().filter(|id| self.is_fix(*id)).collect();
        let remove = GuiShellAction::RemoveSpatialRelations;
        if !fixed.is_empty() {
            rows.push(row("Remove Fix Constraints", remove(fixed)));
        }
        if !all.is_empty() {
            rows.push(row("Delete Constraints", remove(all)));
        }
    }

    fn selected_spatial_entity_rows(&self) -> Vec<GuiViewportMenuRow> {
        let Some(sketch) = self.open_spatial_sketch_ref() else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        if let Some(id) = self.selected_spatial_id("entity:") {
            push_curve_menu_rows(sketch, id, &mut rows);
        } else if let Some(id) = self.selected_spatial_id("point:") {
            push_cv_vertex_rows(sketch, id, &mut rows);
        }
        rows
    }

    fn open_spatial_sketch_ref(&self) -> Option<&SpatialSketch> {
        let id = self.edited_spatial_sketch()?;
        let part = self.workspace.active_document()?.as_part()?;
        part.document().sketches().spatial(id)
    }

    fn selected_spatial_id(&self, prefix: &str) -> Option<SketchEntityId> {
        self.selected_model_items()
            .iter()
            .find_map(|item| item.strip_prefix(prefix)?.parse().ok())
            .map(SketchEntityId)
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

fn push_curve_menu_rows(
    sketch: &SpatialSketch,
    id: SketchEntityId,
    rows: &mut Vec<GuiViewportMenuRow>,
) {
    if sketch.equation_curves().iter().any(|c| c.id == id) {
        rows.push(row(
            "Edit Equation Curve",
            GuiShellAction::Command("Sketch3D.EquationCurve"),
        ));
        rows.push(row("Delete", GuiShellAction::DeleteSketchSelection));
    }
    push_spline_curve_rows(sketch, id, rows);
    if let Some(checked) = sketch.is_entity_construction(id) {
        rows.push(GuiViewportMenuRow {
            checked,
            ..row("Construction", GuiShellAction::Command("Sketch3D.Construction"))
        });
    }
    if has_curvature(sketch, id) {
        let comb = GuiShellAction::RunCommand(CURVATURE_COMB.into());
        rows.push(row("Display Curvature", comb));
    }
}

fn push_spline_curve_rows(
    sketch: &SpatialSketch,
    id: SketchEntityId,
    rows: &mut Vec<GuiViewportMenuRow>,
) {
    let Some(spline) = sketch.splines().iter().find(|s| s.id == id) else {
        return;
    };
    rows.push(row(
        "Convert to Interpolation",
        GuiShellAction::Command("Sketch3D.Spline"),
    ));
    rows.push(row("Insert Vertex", GuiShellAction::Command("Sketch3D.Point")));
    rows.push(polygon_visibility_row(spline.polygon_visible));
}

fn push_cv_vertex_rows(
    sketch: &SpatialSketch,
    id: SketchEntityId,
    rows: &mut Vec<GuiViewportMenuRow>,
) {
    let Some(spline) = sketch
        .splines()
        .iter()
        .find(|s| s.control_vertices.contains(&id))
    else {
        return;
    };
    rows.push(polygon_visibility_row(spline.polygon_visible));
}

fn polygon_visibility_row(checked: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        checked,
        ..row(
            "Polygon Visibility",
            GuiShellAction::Command("Sketch3D.PolygonVisibility"),
        )
    }
}

fn has_curvature(sketch: &SpatialSketch, id: SketchEntityId) -> bool {
    sketch.arcs().iter().any(|a| a.id == id)
        || sketch.splines().iter().any(|s| s.id == id)
        || sketch.equation_curves().iter().any(|c| c.id == id)
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}
