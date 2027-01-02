// SPDX-License-Identifier: GPL-2.0-only
//! Set Pivot and Center Pivot: they move the places about which an object turns and changes its
//! size. The object itself stays (#4405).

mod form;

use crate::runtime::{DesktopRuntime, view_tools::TypedNumbers};
use form::RESET;
pub(super) use form::{length as length_field, reset_button, toggle};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_viewport::ViewportPlaneFrame;
use oblikovati_workspace::{DocumentFiles, MemoryDocumentFiles, Workspace};

#[derive(Debug, PartialEq, Eq)]
struct PivotTool {
    command: &'static str,
    name: &'static str,
    prompt: &'static str,
    /// The tool finds the place from the object; else the user types it.
    finds_center: bool,
}

const TOOLS: [PivotTool; 2] = [
    PivotTool {
        command: "Surface.SetPivot",
        name: "Set Pivot",
        prompt: "Enter PIVOT MOVE values (x, y, z) (ABS):",
        finds_center: false,
    },
    PivotTool {
        command: "Surface.CenterPivot",
        name: "Center Pivot",
        prompt: "Select object to center its pivot.",
        finds_center: true,
    },
];
const NO_PIVOT: &str = "No pivot selected to move";
const MM_IN_CM: f64 = 10.0;
/// The type of the files has no effect on the names.
const CENTERS: [&str; 3] = Workspace::<MemoryDocumentFiles>::OBJECT_CENTERS;

/// The places in cm of the rotate pivot, of the scale pivot and of the handle.
type Places = [[f64; 3]; 3];

/// The running tool, and the choices in its panel.
pub(in crate::runtime) struct ObjectPivotTool {
    run: Option<(&'static PivotTool, DocumentId)>,
    /// The expressions for X, Y and Z.
    place: [String; 3],
    /// The user changed a field after the last move.
    is_typed: bool,
    /// Whether the rotate pivot, the scale pivot and the handle move.
    moves: [bool; 3],
    method: &'static str,
    /// The pivots of the first picked object.
    shown: Option<Places>,
}

impl Default for ObjectPivotTool {
    fn default() -> Self {
        Self {
            run: None,
            place: [0.0; 3].map(form::mm_text),
            is_typed: false,
            moves: [true; 3],
            method: CENTERS[0],
            shown: None,
        }
    }
}

impl ObjectPivotTool {
    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }

    pub(in crate::runtime) fn is_running(&self) -> bool {
        self.run.is_some()
    }

    /// The numbers of a line for Set Pivot; `None` for another tool or when the line is a command.
    pub(in crate::runtime) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        let (tool, _) = self.run?;
        TypedNumbers::read(line).filter(|_| !tool.finds_center)
    }

    /// The pivots after the move to `place`. The handle goes with a centered pivot.
    fn moved(&self, mut places: Places, place: [f64; 3]) -> Places {
        for (at, moves) in places.iter_mut().zip(self.moves) {
            if moves {
                *at = place;
            }
        }
        places
    }

    /// Center Pivot has no switch for the handle, thus the handle alone does not move there.
    fn moves_something(&self, tool: &PivotTool) -> bool {
        let [rotate, scale, handle] = self.moves;
        rotate || scale || (handle && !tool.finds_center)
    }
}

/// A point in cm of the part, from a place along the axes of the construction plane.
pub(super) fn in_part([x, y, z]: [f64; 3], plane: Option<&ViewportPlaneFrame>) -> [f64; 3] {
    let Some(plane) = plane else {
        return [x, y, z];
    };
    std::array::from_fn(|i| {
        plane.origin[i] + x * plane.x_axis[i] + y * plane.y_axis[i] + z * plane.normal[i]
    })
}

