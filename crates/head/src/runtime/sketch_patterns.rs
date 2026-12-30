// SPDX-License-Identifier: GPL-2.0-only
//! The sketch patterns in the window (#4430): the rows of the browser, the edit of a pattern, and the
//! message for a value that no pattern can have.

use super::{DesktopRuntime, dimension_placement::label_in_model};
use oblikovati_command_core::SketchDimensionLabel;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{GuiBrowserSketchPattern, GuiModelBrowser, GuiSheetNotice};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

pub(super) const CIRCULAR_PATTERN: &str = "Sketch.CircularPattern";
pub(super) const RECTANGULAR_PATTERN: &str = "Sketch.RectangularPattern";
const OUT_OF_RANGE: &str = "The expression evaluates out of the expected range.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The patterns of each sketch of the active part, with their numbers in the document.
    pub(super) fn read_pattern_rows(&self, browser: &mut GuiModelBrowser) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else { return };
        let sketches = part.document().sketches().sketches();
        let circles = sketches.iter().flat_map(|sketch| {
            let patterns = sketch.geometry().circular_patterns().iter();
            patterns.map(|pattern| (sketch.id().0, pattern.id.0))
        });
        let grids = sketches.iter().flat_map(|sketch| {
            let patterns = sketch.geometry().rectangular_patterns().iter();
            patterns.map(|pattern| (sketch.id().0, pattern.id.0))
        });
        browser.circular_patterns = pattern_rows(circles);
        browser.rectangular_patterns = pattern_rows(grids);
    }

    /// Start the tool of the pattern with the values of the pattern.
    pub(super) fn edit_sketch_pattern(&mut self, id: SketchLocalEntityId) -> Result<(), String> {
        let values = self.workspace.circular_pattern_values(id.0);
        let values = values.map_err(|cause| cause.to_string())?;
        let is_grid = self.has_rectangular_pattern(id);
        let command = [CIRCULAR_PATTERN, RECTANGULAR_PATTERN][usize::from(is_grid)];
        drop(self.workspace.escape_command_line());
        // Cancel keeps the pattern as it is now, and Redo after it must not change it (#4430).
        self.workspace.forget_undone_changes();
        self.start_tool_with(command, values)?;
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        Ok(())
    }

    fn has_rectangular_pattern(&self, id: SketchLocalEntityId) -> bool {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().sketches());
        let mut sketches = sketches.into_iter().flatten();
        sketches.any(|sketch| {
            let mut grids = sketch.geometry().rectangular_patterns().iter();
            grids.any(|pattern| pattern.id.0 == id.0)
        })
    }

    /// The angles and the distances of the patterns of the open sketch.
    pub(super) fn pattern_labels(&self) -> Vec<SketchDimensionLabel> {
        let Some(plane) = self.known_sketch_plane() else {
            return Vec::new();
        };
        let labels = self.workspace.sketch_pattern_labels().into_iter();
        let placed = labels.filter_map(|label| label_in_model(plane, label));
        placed.collect()
    }

    /// The window does not show the copies that the open edit of a pattern replaces, and the curves
    /// that the preview of Scale stands for.
    pub(super) fn hide_replaced_copies(&mut self) {
        let mut replaced = self.workspace.replaced_pattern_copies();
        replaced.extend(self.points_of_copies(&replaced));
        if let Some(sketch) = self.active_sketch() {
            let sources = self.workspace.replaced_tool_sources().into_iter();
            replaced.extend(sources.map(|source| (sketch.0, source)));
        }
        self.frame.sketches.leave_out(replaced);
    }

    /// The centers and the ends of the replaced copies. Each one has a stroke of its own.
    pub(super) fn points_of_copies(&self, copies: &BTreeSet<(u64, u64)>) -> Vec<(u64, u64)> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().sketches());
        let points = sketches.into_iter().flatten().flat_map(|sketch| {
            let owner = sketch.id().0;
            let own = copies.iter().filter(|(sketch, _)| *sketch == owner);
            let points = sketch.geometry().defining_points_of(own.map(|(_, id)| *id));
            points.into_iter().map(move |point| (owner, point))
        });
        points.collect()
    }

    /// Tell one time what the open of the file changed in its sketches. A pattern of an old file can
    /// be normal geometry now, and the user must not find that later.
    pub(super) fn tell_open_notes(&mut self) {
        let document = self.workspace.active_document();
        let part = document
            .as_ref()
            .and_then(|it| Some((it.id(), it.as_part()?)));
        let Some((document, part)) = part else { return };
        let notes = part.document().sketches().open_notes().iter();
        let notes: Vec<_> = notes.map(|note| note.message.clone()).collect();
        // A different message is open: the next frame looks again.
        let waits = notes.is_empty() || self.frame.sheet_notice.is_some();
        if waits || !self.frame.sketch_preview.tells_first_time(document) {
            return;
        }
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Sketch Pattern",
            text: notes.join("\n\n"),
            answer: "OK",
        });
    }

    pub(super) fn waits_for_pick(&self) -> bool {
        let spec = self.active_tool_panel_spec();
        spec.is_some_and(|spec| !spec.actions.can_ok)
    }

    /// Leave the open pattern tool without a change, because the user looks at the relations now.
    /// Returns `true` when there was one.
    pub(super) fn leave_sketch_pattern(&mut self) -> bool {
        if !self.sketch_pattern_is_active() {
            return false;
        }
        drop(self.workspace.escape_command_line());
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        true
    }

    /// Tell that a pattern cannot have the value. The picks and the panel stay. False when the
    /// tool can use its values.
    pub(super) fn refuses_pattern_value(&mut self, command: &str) -> bool {
        let title = match command {
            CIRCULAR_PATTERN => "Circular Pattern",
            RECTANGULAR_PATTERN => "Rectangular Pattern",
            _ => return false,
        };
        if self.workspace.refused_sketch_tool_field().is_none() {
            // Enter does no more than OK: the pattern can wait for a direction or a point.
            return self.waits_for_pick();
        }
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title,
            text: OUT_OF_RANGE.into(),
            answer: "OK",
        });
        true
    }
}

/// The numbers of one kind of pattern go on from sketch to sketch. Each pattern comes with the
/// sketch that owns it.
fn pattern_rows(owned: impl Iterator<Item = (u64, u64)>) -> Vec<GuiBrowserSketchPattern> {
    let row = |(ordinal, (sketch, id))| GuiBrowserSketchPattern {
        sketch: DocumentSketchId(sketch),
        ordinal,
        id: SketchLocalEntityId(id),
    };
    (1..).zip(owned).map(row).collect()
}
