// SPDX-License-Identifier: GPL-2.0-only
//! The relation marks of the open 3D sketch: which ones the window shows, and which one the user
//! selected (#4431). The document does not store this, thus it is not in Undo.

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_gui::{GuiCommandState, GuiConstraintFilters, GuiShellAction};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

const CHOOSE_PROMPT: &str = "Select curve or point to show constraints";

#[derive(Default)]
pub(in crate::runtime) struct SpatialMarks {
    sketch: Option<(DocumentId, DocumentSketchId)>,
    /// The user asked for the marks of all relations.
    all: bool,
    shown: BTreeSet<u64>,
    hidden: BTreeSet<u64>,
    selected: Option<u64>,
    /// Show Constraints runs, and a click shows the marks of an item.
    choosing: bool,
    /// The relations of the last item that Show Constraints took; their marks are red.
    explained: BTreeSet<u64>,
    filters: GuiConstraintFilters,
    dialog_open: bool,
}

impl SpatialMarks {
    /// True for a mark of the open 3D sketch that the user wants to see.
    pub(in crate::runtime) fn shows(&self, sketch: u64, constraint: u64, text: &str) -> bool {
        let chosen = self.shown.contains(&constraint);
        let visible = chosen || (self.all && !self.hidden.contains(&constraint));
        self.sketch.is_some_and(|(_, id)| id.0 == sketch) && visible && self.filters.shows(text)
    }

    pub(in crate::runtime) fn is_selected(&self, sketch: u64, constraint: u64) -> bool {
        self.sketch.is_some_and(|(_, id)| id.0 == sketch) && self.has_focus(constraint)
    }

    fn has_focus(&self, constraint: u64) -> bool {
        self.selected == Some(constraint) || self.explained.contains(&constraint)
    }

    fn show_all(&mut self, all: bool) {
        self.all = all;
        self.shown.clear();
        self.hidden.clear();
        self.selected = None;
    }

    pub(in crate::runtime) fn end_choice(&mut self) {
        self.choosing = false;
        self.explained.clear();
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The marks of a different sketch start hidden; the filters are for all 3D sketches.
    pub(in crate::runtime) fn follow_spatial_marks(&mut self) {
        let open = self.open_spatial_sketch();
        let marks = &mut self.frame.spatial_marks;
        if marks.sketch != open {
            *marks = SpatialMarks {
                sketch: open,
                filters: marks.filters,
                ..SpatialMarks::default()
            };
        }
    }

    /// Run a command for the marks of the 3D sketch; false for each other command.
    pub(in crate::runtime) fn try_spatial_marks_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let task: fn(&mut Self) = match command {
            "Sketch3D.ShowConstraints" => Self::choose_marks,
            "Sketch3D.ShowAllConstraints" => |rt| rt.show_spatial_marks(true),
            "Sketch3D.HideAllConstraints" => |rt| rt.show_spatial_marks(false),
            "Sketch3D.ConstraintVisibility" => |rt| rt.frame.spatial_marks.dialog_open = true,
            _ => return Ok(false),
        };
        if self.open_spatial_sketch().is_none() {
            return Err(format!("{command}: expected an open 3D sketch"));
        }
        self.follow_spatial_marks();
        task(self);
        Ok(true)
    }

