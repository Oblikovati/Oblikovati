// SPDX-License-Identifier: GPL-2.0-only
//! What the sheet shows for the running command and for the selection of the user.

use super::{dimension, dimension_set, items, pick};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::SheetInk;
use oblikovati_gui::{GuiSheetMark, GuiSheetTool};
use oblikovati_workspace::DocumentFiles;

type PreviewLine = (SheetInk, Vec<[f64; 2]>);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The selected geometry, and the dimension as it would be at the pointer.
    pub(in crate::runtime) fn shown_sheet_tool(&self) -> GuiSheetTool {
        let (preview, marks, follows_pointer) = self.sheet_preview_and_marks();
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

    fn sheet_preview_and_marks(&self) -> (Vec<PreviewLine>, Vec<GuiSheetMark>, bool) {
        let auxiliary = self.auxiliary_preview();
        let follows_pointer = auxiliary.is_some() || self.follows_pointer();
        let guide = auxiliary.as_ref().map(|shown| shown.guide.clone());
        let mut preview: Vec<_> = self
            .ghost_lines()
            .into_iter()
            .chain(guide)
            .map(|line| (SheetInk::Dimension, line))
            .collect();
        let mut marks = self.handles();
        marks.extend(auxiliary.map(|shown| shown.mark));
        for (ink, name, line) in self.named_lines() {
            marks.push(items::line_mark(name, &line));
            preview.push((ink, line));
        }
        (preview, marks, follows_pointer)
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
        let mut out = Vec::new();
        self.push_sketch_and_break_lines(&mut out);
        self.push_dimension_lines(&mut out);
        self.push_table_and_pick_lines(&mut out);
        out
    }

    fn push_sketch_and_break_lines(&self, out: &mut Vec<(SheetInk, &'static str, Vec<[f64; 2]>)>) {
        push_named(out, SheetInk::Dimension, "Break Guide", self.break_guide());
        push_named(
            out,
            SheetInk::Selected,
            "Selected Item",
            self.selected_item_lines(),
        );
        push_named(
            out,
            SheetInk::Selected,
            "Sketch Curve",
            self.open_sketch_lines(),
        );
        out.extend(
            self.used_lines()
                .into_iter()
                .map(|(n, l)| (SheetInk::Selected, n, l)),
        );
    }

    fn push_dimension_lines(&self, out: &mut Vec<(SheetInk, &'static str, Vec<[f64; 2]>)>) {
        out.extend(
            self.ordinate_ghosts()
                .into_iter()
                .map(|(n, l)| (SheetInk::Dimension, n, l)),
        );
        push_named(
            out,
            SheetInk::Selected,
            "Selected Dimension",
            self.highlighted_dimensions(),
        );
        push_named(
            out,
            SheetInk::Dimension,
            "Dimension Preview",
            self.baseline_ghosts(),
        );
    }

    fn push_table_and_pick_lines(&self, out: &mut Vec<(SheetInk, &'static str, Vec<[f64; 2]>)>) {
        push_named(
            out,
            SheetInk::Selected,
            "Selected Table",
            self.table_outline(),
        );
        let picks = self
            .frame
            .sheet_tool
            .picks
            .iter()
            .filter_map(pick::selected_line);
        push_named(out, SheetInk::Selected, "Selected Geometry", picks);
    }

    fn dimension_ghost(&self) -> Option<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        let location = tool.pointer.filter(|_| self.runs_general_dimension())?;
        let direction = tool.dimension_options.direction(&tool.picks);
        let planned = dimension::plan(&tool.picks, location, direction).ok()?;
        Some(dimension::ghost(planned, location))
    }
}

fn push_named(
    out: &mut Vec<(SheetInk, &'static str, Vec<[f64; 2]>)>,
    ink: SheetInk,
    label: &'static str,
    lines: impl IntoIterator<Item = Vec<[f64; 2]>>,
) {
    out.extend(lines.into_iter().map(|line| (ink, label, line)));
}
