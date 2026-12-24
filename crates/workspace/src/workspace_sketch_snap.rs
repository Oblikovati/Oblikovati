// SPDX-License-Identifier: GPL-2.0-only

//! Snap of a click in the edited sketch: to its entities first, then to its grid (#4308).

use crate::{
    workspace::Workspace,
    workspace_sketch_commit::{constraint_of, tool_of},
    workspace_sketch_pick::entity_pick,
};
use oblikovati_command_core::{SketchApplicationOptions, ToolPick};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The grid, axes, and snap options of the sketch tools.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).sketch_options().grid_visible);
    /// ```
    pub fn sketch_options(&self) -> &SketchApplicationOptions {
        &self.state.shell.sketch_options
    }

    /// Replace the sketch options of the application. Invalid options change nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let mut options = ws.sketch_options().clone();
    /// options.grid_spacing_cm = -1.0;
    /// assert!(ws.set_sketch_options(options).is_err());
    /// ```
    pub fn set_sketch_options(&mut self, options: SketchApplicationOptions) -> Result<(), String> {
        options.validate()?;
        self.state.shell.sketch_options = options;
        Ok(())
    }

    /// The pick that a click at `point` gives to a sketch tool.
    pub(crate) fn sketch_pick_at(&self, point: [f64; 2], radius: f64) -> ToolPick {
        let sketch = self.edited_geometry().filter(|_| self.tool_uses_entities());
        sketch
            .and_then(|sketch| entity_pick(sketch, (point, radius), self.tool_takes_points()))
            .or_else(|| self.chain_start_near(point, radius))
            .unwrap_or_else(|| ToolPick::Point2D(self.on_sketch_grid(point)))
    }

    /// True when the tool can use the end or the center of a curve. A tool that changes a curve,
    /// such as Trim, needs the curve also when the click is near its end.
    fn tool_takes_points(&self) -> bool {
        let Some(tool) = self.state.repl.active_tool() else {
            return false;
        };
        let id = tool.command_id();
        let draws = tool_of(id).is_some_and(|tool| tool.draws_geometry());
        draws || constraint_of(id).is_some_and(|relation| relation.relates_points())
    }

    /// The start of the line chain that the user draws, thus a click can close the chain.
    fn chain_start_near(&self, point: [f64; 2], radius: f64) -> Option<ToolPick> {
        let tool = self.state.repl.active_tool()?;
        let part = self.state.active_document_id()?;
        let part = self.state.require_part(part).ok()?.document();
        let start = tool_of(tool.command_id())?.closing_point(
            &tool.commit_values(),
            self.edited_geometry()?,
            part.parameters(),
        )?;
        let distance = (start[0] - point[0]).hypot(start[1] - point[1]);
        (distance <= radius).then_some(ToolPick::Point2D(start))
    }

    /// A tool that draws uses the points of the sketch only when the user has point snap on. The
    /// other tools always need the entity at the cursor.
    fn tool_uses_entities(&self) -> bool {
        let tool = self.state.repl.active_tool();
        let draws = tool
            .and_then(|tool| tool_of(tool.command_id()))
            .is_some_and(|tool| tool.draws_geometry());
        self.sketch_options().snap_to_points || !draws
    }

    /// The nearest snap position of the document grid when the user has grid snap on.
    fn on_sketch_grid(&self, point: [f64; 2]) -> [f64; 2] {
        let document = self.state.active_document_id();
        let part = document.and_then(|id| self.state.require_part(id).ok());
        let Some(part) = part.filter(|_| self.sketch_options().snap_to_grid) else {
            return point;
        };
        let settings = part.document().sketch_settings();
        [
            nearest_step(point[0], settings.x_snap_spacing),
            nearest_step(point[1], settings.y_snap_spacing),
        ]
    }
}

fn nearest_step(value: f64, spacing: f64) -> f64 {
    // A document can switch the snap of one axis off with a zero spacing.
    if !spacing.is_finite() || spacing <= 0.0 {
        return value;
    }
    // The sum with zero makes -0.0 a plain zero.
    (value / spacing).round() * spacing + 0.0
}
