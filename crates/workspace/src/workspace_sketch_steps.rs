// SPDX-License-Identifier: GPL-2.0-only

//! What the active 2D sketch tool does with the pointer before the user clicks (#4430).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, tool_of},
};
use oblikovati_command_core::{PanelValue, SketchPickCheck, ToolPick};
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

    /// Add the unit of the document to a plain number in `field` of the active sketch tool. The
    /// number stays exact. Another text does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.complete_sketch_size("primary");
    /// assert!(ws.repl().active_tool().is_none());
    /// ```
    pub fn complete_sketch_size(&mut self, field: &str) {
        if let Some(text) = self.size_with_unit(field) {
            self.edit_active_tool_field(field, PanelValue::Expression(text));
        }
    }

    fn size_with_unit(&self, field: &str) -> Option<String> {
        let active = self.state.repl.active_tool()?;
        let tool = tool_of(active.command_id())?;
        let values = active.commit_values();
        let (PanelValue::Text(raw) | PanelValue::Expression(raw)) = values.get(field)? else {
            return None;
        };
        let number = raw.trim();
        number.parse::<f64>().ok()?;
        let document = self.state.active_document_id()?;
        let part = self.state.require_part(document).ok()?;
        let unit = tool.unit_of_field(field, part.document().parameters())?;
        Some(format!("{number} {unit}"))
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
