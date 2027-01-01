// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic Measurement: a ruler in the plane of the screen between two clicks. The document gets
//! nothing, and the rulers go with the tool (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_foundation::{Dimension, DocumentId, Quantity, UnitsOfMeasure, Vec3};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.DynamicMeasurement";
const FIRST: &str = "Click anywhere in a modeling window to create crosshair";
const SECOND: &str = "Click again in the same modeling window to create ruler";
const RULER: [f32; 4] = [0.93, 0.9, 0.72, 1.0];
/// Half of the size of the crosshair and of a tick, in pixels.
const CROSS: i32 = 9;
const TICK: f64 = 6.0;
/// Two ticks are at least this far from each other in pixels, thus their numbers stay free.
const LEAST_TICK_SPACE: f64 = 45.0;

/// The pointer holds an end up to this distance in pixels.
const END_REACH: f64 = 8.0;

/// Two places in the plane of the screen, in centimeters.
type Ends = [[f64; 3]; 2];

/// The running tool with its rulers.
pub(super) struct RulerTool {
    document: DocumentId,
    placed: Vec<Ends>,
    /// The crosshair, and the place of the pointer after it moved.
    open: Option<([f64; 3], Option<[f64; 3]>)>,
    /// The end that the mouse holds.
    held: Option<HeldEnd>,
}

/// An end of a ruler: the index of the ruler, and 0 or 1.
struct HeldEnd {
    ruler: usize,
    end: usize,
    pressed: [i32; 2],
    has_moved: bool,
}

impl RulerTool {
    fn shown(&self) -> impl Iterator<Item = Ends> {
        let open = self.open.and_then(|(from, to)| Some([from, to?]));
        self.placed.iter().copied().chain(open)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_ruler_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Dynamic Measurement: expected an open document")?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.ruler = Some(RulerTool {
            document,
            placed: Vec::new(),
            open: None,
            held: None,
        });
        self.status_message = FIRST.into();
        Ok(true)
    }

    fn running_ruler(&self) -> Option<&RulerTool> {
        let front = self.workspace.active_document_id();
        let tool = self.frame.locators.ruler.as_ref();
        tool.filter(|tool| Some(tool.document) == front)
    }

    /// The first click makes the crosshair, and the second one the ruler. A press on the end of a ruler
    /// holds it. `false` when the tool does not run.
    pub(super) fn press_ruler(&mut self, position: [i32; 2]) -> bool {
        if self.running_ruler().is_none() {
            return false;
        }
        let held = self.ruler_end_at(position);
        match &mut self.frame.locators.ruler {
            Some(tool) if held.is_some() => tool.held = held,
            _ => self.click_ruler(position),
        }
        true
    }

    fn click_ruler(&mut self, position: [i32; 2]) {
        match self.ruler_place(position) {
            Ok(at) => self.place_ruler_end(at),
            Err(reason) => self.status_message = reason,
        }
    }

    /// The nearest end below the pointer. An open ruler gets its second end and holds no other one.
    fn ruler_end_at(&self, pressed: [i32; 2]) -> Option<HeldEnd> {
        let tool = self.running_ruler().filter(|tool| tool.open.is_none())?;
        let rulers = tool.placed.iter().enumerate();
        let ends = rulers.flat_map(|(ruler, ends)| [0, 1].map(|end| (ruler, end, ends[end])));
        let far = ends.map(|(ruler, end, at)| (self.pixels_to(at, pressed), ruler, end));
        let near = far.filter(|(far, ..)| *far <= END_REACH);
        let (_, ruler, end) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some(HeldEnd {
            ruler,
            end,
            pressed,
            has_moved: false,
        })
    }

    /// The held end stays in the plane of the screen through the other end.
    fn drag_ruler_end(&mut self, position: [i32; 2]) -> Option<()> {
        let tool = self.running_ruler()?;
        let held = tool.held.as_ref()?;
        if !held.has_moved && held.pressed == position {
            return None;
        }
        let (ruler, end) = (held.ruler, held.end);
        let other = tool.placed.get(ruler)?[1 - end];
        let place = self.place_beside(other, position).ok()?;
        let tool = self.frame.locators.ruler.as_mut()?;
        tool.placed[ruler][end] = place;
        tool.held.as_mut()?.has_moved = true;
        Some(())
    }

    /// A click on an end, without a motion, starts a new ruler there.
    pub(in crate::runtime) fn release_ruler_end(&mut self, position: [i32; 2]) {
        self.drag_ruler_end(position);
        let tool = self.frame.locators.ruler.as_mut();
        let Some(held) = tool.and_then(|tool| tool.held.take()) else {
            return;
        };
        if !held.has_moved {
            self.click_ruler(position);
        }
    }

    fn place_ruler_end(&mut self, at: [f64; 3]) {
        let Some(tool) = &mut self.frame.locators.ruler else {
            return;
        };
        match tool.open.take() {
            Some((from, _)) => {
                tool.placed.push([from, at]);
                self.status_message = FIRST.into();
            }
            None => {
                tool.open = Some((at, None));
                self.status_message = SECOND.into();
            }
        }
    }

    /// The place at the pixel in the plane of the crosshair, or in the one of the camera target.
    fn ruler_place(&self, position: [i32; 2]) -> Result<[f64; 3], String> {
        let open = self.running_ruler().and_then(|tool| tool.open);
        let from = open.map_or(self.current_camera.target, |(from, _)| from);
        self.place_beside(from, position)
    }

    /// The ruler follows the pointer until the second click, and so does a held end.
    pub(in crate::runtime) fn move_ruler(&mut self, position: [i32; 2]) {
        self.drag_ruler_end(position);
        if self.running_ruler().is_none_or(|tool| tool.open.is_none()) {
            return;
        }
        let to = self.ruler_place(position).ok();
        if let Some(RulerTool {
            open: Some((_, end)),
            ..
        }) = &mut self.frame.locators.ruler
        {
            *end = to;
        }
    }

    /// The Delete key removes all rulers, and the tool continues.
    pub(super) fn clear_rulers(&mut self) -> bool {
        if self.running_ruler().is_none() {
            return false;
        }
        if let Some(tool) = &mut self.frame.locators.ruler {
            (tool.placed, tool.open, tool.held) = (Vec::new(), None, None);
        }
        self.status_message = FIRST.into();
        true
    }

    /// Escape ends the tool.
    pub(super) fn end_ruler(&mut self) -> bool {
        let runs = self.frame.locators.ruler.take().is_some();
        if runs {
            self.status_message = "Ready".into();
        }
        runs
    }

    pub(super) fn draw_rulers(&self, commands: &mut GuiCommandState) {
        let Some(tool) = self.running_ruler() else {
            return;
        };
        if let Some(at) = tool.open.and_then(|(from, _)| self.badge_pixel(from)) {
            let [x, y] = at;
            for path in [
                [[x - CROSS, y], [x + CROSS, y]],
                [[x, y - CROSS], [x, y + CROSS]],
            ] {
                let line = (path.to_vec(), RULER, String::new());
                commands.gizmo_lines.push(line);
            }
        }
        for ends in tool.shown() {
            self.draw_ruler(ends, commands);
        }
    }

    fn draw_ruler(&self, ends: Ends, commands: &mut GuiCommandState) {
        let [Some(from), Some(to)] = ends.map(|at| self.badge_pixel(at)) else {
            return;
        };
        let units = self.ruler_units();
        let length = Quantity::new(Vec3::dist(ends[0], ends[1]), Dimension::Length);
        let lines = &mut commands.gizmo_lines;
        lines.push((vec![from, to], RULER, String::new()));
        for (path, text) in ticks([from, to], units.to_preferred(length)) {
            commands.backed_labels.push((vec![path[1]], RULER, text));
            lines.push((path.to_vec(), RULER, String::new()));
        }
        commands
            .backed_labels
            .push((vec![to], RULER, length_text(length, &units)));
    }

    fn ruler_units(&self) -> UnitsOfMeasure {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(UnitsOfMeasure::default, |part| {
            part.document().parameters().units().clone()
        })
    }

    /// Whether a text in the view is of a ruler, thus it does not cover the view.
    pub(super) fn is_ruler_text(&self, text: &str) -> bool {
        let mut commands = GuiCommandState::default();
        self.draw_rulers(&mut commands);
        commands.backed_labels.iter().any(|label| label.2 == text)
    }
}

