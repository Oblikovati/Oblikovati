// SPDX-License-Identifier: GPL-2.0-only

//! What the active 2D sketch tool does with the pointer before the user clicks (#4430).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, tool_of},
};
use oblikovati_command_core::{SketchPickCheck, ToolPick};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{Sketch2D, SketchToolSlice};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

/// The active tool with its values, the pick at the pointer, and what the tool works on.
struct PointedTool<'a> {
    tool: SketchToolSlice,
    values: PanelValues,
    pick: ToolPick,
    sketch: &'a Sketch2D,
    parameters: &'a ParameterSheet,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Look at a click on the sketch plane before the active tool takes it. A size of zero stops
    /// the step, and the tool keeps its picks. All lengths are in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchPickCheck;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.check_sketch_pick([0.0, 0.0], 0.5), SketchPickCheck::Fits);
    /// ```
    pub fn check_sketch_pick(&self, point: [f64; 2], radius: f64) -> SketchPickCheck {
        let Some(at) = self.pointed_tool(point, radius) else {
            return SketchPickCheck::Fits;
        };
        at.tool
            .check_pick(&at.values, &at.pick, at.sketch, at.parameters)
    }

    /// The sizes that a click at `point` gives to the fields of the active tool, as text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_sizes_at([0.0, 0.0], 0.5).unwrap().is_empty());
    /// ```
    pub fn sketch_sizes_at(
        &self,
        point: [f64; 2],
        radius: f64,
    ) -> Result<BTreeMap<String, String>, WorkspaceError> {
        let Some(at) = self.pointed_tool(point, radius) else {
            return Ok(BTreeMap::new());
        };
        let sizes = at
            .tool
            .sizes_at(&at.values, &at.pick, at.sketch, at.parameters)?;
        Ok(sizes
            .into_iter()
            .map(|(field, size)| (field.to_owned(), size))
            .collect())
    }

    fn pointed_tool(&self, point: [f64; 2], radius: f64) -> Option<PointedTool<'_>> {
        let active = self.state.repl.active_tool()?;
        let document = self.state.active_document_id()?;
        Some(PointedTool {
            tool: tool_of(active.command_id())?,
            values: active.commit_values(),
            pick: self.sketch_pick_at(point, radius),
            sketch: self.edited_geometry()?,
            parameters: self
                .state
                .require_part(document)
                .ok()?
                .document()
                .parameters(),
        })
    }
}
