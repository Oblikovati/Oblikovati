// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the context menu for the relations of the open 3D sketch (#4431).

use super::{
    spatial_curve_menu::{BREAK_LINK, TO_CV, TO_INTERPOLATION},
    spatial_curve_style::CURVE_PROPERTIES,
    spatial_delete::DELETE_IN_SPATIAL_SKETCH,
    spatial_dimensions::{PLANAR_DIMENSION, SPATIAL_DIMENSION},
    spatial_sketches::CONSTRUCTION,
};
use crate::runtime::{
    DesktopRuntime, find_in_browser::FIND_IN_BROWSER, surface_shading::CURVATURE_COMB,
};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{GuiDimensionAction, GuiPickCueChoice, GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

const TRANSFORM: &str = "Sketch3D.Transform";
/// The commands that change a curve. After one of them, the menu offers it again and not the tool
/// that drew the curve.
const REPEATED_EDITS: [(&str, &str); 3] = [
    ("Repeat Construction", CONSTRUCTION),
    ("Repeat 3D Transform", TRANSFORM),
    ("Repeat Mirror", "Sketch3D.Mirror"),
];
/// The menu of a 3D sketch uses this command for the selected item of a 2D sketch.
pub(super) const EDIT_PLANAR_OWNER: &str = "Sketch3D.EditPlanarSketch";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The command has no tool that records it, and the menu must offer it again.
    pub(super) fn note_construction_command(&mut self) {
        let window = self.workspace.repl_mut().window_mut();
        window.scrollback_mut().record_command(CONSTRUCTION);
        self.show_new_format_of_selection();
    }

    /// The rows for the clicked mark or the clicked item, and the rows for all marks.
    pub(in crate::runtime) fn spatial_mark_rows(&self) -> Vec<GuiViewportMenuRow> {
        let mut rows = match self.active_mark_for_menu() {
            Some(rel) => vec![
                row("Hide", GuiShellAction::HideSketchConstraint(rel)),
                row("Delete", GuiShellAction::RemoveSpatialRelations(vec![rel])),
            ],
            None => self.item_relation_rows(),
        };
        self.append_spatial_toggle_rows(&mut rows);
        rows
    }

    fn append_spatial_toggle_rows(&self, rows: &mut Vec<GuiViewportMenuRow>) {
        let marks = GuiShellAction::SetSketchConstraintMarks;
        let (d, s, i) = (
            self.spatial_dynamic_dimension(),
            self.spatial_snap_object(),
            self.spatial_infer_constraints(),
        );
        let toggles = [
            ("Dynamic Dimension", "Sketch3D.DynamicDimension", d),
            ("Snap Object", "Sketch3D.SnapObject", s),
            ("Infer Constraints", "Sketch3D.InferConstraints", i),
        ];
        for (label, cmd, on) in toggles {
            rows.push(checked_row(label, GuiShellAction::Command(cmd), on));
        }
        rows.push(row("Show All Constraints", marks(true)));
        rows.push(row("Hide All Constraints", marks(false)));
    }

    fn active_mark_for_menu(&self) -> Option<u64> {
        let selected_items = !self.selected_model_items().is_empty();
        self.selected_spatial_mark().or_else(|| {
            (!selected_items)
                .then_some(self.frame.viewport_menu.relation)
                .flatten()
        })
    }

    /// The rows for the point or the curve below the click. An item without relations has only
    /// the row that asks for an item.
    fn item_relation_rows(&self) -> Vec<GuiViewportMenuRow> {
        let show = GuiShellAction::Command("Sketch3D.ShowConstraints");
        let mut rows = vec![row("Show Constraints", show)];
        if let Some(item) = self.clicked_spatial_entity() {
            self.push_relation_removal_rows(&mut rows, item);
        }
        rows.extend(self.edit_owner_row());
        if self.has_multiple_spatial_pick_candidates() {
            let cue = GuiShellAction::SketchPickCue(GuiPickCueChoice::ShowList(true));
            rows.push(row("Select Other...", cue));
        }
        rows.extend(self.center_point_rows());
        rows.extend(self.selected_spatial_entity_rows());
        rows
    }

    /// The row that opens the sketch of the selected item.
    fn edit_owner_row(&self) -> Option<GuiViewportMenuRow> {
        let item = self.selected_model_items().first()?;
        Some(match planar_owner(item) {
            Some(_) => {
                let edit = GuiShellAction::RunCommand(EDIT_PLANAR_OWNER.into());
                row("Edit Sketch", edit)
            }
            None => {
                let edit = GuiShellAction::Command("Sketch3D.Edit");
                row("Edit 3D Sketch", edit)
            }
        })
    }

    /// Open the 2D sketch of the selected item. Only one sketch can be open, thus the 3D sketch
    /// is finished first.
    pub(super) fn edit_planar_owner(&mut self) -> Result<(), String> {
        let item = self.selected_model_items().first();
        let sketch = item.and_then(|item| planar_owner(item));
        let sketch = sketch.ok_or("Edit Sketch: expected a selected item of a 2D sketch")?;
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Edit Sketch: expected an open document")?;
        self.finish_spatial_sketch()?;
        self.edit_sketch(document.raw(), sketch)
    }

    /// The rows for a point, a curve, or a dimension of a 2D sketch.
    fn planar_item_rows(&self) -> Option<Vec<GuiViewportMenuRow>> {
        let item = self.selected_model_items().first()?;
        let sketch = planar_owner(item)?;
        if item.starts_with(PLANAR_DIMENSION) {
            let edit = GuiDimensionAction::OpenProperties;
            let edit = GuiShellAction::Dimension(edit);
            return Some(vec![row("Dimension Properties", edit)]);
        }
        let entity = item.rsplit_once('/')?.1.parse().ok()?;
        let part = self.workspace.active_document()?.as_part()?;
        let mut sketches = part.document().sketches().sketches().iter();
        let geometry = sketches.find(|it| it.id() == sketch)?.geometry();
        let entity = SketchLocalEntityId(entity);
        let is_plain = geometry.line(entity).is_ok() || geometry.point(entity).is_ok();
        let comb = GuiShellAction::RunCommand(CURVATURE_COMB.into());
        let rows = (!is_plain).then(|| row("Display Curvature", comb));
        Some(rows.into_iter().collect())
    }

    fn push_relation_removal_rows(&self, rows: &mut Vec<GuiViewportMenuRow>, item: u64) {
        let all: Vec<u64> = self.relations_of_item(item).into_iter().collect();
        let fixed: Vec<u64> = all.iter().copied().filter(|id| self.is_fix(*id)).collect();
        let remove = GuiShellAction::RemoveSpatialRelations;
        if !fixed.is_empty() {
            rows.push(row("Remove Fix Constraints", remove(fixed)));
        }
        rows.push(row("Delete Constraints", remove(all)));
    }

    fn selected_spatial_entity_rows(&self) -> Vec<GuiViewportMenuRow> {
        if let Some(rows) = self.special_selection_rows() {
            return rows;
        }
        let (id, is_point) = if let Some(id) = self.selected_spatial_id("entity:") {
            (id, false)
        } else if let Some(id) = self.selected_spatial_id("point:") {
            (id, true)
        } else {
            return Vec::new();
        };
        let mut rows = entity_menu_rows(self.workspace.spatial_entity_menu_flags(id, is_point));
        if let Some(repeat) = self.repeat_spatial_entity_row(id, is_point) {
            rows.insert(0, repeat);
        }
        if !is_point {
            self.append_special_curve_rows(id, &mut rows);
        }
        rows
    }

    fn repeat_spatial_entity_row(&self, id: u64, is_point: bool) -> Option<GuiViewportMenuRow> {
        let last = self.workspace.repl().scrollback().last_command();
        let again = REPEATED_EDITS.iter().find(|(_, edit)| last == Some(*edit));
        if let Some((label, edit)) = again {
            return Some(row(label, GuiShellAction::Command(edit)));
        }
        let (label, cmd) = if is_point {
            self.repeat_point_label_and_cmd(id)?
        } else {
            self.repeat_curve_label_and_cmd(id)?
        };
        Some(row(label, GuiShellAction::Command(cmd)))
    }

    fn repeat_point_label_and_cmd(&self, id: u64) -> Option<(&'static str, &'static str)> {
        let part = self.workspace.active_document()?.as_part()?;
        let sketch = part
            .document()
            .sketches()
            .spatial_sketches()
            .iter()
            .find(|s| s.editing())?;
        let on_cv = sketch
            .splines()
            .iter()
            .any(|s| !s.is_interpolation() && s.control_vertices.iter().any(|p| p.0 == id));
        on_cv.then_some((
            "Repeat Control Vertex Spline",
            "Sketch3D.ControlPointSpline",
        ))
    }

    fn repeat_curve_label_and_cmd(&self, id: u64) -> Option<(&'static str, &'static str)> {
        let part = self.workspace.active_document()?.as_part()?;
        let sketches = part.document().sketches().spatial_sketches();
        let sketch = sketches.iter().find(|s| s.editing())?;
        if sketch.lines().iter().any(|l| l.id.0 == id) {
            return Some(("Repeat Line", "Sketch3D.Line"));
        }
        if sketch.arcs().iter().any(|a| a.id.0 == id) {
            return Some(repeat_arc_label_and_cmd(self.spatial_arc_center_mode()));
        }
        let s = sketch.splines().iter().find(|s| s.id.0 == id)?;
        Some(repeat_spline_label_and_cmd(s.is_interpolation()))
    }

    fn special_selection_rows(&self) -> Option<Vec<GuiViewportMenuRow>> {
        if let Some(rows) = self.planar_item_rows() {
            return Some(rows);
        }
        if self.selected_spatial_id(SPATIAL_DIMENSION).is_some() {
            let props = GuiShellAction::Dimension(GuiDimensionAction::OpenProperties);
            return Some(vec![row("Dimension Properties", props), delete_row()]);
        }
        if self
            .selected_spatial_id(crate::runtime::selected_strokes::HELIX_AXIS_KEY)
            .is_some()
            || self
                .selected_spatial_id("occurrence:spline_handle:")
                .is_some()
        {
            return Some(construction_aux_rows(false));
        }
        self.selected_spatial_id(crate::runtime::selected_strokes::SPLINE_POLYGON_KEY)
            .map(|_| construction_aux_rows(true))
    }

    fn append_special_curve_rows(&self, id: u64, rows: &mut Vec<GuiViewportMenuRow>) {
        let properties = GuiShellAction::RunCommand(CURVE_PROPERTIES.into());
        rows.push(row("Properties...", properties));
        if self.is_included_curve(id) {
            push_included_curve_rows(rows);
        }
        if self.is_helical_curve(id) {
            push_helical_curve_rows(rows);
        }
    }

    fn is_helical_curve(&self, id: u64) -> bool {
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return false;
        };
        part.document()
            .sketches()
            .spatial_sketches()
            .iter()
            .filter(|s| s.editing())
            .any(|s| s.helices().iter().any(|h| h.id.0 == id))
    }

    fn is_included_curve(&self, id: u64) -> bool {
        let Some(part) = self.workspace.active_document().and_then(|it| it.as_part()) else {
            return false;
        };
        part.document()
            .sketches()
            .spatial_sketches()
            .iter()
            .filter(|s| s.editing())
            .any(|s| s.included_curves().iter().any(|c| c.id.0 == id))
    }

    fn selected_spatial_id(&self, prefix: &str) -> Option<u64> {
        self.selected_model_items()
            .iter()
            .find_map(|item| item.strip_prefix(prefix)?.parse().ok())
    }

    fn center_point_rows(&self) -> Vec<GuiViewportMenuRow> {
        let is_point = self
            .selected_model_items()
            .iter()
            .any(|item| item.starts_with("point:"));
        if !is_point {
            return Vec::new();
        }
        vec![
            GuiViewportMenuRow {
                checked: true,
                ..row("Center Point", GuiShellAction::ToggleCenterPointFormat)
            },
            row("3D Transform", GuiShellAction::RunCommand(TRANSFORM.into())),
        ]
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

/// The 2D sketch that has the item, such as `sketch:2/entity/7`.
fn planar_owner(item: &str) -> Option<DocumentSketchId> {
    let mut kinds = ["sketch:", PLANAR_DIMENSION].iter();
    let item = kinds.find_map(|kind| item.strip_prefix(kind))?;
    item.split_once('/')?.0.parse().ok().map(DocumentSketchId)
}

type EntityMenuFlags = (bool, bool, bool, Option<bool>, Option<bool>, bool);

fn entity_menu_rows(flags: EntityMenuFlags) -> Vec<GuiViewportMenuRow> {
    let (is_eq, is_cv, is_interp, poly, construction, has_curv) = flags;
    let mut rows = Vec::new();
    if is_eq {
        let edit = GuiShellAction::Command("Sketch3D.EquationCurve");
        rows.push(row("Edit Equation Curve", edit));
    }
    push_common_entity_rows(&mut rows);
    push_spline_rows(is_cv, is_interp, poly, &mut rows);
    push_format_rows(construction, has_curv, &mut rows);
    rows
}

fn push_helical_curve_rows(rows: &mut Vec<GuiViewportMenuRow>) {
    let edit = GuiShellAction::Command("Sketch3D.HelicalCurve");
    rows.insert(0, row("Edit Helical Curve", edit));
    if !rows.iter().any(|r| r.label == "Display Curvature") {
        let comb = GuiShellAction::RunCommand(CURVATURE_COMB.into());
        rows.push(row("Display Curvature", comb));
    }
}

fn push_included_curve_rows(rows: &mut Vec<GuiViewportMenuRow>) {
    let repeat = GuiShellAction::Command("Sketch3D.IncludeGeometry");
    rows.insert(0, row("Repeat Include Geometry", repeat));
    rows.push(row("Break Link", GuiShellAction::Command(BREAK_LINK)));
    let run = |label, command: &str| row(label, GuiShellAction::RunCommand(command.into()));
    rows.push(run("Insert Point", "Sketch3D.Point"));
    rows.push(row(
        "Find in Browser",
        GuiShellAction::Command(FIND_IN_BROWSER),
    ));
    rows.push(run("Previous View", "View.Previous"));
    rows.push(run("Home View", "View.Home"));
    rows.push(run("Help Topics", "Help.CommandManual"));
}

fn delete_row() -> GuiViewportMenuRow {
    let delete = GuiShellAction::RunCommand(DELETE_IN_SPATIAL_SKETCH.into());
    row("Delete", delete)
}

fn push_common_entity_rows(rows: &mut Vec<GuiViewportMenuRow>) {
    rows.push(delete_row());
    rows.push(row("Copy", GuiShellAction::Command("Edit.Copy")));
    rows.push(row("Measure", GuiShellAction::Command("Inspect.Measure")));
    rows.push(row("Export Object", GuiShellAction::Command("File.Export")));
}

fn push_spline_rows(
    is_cv: bool,
    is_interp: bool,
    poly: Option<bool>,
    rows: &mut Vec<GuiViewportMenuRow>,
) {
    if is_cv {
        push_cv_spline_rows(rows);
    }
    if is_interp {
        push_interp_spline_rows(rows);
    }
    if let Some(checked) = poly {
        let cmd = GuiShellAction::Command("Sketch3D.PolygonVisibility");
        rows.push(checked_row("Polygon Visibility", cmd, checked));
    }
}

fn push_cv_spline_rows(rows: &mut Vec<GuiViewportMenuRow>) {
    let convert = GuiShellAction::Command(TO_INTERPOLATION);
    rows.push(row("Convert to Interpolation", convert));
    rows.push(row(
        "Insert Vertex",
        GuiShellAction::Command("Sketch3D.Point"),
    ));
}

fn push_interp_spline_rows(rows: &mut Vec<GuiViewportMenuRow>) {
    rows.push(row("Convert to CV Spline", GuiShellAction::Command(TO_CV)));
    rows.push(row(
        "Fit Method",
        GuiShellAction::Command("Sketch3D.Spline"),
    ));
    rows.push(row(
        "Insert Point",
        GuiShellAction::Command("Sketch3D.Point"),
    ));
    rows.push(row(
        "Spline Tension",
        GuiShellAction::Command("Sketch3D.Spline"),
    ));
}

fn push_format_rows(
    construction: Option<bool>,
    has_curv: bool,
    rows: &mut Vec<GuiViewportMenuRow>,
) {
    if let Some(checked) = construction {
        let cmd = GuiShellAction::Command(CONSTRUCTION);
        rows.push(checked_row("Construction", cmd, checked));
    }
    if has_curv {
        let comb = GuiShellAction::RunCommand(CURVATURE_COMB.into());
        rows.push(row("Display Curvature", comb));
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}

fn repeat_arc_label_and_cmd(center: bool) -> (&'static str, &'static str) {
    let label = if center {
        "Repeat Center Arc"
    } else {
        "Repeat Three Point Arc"
    };
    (label, "Sketch3D.Arc")
}

fn repeat_spline_label_and_cmd(interp: bool) -> (&'static str, &'static str) {
    if interp {
        ("Repeat Interpolation Spline", "Sketch3D.Spline")
    } else {
        (
            "Repeat Control Vertex Spline",
            "Sketch3D.ControlPointSpline",
        )
    }
}

fn checked_row(label: &str, action: GuiShellAction, checked: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        checked,
        ..row(label, action)
    }
}

fn construction_aux_rows(is_polygon: bool) -> Vec<GuiViewportMenuRow> {
    let constr = GuiShellAction::Command(CONSTRUCTION);
    let mut rows = vec![checked_row("Construction", constr, true)];
    if is_polygon {
        let poly = GuiShellAction::Command("Sketch3D.PolygonVisibility");
        rows.push(checked_row("Polygon Visibility", poly, true));
        rows.push(row(
            "Insert Vertex",
            GuiShellAction::Command("Sketch3D.Point"),
        ));
    }
    rows.push(row("Delete", GuiShellAction::DeleteSketchSelection));
    rows.push(row(
        "Finish 3D Sketch",
        GuiShellAction::Command("Sketch3D.Finish"),
    ));
    rows
}
