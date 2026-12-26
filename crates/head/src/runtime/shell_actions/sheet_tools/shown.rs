// SPDX-License-Identifier: GPL-2.0-only
//! What the sheet shows for the running command and for the selection of the user.

use super::{dimension, dimension_set, items, pick};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::SheetInk;
use oblikovati_gui::{GuiSheetMark, GuiSheetTool};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The selected geometry, and the dimension as it would be at the pointer.
    pub(in crate::runtime) fn shown_sheet_tool(&self) -> GuiSheetTool {
        let auxiliary = self.auxiliary_preview();
        let follows_pointer = auxiliary.is_some() || self.follows_pointer();
        let guide = auxiliary.as_ref().map(|shown| shown.guide.clone());
        let lines = self.ghost_lines().into_iter().chain(guide);
        let mut preview: Vec<_> = lines.map(|line| (SheetInk::Dimension, line)).collect();
        let mut marks = self.handles();
        marks.extend(auxiliary.map(|shown| shown.mark));
        for (ink, name, line) in self.named_lines() {
            marks.push(items::line_mark(name, &line));
            preview.push((ink, line));
        }
        let tool = &self.frame.sheet_tool;
        GuiSheetTool {
            preview,
            follows_pointer,
            command: self.running_sheet_command(),
            marks,
            selected_text: tool.selected_text.clone(),
            fits: tool.fits,
            returns: tool.returns,
            drag: tool.drag.or_else(|| self.draws_text_box()),
            styles: self.offered_styles(),
            table: tool.table.selected().cloned(),
        }
    }

    /// The lines that the running command would make with a click at the pointer.
    fn ghost_lines(&self) -> Vec<Vec<[f64; 2]>> {
        let mut lines: Vec<Vec<[f64; 2]>> = Vec::new();
        lines.extend(self.dimension_ghost());
        lines.extend(self.panel_marks());
        lines.extend(self.leader_ghost());
        lines.extend(self.sketch_ghost());
        lines
    }

    /// The picture changes with each move of the pointer.
    fn follows_pointer(&self) -> bool {
        let has_dimensions = || {
            let sheet = self.active_sheet();
            sheet.is_some_and(|sheet| !sheet.dimensions.is_empty())
        };
        self.runs_general_dimension()
            || self.places_baseline()
            || has_dimensions()
            || self.places_break()
            || self.draws_sketch_shape()
    }

    /// What the user can take on the sheet, without the lines that have a name.
    fn handles(&self) -> Vec<GuiSheetMark> {
        let mut marks = self.view_marks();
        marks.extend(self.ordinate_label_marks());
        marks.extend(dimension_set::grips(&self.highlighted_dimensions()));
        marks.extend(self.table_handles());
        marks
    }

    /// The lines that the sheet shows with a name.
    fn named_lines(&self) -> Vec<(SheetInk, &'static str, Vec<[f64; 2]>)> {
        let picks = self
            .frame
            .sheet_tool
            .picks
            .iter()
            .filter_map(pick::selected_line);
        let picks = picks.map(|line| (SheetInk::Selected, "Selected Geometry", line));
        let guide = self.break_guide().into_iter();
        let selected = self.selected_item_lines().into_iter();
        let sketch = self.open_sketch_lines().into_iter();
        let used = self.used_lines().into_iter();
        let baseline = self.baseline_ghosts().into_iter();
        let guide = guide.map(|line| (SheetInk::Dimension, "Break Guide", line));
        let selected = selected.map(|line| (SheetInk::Selected, "Selected Item", line));
        let sketch = sketch.map(|line| (SheetInk::Selected, "Sketch Curve", line));
        let used = used.map(|(name, line)| (SheetInk::Selected, name, line));
        let baseline = baseline.map(|line| (SheetInk::Dimension, "Dimension Preview", line));
        let highlighted = self.highlighted_dimensions().into_iter();
        let highlighted = highlighted.map(|line| (SheetInk::Selected, "Selected Dimension", line));
        let ordinates = self.ordinate_ghosts().into_iter();
        let ordinates = ordinates.map(|(name, line)| (SheetInk::Dimension, name, line));
        let named = guide.chain(selected).chain(sketch).chain(used);
        let named = named.chain(ordinates);
        let named = named.chain(highlighted);
        let table = self.table_outline().into_iter();
        let table = table.map(|line| (SheetInk::Selected, "Selected Table", line));
        named.chain(baseline).chain(table).chain(picks).collect()
    }

    fn dimension_ghost(&self) -> Option<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        let location = tool.pointer.filter(|_| self.runs_general_dimension())?;
        let direction = tool.dimension_options.direction(&tool.picks);
        let planned = dimension::plan(&tool.picks, location, direction).ok()?;
        Some(dimension::ghost(planned, location))
    }
}