    fn choose_marks(&mut self) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.end_canvas_tools();
        // An empty sketch has nothing to select, thus the command does not start.
        if self.open_sketch_is_empty() {
            self.status_message = "Ready".into();
            return;
        }
        self.frame.spatial_marks.choosing = true;
        self.status_message = CHOOSE_PROMPT.into();
    }

    fn open_sketch_is_empty(&self) -> bool {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches());
        let open = self.edited_spatial_sketch();
        let paths = sketches.zip(open).and_then(|(all, id)| {
            let sketch = all.spatial_sketches().iter().find(|it| it.id() == id)?;
            Some(sketch.points().is_empty() && all.spatial_sketch_paths(id)?.is_empty())
        });
        paths.unwrap_or(true)
    }

    fn show_spatial_marks(&mut self, all: bool) {
        self.frame.spatial_marks.show_all(all);
        self.clear_model_items();
        let state = if all { "visible" } else { "hidden" };
        self.status_message = format!("Constraint marks are {state}");
    }

    /// Escape ends Show Constraints (keeping the constraint cue), and a second Escape drops the
    /// selected mark or cue; false when none is active.
    pub(in crate::runtime) fn end_spatial_marks(&mut self) -> bool {
        let marks = &mut self.frame.spatial_marks;
        let (chose, open) = (marks.choosing, marks.dialog_open);
        marks.end_choice();
        marks.dialog_open = false;
        if chose || open {
            self.status_message = "Ready".into();
            return true;
        }
        if marks.selected.take().is_some() || self.clear_spatial_mark_cue() {
            self.status_message = "Ready".into();
            return true;
        }
        false
    }

    /// Show the marks of the item at `position`; false when Show Constraints does not run.
    pub(in crate::runtime) fn choose_marks_at(&mut self, position: [i32; 2]) -> bool {
        if !self.frame.spatial_marks.choosing {
            return false;
        }
        self.status_message = match self.point_or_curve_at(position) {
            Ok(Some(item)) => self.explain_item_marks(position, item),
            Ok(None) => format!("{CHOOSE_PROMPT}: nothing suitable at this point"),
            Err(cause) => cause,
        };
        true
    }

    fn explain_item_marks(&mut self, position: [i32; 2], item: u64) -> String {
        let found = self.relations_of_item(item);
        let count = found.len();
        let marks = &mut self.frame.spatial_marks;
        marks.hidden.retain(|id| !found.contains(id));
        marks.shown.extend(&found);
        marks.explained = found.clone();
        self.note_explained_marks(position, &found);
        format!("{count} constraints")
    }

    pub(in crate::runtime) fn relations_of_item(&self, item: u64) -> BTreeSet<u64> {
        let relations = self.spatial_relation_rows();
        let of_item = relations.filter(|(_, related)| related.contains(&item));
        of_item.map(|(id, _)| id).collect()
    }

    /// The identity and the items of each relation of the open 3D sketch.
    pub(in crate::runtime) fn spatial_relation_rows(&self) -> impl Iterator<Item = (u64, &[u64])> {
        let open = self.frame.spatial_marks.sketch.map(|(_, id)| id.0);
        self.frame
            .annotations
            .iter()
            .filter_map(move |row| match row {
                SketchAnnotation::Relation {
                    sketch,
                    constraint,
                    related,
                    ..
                } if Some(*sketch) == open => Some((*constraint, related.as_slice())),
                _ => None,
            })
    }

    /// The marks that cover `position`, and then the marks of the point there.
    pub(in crate::runtime) fn spatial_marks_at(
        &mut self,
        position: [i32; 2],
        point: Option<u64>,
    ) -> Vec<u64> {
        self.follow_spatial_marks();
        let marks = self.marks_at(position).into_iter();
        let marks = marks.filter(|mark| !mark.dimension);
        let mut found: Vec<u64> = marks.map(|mark| mark.constraint).collect();
        let shown = self.sketch_relation_glyphs().into_iter();
        let shown: BTreeSet<u64> = shown.map(|glyph| glyph.constraint.0).collect();
        let of_point = point.map(|id| self.relations_of_item(id));
        for id in of_point.into_iter().flatten() {
            if shown.contains(&id) && !found.contains(&id) {
                found.push(id);
            }
        }
        found
    }

    pub(in crate::runtime) fn choose_spatial_mark(&mut self, constraint: u64) {
        self.clear_model_items();
        self.frame.spatial_marks.selected = Some(constraint);
        self.status_message = "1 item selected".into();
    }

    pub(in crate::runtime) fn drop_spatial_mark(&mut self) {
        self.frame.spatial_marks.selected = None;
    }

    /// The items of the selected relation, as the view outlines them.
    pub(in crate::runtime) fn items_of_spatial_mark(&self) -> Option<Vec<String>> {
        let marks = &self.frame.spatial_marks;
        let rows = self.spatial_relation_rows();
        let rows = rows.filter(|(id, _)| marks.has_focus(*id));
        let items: BTreeSet<String> = rows.flat_map(|(_, items)| self.outlined(items)).collect();
        (!items.is_empty()).then(|| items.into_iter().collect())
    }

    /// The items of the relation `constraint`, as the view outlines them.
    pub(in crate::runtime) fn items_of_relation(&self, constraint: u64) -> Vec<String> {
        let mut rows = self.spatial_relation_rows();
        let row = rows.find(|(id, _)| *id == constraint);
        row.map(|(_, related)| self.outlined(related))
            .unwrap_or_default()
    }

    /// The point of a relation tells its place, thus the curve of the relation stays plain.
    fn outlined(&self, related: &[u64]) -> Vec<String> {
        let points = related.iter().filter(|id| self.is_spatial_point(**id));
        let points: Vec<String> = points.map(|id| format!("point:{id}")).collect();
        if !points.is_empty() {
            return points;
        }
        let curves = related.iter().filter(|id| self.is_spatial_curve(**id));
        curves.map(|id| format!("entity:{id}")).collect()
    }

    fn is_spatial_point(&self, id: u64) -> bool {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let mut points = sketches.into_iter().flatten().flat_map(|it| it.points());
        points.any(|point| point.id.0 == id)
    }

    fn is_spatial_curve(&self, id: u64) -> bool {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches());
        sketches.is_some_and(|all| all.spatial_curve_path(id).is_some())
    }

    pub(in crate::runtime) fn selected_spatial_mark(&self) -> Option<u64> {
        self.frame.spatial_marks.selected
    }

    pub(in crate::runtime) fn is_spatial_mark_focused(&self, constraint: u64) -> bool {
        self.frame.spatial_marks.has_focus(constraint)
    }

    pub(in crate::runtime) fn is_spatial_mark_visible(&self, constraint: u64) -> bool {
        let marks = &self.frame.spatial_marks;
        marks.shown.contains(&constraint) || (marks.all && !marks.hidden.contains(&constraint))
    }

    /// Run a row of the menu or the dialog in a 3D sketch; false for each other action.
    pub(in crate::runtime) fn try_spatial_mark_action(&mut self, action: &GuiShellAction) -> bool {
        if let GuiShellAction::BrowserChoice { choice, .. } = action
            && self.try_route_sketch3d_browser_choice(choice)
        {
            return true;
        }
        if let GuiShellAction::SelectBrowserFeature { feature, .. } = action
            && self.try_route_sketch3d_browser_feature(*feature)
        {
            return true;
        }
        if self.open_spatial_sketch().is_none() {
            return false;
        }
        self.follow_spatial_marks();
        self.apply_spatial_mark_action(action)
    }

    fn apply_spatial_mark_action(&mut self, action: &GuiShellAction) -> bool {
        match action {
            GuiShellAction::SetSketchConstraintMarks(all) => self.show_spatial_marks(*all),
            GuiShellAction::HideSketchConstraint(id) => self.hide_spatial_mark(*id),
            GuiShellAction::SetConstraintFilters(filters) => {
                self.frame.spatial_marks.filters = *filters;
            }
            GuiShellAction::CloseConstraintFilters => self.frame.spatial_marks.dialog_open = false,
            _ => return false,
        }
        true
    }

    fn hide_spatial_mark(&mut self, constraint: u64) {
        let marks = &mut self.frame.spatial_marks;
        marks.shown.remove(&constraint);
        marks.hidden.insert(constraint);
        marks.selected = None;
        self.status_message = "The constraint mark is hidden".into();
    }

    pub(in crate::runtime) fn apply_constraint_filters(&self, commands: &mut GuiCommandState) {
        let marks = &self.frame.spatial_marks;
        commands.constraint_filters = marks.dialog_open.then_some(marks.filters);
    }
}