/// The opposite of `in_part`.
pub(super) fn in_plane(place: [f64; 3], plane: Option<&ViewportPlaneFrame>) -> [f64; 3] {
    let Some(plane) = plane else { return place };
    let from_origin = Vec3::sub(place, plane.origin);
    [plane.x_axis, plane.y_axis, plane.normal].map(|axis| Vec3::dot(axis, from_origin))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command, or when the front
    /// document is no part.
    pub(in crate::runtime) fn try_object_pivot_command(&mut self, command: &str) -> bool {
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let part = part.map(|document| document.id());
        let tool = TOOLS.iter().find(|tool| tool.command == command);
        let Some((tool, part)) = tool.zip(part) else {
            return false;
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.object_pivot = ObjectPivotTool {
            run: Some((tool, part)),
            ..ObjectPivotTool::default()
        };
        self.status_message = format!("{}: {}", tool.name, tool.prompt);
        self.read_shown_pivots();
        let panel = self.frame.object_pivot.panel(tool);
        self.shell.open_property_panel(panel);
        true
    }

    fn open_pivot_tool(&self) -> Option<&'static PivotTool> {
        let (tool, _) = self.frame.object_pivot.run?;
        let spec = self.shell.property_panel().active_spec()?;
        (spec.command_id == tool.command).then_some(tool)
    }

    pub(in crate::runtime) fn pivot_panel_is_open(&self) -> bool {
        self.open_pivot_tool().is_some()
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_pivot_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        let Some(tool) = self.open_pivot_tool() else {
            return false;
        };
        let is_known = self.frame.object_pivot.edit(field, value);
        if is_known && field == RESET {
            self.read_shown_pivots();
        }
        if is_known {
            self.show_pivot_panel(tool);
        }
        is_known
    }

    fn show_pivot_panel(&mut self, tool: &PivotTool) {
        let panel = self.frame.object_pivot.panel(tool);
        self.shell.update_property_panel(panel);
    }

    /// OK also ends the tool. A refusal keeps the panel open.
    pub(in crate::runtime) fn commit_pivot_panel(&mut self, keep_open: bool) -> bool {
        let Some(tool) = self.open_pivot_tool() else {
            return false;
        };
        match self.move_by_pivot_panel(tool) {
            Err(reason) => self.status_message = reason,
            Ok(()) if keep_open => {}
            Ok(()) => {
                self.shell.close_property_panel();
                self.frame.object_pivot.stop();
            }
        }
        true
    }

    /// A typed line made its move before OK, thus OK then only closes the panel.
    fn move_by_pivot_panel(&mut self, tool: &PivotTool) -> Result<(), String> {
        if tool.finds_center {
            return self.move_pivots(tool, None);
        }
        let mut place = [0.0; 3];
        for (at, text) in place.iter_mut().zip(self.frame.object_pivot.place.clone()) {
            *at = self.length_cm(&text)?;
        }
        let is_done = !self.frame.object_pivot.is_typed && self.frame.object_pivot.shown.is_some();
        match is_done {
            true => Ok(()),
            false => self.move_pivots(tool, Some(place)),
        }
    }

    pub(in crate::runtime) fn end_object_pivot(&mut self) -> bool {
        let runs = self.frame.object_pivot.is_running();
        if runs {
            self.frame.object_pivot.stop();
            self.status_message = "Ready".into();
        }
        runs
    }

    /// The numbers are in mm. A relative entry is a step from the present rotate pivot.
    pub(in crate::runtime) fn type_in_pivot_tool(
        &mut self,
        typed: &TypedNumbers,
    ) -> Result<(), String> {
        let run = self.frame.object_pivot.run;
        let (tool, _) = run.ok_or("expected a running tool")?;
        let &[x, y, z] = typed.numbers() else {
            return Err(format!("{:?}: expected x, y and z in mm", typed.numbers()));
        };
        let place = [x, y, z].map(|mm| mm / MM_IN_CM);
        if !typed.is_relative() {
            return self.move_pivots(tool, Some(place));
        }
        self.read_shown_pivots();
        let shown = self.frame.object_pivot.shown.unwrap_or_default();
        let start = in_plane(shown[0], self.working_plane().as_ref());
        self.move_pivots(tool, Some(Vec3::add(start, place)))
    }

    /// Move the pivots of all picked objects as one undo step. Without a `place` along the axes of
    /// the construction plane, each object gets its own center.
    fn move_pivots(&mut self, tool: &PivotTool, place: Option<[f64; 3]>) -> Result<(), String> {
        if !self.frame.object_pivot.moves_something(tool) {
            return Err(NO_PIVOT.into());
        }
        let bodies = self.numbers_of_picked_bodies()?;
        if bodies.is_empty() {
            return Err(format!("{}: pick an object first", tool.name));
        }
        let place = place.map(|place| in_part(place, self.working_plane().as_ref()));
        self.place_pivots(tool, &bodies, place)?;
        self.sync_display_from_workspace()?;
        self.read_shown_pivots();
        self.show_pivot_panel(tool);
        self.status_message = format!("{}: {} moved", tool.name, bodies.len());
        Ok(())
    }

    fn place_pivots(
        &mut self,
        tool: &PivotTool,
        bodies: &[usize],
        place: Option<[f64; 3]>,
    ) -> Result<(), String> {
        let mut moved = Vec::with_capacity(bodies.len());
        for body in bodies {
            moved.push((*body, self.pivots_after(*body, place)?));
        }
        let done = self.workspace.place_object_pivots(tool.name, &moved);
        done.map_err(|cause| cause.to_string())
    }

    fn pivots_after(&mut self, body: usize, place: Option<[f64; 3]>) -> Result<Places, String> {
        let method = self.frame.object_pivot.method;
        let place = match place {
            Some(place) => place,
            None => {
                let center = self.workspace.object_center(body, method);
                center.map_err(|cause| cause.to_string())?
            }
        };
        let before = self.workspace.object_pivots(body);
        let before = before.map_err(|cause| cause.to_string())?;
        Ok(self.frame.object_pivot.moved(before, place))
    }

    fn numbers_of_picked_bodies(&mut self) -> Result<Vec<usize>, String> {
        let picked = self.picked_bodies()?.into_iter();
        let numbers = picked.map(|body| {
            let number = usize::try_from(body.index);
            number.map_err(|_| format!("body {}: expected a number of 0 or more", body.index))
        });
        numbers.collect()
    }

    /// Show the pivots of the first picked object, along the axes of the construction plane.
    fn read_shown_pivots(&mut self) {
        let bodies = self.numbers_of_picked_bodies().unwrap_or_default();
        let first = bodies.first();
        let shown = first.and_then(|body| self.workspace.object_pivots(*body).ok());
        let plane = self.working_plane();
        let shown = shown.map(|places| places.map(|at| in_plane(at, plane.as_ref())));
        let state = &mut self.frame.object_pivot;
        state.place = shown.unwrap_or_default()[0].map(|cm| form::mm_text(cm * MM_IN_CM));
        state.shown = shown;
        state.is_typed = false;
    }

    /// The length of an expression of the front part. A number without a unit is in mm.
    pub(super) fn length_cm(&self, text: &str) -> Result<f64, String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or("expected an open part")?;
        if let Ok(mm) = text.trim().parse::<f64>() {
            return Ok(mm / MM_IN_CM);
        }
        let found = part.document().parameters().evaluate_expression(text);
        let found = found.map_err(|cause| format!("{text:?}: {cause}"))?;
        match found.dimension {
            oblikovati_foundation::Dimension::Length => Ok(found.value),
            other => Err(format!("{text:?}: expected a length, got {other:?}")),
        }
    }
}

#[cfg(test)]
#[path = "object_pivot_tests.rs"]
mod tests;