fn length_text(length: Quantity, units: &UnitsOfMeasure) -> String {
    let text = units.display_rounded_expression(length);
    text.unwrap_or_else(|cause| cause.to_string())
}

/// The lines across the ruler, each with its number in the unit of the document.
fn ticks(ends: [[i32; 2]; 2], length: f64) -> Vec<([[i32; 2]; 2], String)> {
    let [from, to] = ends.map(|end| end.map(f64::from));
    let way = [to[0] - from[0], to[1] - from[1]];
    let pixels = way[0].hypot(way[1]);
    if length <= 0.0 || pixels < LEAST_TICK_SPACE {
        return Vec::new();
    }
    let step = tick_step(length * LEAST_TICK_SPACE / pixels);
    let across = [-way[1], way[0]].map(|part| TICK * part / pixels);
    let line = |number: f64| {
        let middle = [0, 1].map(|axis| from[axis] + way[axis] * number / length);
        [-1.0, 1.0]
            .map(|side| [0, 1].map(|axis| (middle[axis] + side * across[axis]).round() as i32))
    };
    // The text of the length is at the end, thus the last tick keeps a distance from it.
    let last = length * (1.0 - LEAST_TICK_SPACE / pixels);
    let numbers = (0..).map(|index| f64::from(index) * step);
    let inside = numbers.take_while(|number| *number <= last);
    inside.map(|at| (line(at), tick_text(at, step))).collect()
}

/// The least of 1, 2, 5, 10, 20, and so on, that is not less than `least`.
fn tick_step(least: f64) -> f64 {
    let decade = 10.0_f64.powf(least.log10().floor());
    let steps = [1.0, 2.0, 5.0].map(|part| part * decade);
    let found = steps.into_iter().find(|step| *step >= least);
    found.unwrap_or(10.0 * decade)
}

fn tick_text(number: f64, step: f64) -> String {
    let digits = (-step.log10().floor()).max(0.0) as usize;
    format!("{number:.digits$}")
}

#[cfg(test)]
#[path = "locator_ruler_tests.rs"]
mod tests;
