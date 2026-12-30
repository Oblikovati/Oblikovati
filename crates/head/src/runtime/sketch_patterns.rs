// SPDX-License-Identifier: GPL-2.0-only
//! Circular Pattern in the window (#4430): the rows of the browser, the edit of a pattern, and the
//! message for a value that no pattern can have.

use super::{DesktopRuntime, dimension_placement::label_in_model};
use oblikovati_command_core::SketchDimensionLabel;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiBrowserCircularPattern, GuiModelBrowser, GuiSheetNotice,
    declarative::view_models::sketch::GuiSketchCircularPattern,
};
use oblikovati_workspace::DocumentFiles;

pub(super) const CIRCULAR_PATTERN: &str = "Sketch.CircularPattern";
const OUT_OF_RANGE: &str = "The expression evaluates out of the expected range.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The patterns of each sketch of the active part, with their numbers in the document.
    pub(super) fn read_pattern_rows(&self, browser: &mut GuiModelBrowser) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else { return };
        let sketches = part.document().sketches().sketches().iter();
        let patterns = sketches.flat_map(|sketch| {
            let owner = DocumentSketchId(sketch.id().0);
            let patterns = sketch.geometry().circular_patterns().iter();
            patterns.map(move |pattern| (owner, SketchLocalEntityId(pattern.id.0)))
        });
        let row = |(number, (sketch, id))| GuiBrowserCircularPattern {
            sketch,
            ordinal: number,
            pattern: GuiSketchCircularPattern { id },
        };
        browser.circular_patterns = (1..).zip(patterns).map(row).collect();
    }

    /// Start Circular Pattern with the values of the pattern.
    pub(super) fn edit_circular_pattern(&mut self, id: SketchLocalEntityId) -> Result<(), String> {
        let values = self.workspace.circular_pattern_values(id.0);
        let values = values.map_err(|cause| cause.to_string())?;
        drop(self.workspace.escape_command_line());
        self.start_tool_with(CIRCULAR_PATTERN, values)?;
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        Ok(())
    }

    /// The angles of the patterns of the open sketch.
    pub(super) fn pattern_labels(&self) -> Vec<SketchDimensionLabel> {
        let Some(plane) = self.known_sketch_plane() else {
            return Vec::new();
        };
        let labels = self.workspace.sketch_pattern_labels().into_iter();
        let placed = labels.filter_map(|label| label_in_model(plane, label));
        placed.collect()
    }

    /// The window does not show the copies that the open edit of a pattern replaces.
    pub(super) fn hide_replaced_copies(&mut self) {
        let replaced = self.workspace.replaced_pattern_copies();
        self.frame.sketches.leave_out(replaced);
    }

    /// Tell that a pattern cannot have the value. The picks and the panel stay. False when the
    /// tool can use its values.
    pub(super) fn refuses_pattern_value(&mut self, command: &str) -> bool {
        if command != CIRCULAR_PATTERN || self.workspace.refused_sketch_tool_field().is_none() {
            return false;
        }
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Circular Pattern",
            text: OUT_OF_RANGE.into(),
            answer: "OK",
        });
        true
    }
}
