// SPDX-License-Identifier: GPL-2.0-only

//! The mouse on the dimension labels and the relation marks of the open sketch (#4308).
//!
//! The last frame tells where the marks are. A click selects a mark, and a dimension label also
//! follows the mouse while the user holds the button.

use super::{
    DesktopRuntime,
    part_panels::{bounds_contain, point_hits_any_widget},
};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_gui::{
    GuiAccessibleRole, GuiAccessibleWidget, GuiDimensionLabel, GuiDimensionLabelRole,
    GuiSketchMark, GuiSketchSelectionPriority,
};
use oblikovati_workspace::DocumentFiles;

/// A shorter movement during a click is not a drag.
pub(super) const DRAG_START_PIXELS: i32 = 4;

#[derive(Default)]
pub(super) struct SketchMarkState {
    /// The marks of the last frame.
    pub(super) shown: Vec<GuiSketchMark>,
    /// The texts of the last frame that are not in the document yet.
    previews: Vec<String>,
    drag: Option<LabelDrag>,
    /// What a click selects first where an entity is under a dimension label.
    pub(super) priority: GuiSketchSelectionPriority,
    /// The entity under the cursor gets the click, not the label.
    pub(super) entity_first: bool,
    /// The geometry that stays blue beside the selected relation.
    pub(super) beside: Option<super::geometry_beside_mark::GeometryBesideMark>,
}

#[derive(Clone, Copy)]
struct LabelDrag {
    dimension: u64,
    start: [i32; 2],
    offset: [i32; 2],
    moves: bool,
}

