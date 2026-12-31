// SPDX-License-Identifier: GPL-2.0-only

//! Snap of a click in the edited sketch: to its entities first, then to its grid (#4308).

use crate::{
    workspace::Workspace,
    workspace_sketch_commit::{constraint_of, tool_of},
    workspace_sketch_pick::{EntityOrder, entity_pick},
    workspace_sketch_selection::SPLINE_INSERT_TOOL,
};
use oblikovati_command_core::{SketchApplicationOptions, ToolPick};
use oblikovati_sketch::{Sketch2D, SketchKernelService};
use oblikovati_storage::DocumentFiles;

/// The role of a picked handle. Its end is a point, but one pick is sufficient for a direction.
const HANDLE_ROLE: &str = "handle";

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
            .and_then(|sketch| {
                self.handle_pick(sketch, point, radius)
                    .or_else(|| entity_pick(sketch, (point, radius), self.tool_entity_order()))
            })
            .or_else(|| self.image_pick(point, radius))
            .unwrap_or_else(|| ToolPick::Point2D(self.on_sketch_grid(point)))
    }

    /// The handle of a spline at `point`, for a relation that can give it a direction. Each entity
    /// there comes before the handle.
    fn handle_pick(&self, sketch: &Sketch2D, point: [f64; 2], radius: f64) -> Option<ToolPick> {
        let tool = self.state.repl.active_tool()?;
        constraint_of(tool.command_id()).filter(|relation| relation.relates_handles())?;
        let end = sketch.handle_near(point, radius)?;
        let near = SketchKernelService::pick_all_near(sketch, point, radius);
        let is_free = near.iter().all(|found| found.entity == end);
        is_free.then(|| ToolPick::Entity {
            id: end.0.to_string(),
            role: HANDLE_ROLE.into(),
        })
    }

    /// A tool that draws or relates can use the end or the center of a curve. A tool that changes a
    /// curve, such as Trim, needs the curve also when the click is near its end.
    fn tool_entity_order(&self) -> EntityOrder {
        let Some(tool) = self.state.repl.active_tool() else {
            return EntityOrder::Nearest;
        };
        let id = tool.command_id();
        if id == SPLINE_INSERT_TOOL {
            return EntityOrder::Spline;
        }
        let draws = tool_of(id).is_some_and(|slice| slice.takes_positions(&tool.commit_values()));
        if draws || constraint_of(id).is_some_and(|relation| relation.relates_points()) {
            EntityOrder::PointsFirst
        } else {
            EntityOrder::Nearest
        }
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
        let Some(document) = document.filter(|_| self.sketch_options().snap_to_grid) else {
            return point;
        };
        let settings = self.state.sketch_settings_of(document);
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