impl LabelDrag {
    const fn new(dimension: u64, start: [i32; 2]) -> Self {
        Self {
            dimension,
            start,
            offset: [0; 2],
            moves: false,
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Keep the texts that follow the pointer or a pattern while a tool runs.
    pub(super) fn note_preview_labels(&mut self, labels: &[GuiDimensionLabel]) {
        let previews = labels
            .iter()
            .filter(|label| label.role == GuiDimensionLabelRole::Preview);
        self.frame.marks.previews = previews.map(|label| label.text.clone()).collect();
    }

    /// The text of a preview is at the pointer, thus it must not take the click of its own tool.
    /// The label also disappeared in each second frame, because the pointer was above it (#4430).
    pub(super) fn is_preview_label(&self, widget: &GuiAccessibleWidget) -> bool {
        let mut texts = self.frame.marks.previews.iter();
        widget.role == GuiAccessibleRole::StaticText && texts.any(|text| *text == widget.label)
    }

    /// The marks at `position` that no panel covers, the one above the others first.
    pub(super) fn marks_at(&self, position: [i32; 2]) -> Vec<GuiSketchMark> {
        if self.frame.popup_open {
            return Vec::new();
        }
        // The view draws the last one above the others, and the user means the one that he sees.
        let marks = self.frame.marks.shown.iter().rev().copied();
        let under = marks.filter(|mark| bounds_contain(mark.bounds, position));
        let mut hits: Vec<_> = under.collect();
        // A label is also a widget of the frame; each other widget there covers the marks.
        let widgets = self.frame.accessible_widgets.iter();
        let own = |bounds| {
            hits.iter()
                .any(|mark: &GuiSketchMark| mark.bounds == bounds)
        };
        let mut covers = widgets.filter(|widget| !own(widget.bounds));
        if covers.any(|widget| point_hits_any_widget(std::slice::from_ref(widget), position)) {
            hits.clear();
        }
        hits
    }

    /// The mark that a click at `position` selects. Marks at one place follow each other, one for
    /// each click.
    fn mark_to_select(&self, position: [i32; 2]) -> Option<GuiSketchMark> {
        let hits = self.marks_at(position);
        let selected = self.workspace.selected_sketch_constraints();
        let last = hits
            .iter()
            .rposition(|mark| selected.contains(&mark.constraint));
        let next = last.map_or(0, |index| (index + 1) % hits.len());
        hits.get(next).copied()
    }

    pub(super) fn marks_take_the_mouse(&self) -> bool {
        self.active_sketch().is_some()
            && self.frame.sketch_move.is_none()
            && self.workspace.repl().active_tool().is_none()
            && !self.workspace.sketch_measure_runs()
    }

    /// Select the mark at `position`, and start the drag of a dimension label. `None` when there is
    /// no mark. `Some(false)` for a label: the window must see the click, because a double-click
    /// opens the editor of the value.
    pub(super) fn press_sketch_mark(&mut self, position: [i32; 2], extend: bool) -> Option<bool> {
        if !self.marks_take_the_mouse() {
            return None;
        }
        if self.entity_has_priority(position) {
            return Some(self.select_in_sketch(position, extend));
        }
        let mark = self.mark_to_select(position)?;
        self.select_clicked_mark(mark, position, extend);
        self.frame.marks.drag = mark
            .dimension
            .then_some(LabelDrag::new(mark.constraint, position));
        Some(!mark.dimension)
    }

    /// A click on a relation keeps the color of the selected geometry (ellipse-25). With `extend`
    /// the geometry itself stays selected.
    fn select_clicked_mark(&mut self, mark: GuiSketchMark, position: [i32; 2], extend: bool) {
        let keeps = !mark.dimension && !extend;
        let beside = if keeps {
            self.geometry_to_keep()
        } else {
            Vec::new()
        };
        if !self
            .workspace
            .select_sketch_constraint(mark.constraint, extend)
        {
            return;
        }
        self.keep_beside_mark(beside);
        self.note_selected_mark_pick(position);
    }

    fn note_selected_mark_pick(&mut self, position: [i32; 2]) {
        let near = self
            .sketch_position(position)
            .ok()
            .map(|(point, radius)| self.workspace.sketch_entities_near(point, radius))
            .unwrap_or_default();
        self.note_sketch_pick(position, &near);
        self.report_sketch_selection();
    }

    /// Move the held label to the cursor.
    pub(super) fn drag_sketch_label(&mut self, position: [i32; 2]) {
        let Some(drag) = self.frame.marks.drag.as_mut() else {
            return;
        };
        drag.offset = [0, 1].map(|axis| position[axis] - drag.start[axis]);
        drag.moves |= drag
            .offset
            .iter()
            .any(|side| side.abs() >= DRAG_START_PIXELS);
    }

    /// Keep the new place of the held label.
    pub(super) fn release_sketch_label(&mut self, position: [i32; 2]) {
        self.drag_sketch_label(position);
        let Some(drag) = self.frame.marks.drag.take().filter(|drag| drag.moves) else {
            return;
        };
        self.status_message = match self.place_label(drag) {
            Ok(()) => "Moved the dimension".into(),
            Err(reason) => reason,
        };
    }

    fn place_label(&mut self, drag: LabelDrag) -> Result<(), String> {
        let dimension = drag.dimension;
        let labels = self.build_frame_commands().dimension_labels.into_iter();
        let anchor = labels
            .filter(|label| label.edit.as_ref().map(|edit| edit.constraint) == Some(dimension))
            .map(|label| label.pixel)
            .next();
        let anchor = anchor.ok_or_else(|| {
            format!("dimension {dimension}: expected a visible label in the open sketch")
        })?;
        let target = [0, 1].map(|axis| anchor[axis] + drag.offset[axis]);
        let (point, _) = self.sketch_position(target)?;
        let moved = self.workspace.move_sketch_dimension(dimension, point);
        moved.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(|_| ())
    }

    /// The dimension that follows the mouse, and its distance from its saved place in pixels.
    pub(super) fn dragged_label(&self) -> Option<(u64, [i32; 2])> {
        let drag = self.frame.marks.drag.filter(|drag| drag.moves)?;
        Some((drag.dimension, drag.offset))
    }

    pub(super) fn cancel_label_drag(&mut self) -> bool {
        self.frame.marks.drag.take().is_some()
    }

    /// The mark under the cursor; a click selects it.
    pub(super) fn hovered_mark(&self) -> Option<u64> {
        if !self.marks_take_the_mouse() || self.frame.marks.entity_first {
            return None;
        }
        let mark = self.mark_to_select(self.sketch_cursor()?)?;
        Some(mark.constraint)
    }

    /// The entities that the sketch shows as selected: those of the open notice about a refused
    /// relation, or of the selected relations with the geometry that a click on a mark kept.
    pub(super) fn entities_of_marks(&self) -> Vec<u64> {
        if self.frame.constraint_dialog.is_some() {
            return self.frame.sketch_input.refused.clone();
        }
        let mut marked = self.entities_of_relations(&self.workspace.selected_sketch_constraints());
        marked.extend(self.geometry_beside_mark());
        marked
    }

    /// The entities of the relation below the pointer. They have their own color.
    pub(super) fn entities_of_hovered_mark(&self) -> Vec<u64> {
        let hovered = self.hovered_mark();
        self.entities_of_relations(hovered.as_slice())
    }

    fn entities_of_relations(&self, marked: &[u64]) -> Vec<u64> {
        if marked.is_empty() {
            return Vec::new();
        }
        let open = self.active_sketch().map(|sketch| sketch.0);
        self.frame
            .annotations
            .iter()
            .filter_map(|row| relation_entities_if_marked(row, open, marked))
            .flatten()
            .copied()
            .collect()
    }
}

fn relation_entities_if_marked<'a>(
    row: &'a SketchAnnotation,
    open: Option<u64>,
    marked: &[u64],
) -> Option<&'a [u64]> {
    match row {
        SketchAnnotation::Relation {
            sketch,
            constraint,
            related,
            ..
        } if Some(*sketch) == open && marked.contains(constraint) => Some(related.as_slice()),
        _ => None,
    }
}
