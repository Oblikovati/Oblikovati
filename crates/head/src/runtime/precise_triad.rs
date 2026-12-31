// SPDX-License-Identifier: GPL-2.0-only

//! The triad of Precise Input: the place in the sketch from which typed positions start (#4430).

use super::{DesktopRuntime, edited_sketch::EditedSketch};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};
use oblikovati_gui::{GuiPrecisePoint, GuiSketchTriad, GuiTriadStep};
use oblikovati_workspace::DocumentFiles;

const AXIS_PIXELS: f64 = 40.0;
const FIRST_PROMPT: &str = "Select the triad";
const SECOND_PROMPT: &str = "Select a point for the triad";

/// The place of the triad in one sketch, in centimeters. Another sketch starts at its origin, also
/// when it has the same identity in another document (copy-16).
#[derive(Default)]
pub(super) struct PreciseTriad {
    sketch: Option<EditedSketch>,
    place: [f64; 2],
    moving: Option<TriadPick>,
    /// How many times a tool moved the triad to the place of its step.
    tool_steps: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum TriadPick {
    Triad,
    Place,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn triad_place(&self) -> [f64; 2] {
        let triad = &self.frame.precise_triad;
        let is_here = triad.sketch.is_some() && triad.sketch == self.frame.edited_sketch;
        if is_here { triad.place } else { [0.0; 2] }
    }

    pub(super) fn step_triad(&mut self, step: GuiTriadStep) {
        match step {
            GuiTriadStep::Reset => {
                self.frame.precise_triad = PreciseTriad {
                    tool_steps: self.frame.precise_triad.tool_steps,
                    ..PreciseTriad::default()
                };
                self.show_sketch_tool_panel();
            }
            GuiTriadStep::Reposition => {
                self.frame.precise_triad.moving = Some(TriadPick::Triad);
                self.status_message = FIRST_PROMPT.into();
            }
        }
    }

    /// The two clicks that move the triad; false when the triad does not wait for a click.
    pub(super) fn give_triad_click(&mut self, pixel: [i32; 2]) -> bool {
        let Some(waiting) = self.frame.precise_triad.moving else {
            return false;
        };
        let (point, radius) = match self.sketch_position(pixel) {
            Ok(found) => found,
            Err(reason) => {
                self.status_message = reason;
                return true;
            }
        };
        match waiting {
            TriadPick::Triad => self.pick_triad_origin(point, radius),
            TriadPick::Place => self.place_triad_at(point, radius),
        }
        true
    }

    fn pick_triad_origin(&mut self, point: [f64; 2], radius: f64) {
        let [x, y] = self.triad_place();
        if (point[0] - x).hypot(point[1] - y) <= radius {
            self.frame.precise_triad.moving = Some(TriadPick::Place);
            self.status_message = SECOND_PROMPT.into();
        }
    }

    fn place_triad_at(&mut self, point: [f64; 2], radius: f64) {
        // The triad of Copy marks the sources; only a reset moves it (copy-16).
        if self.active_sketch_tool().as_deref() == Some("Sketch.Copy") {
            self.stop_triad();
            return;
        }
        let near = self.workspace.sketch_point_near(point, radius);
        self.set_triad_place(near.unwrap_or(point));
        self.ask_stretch_base_again();
        self.show_sketch_tool_panel();
    }

    /// The end of the tool also ends the movement of the triad. Without this, the triad took the
    /// first click of the next tool.
    pub(super) fn end_triad_pick_with_tool(&mut self) {
        if self.active_sketch_tool().is_none() && self.frame.sketch_move.is_none() {
            self.frame.precise_triad.moving = None;
        }
    }

    /// Stop the movement of the triad; false when it does not move.
    pub(super) fn stop_triad(&mut self) -> bool {
        let was_moving = self.frame.precise_triad.moving.take().is_some();
        if was_moving {
            self.show_sketch_tool_panel();
        }
        was_moving
    }

    /// Give a typed position to the active tool as the text of the Command Window.
    pub(super) fn enter_typed_place(&mut self, point: GuiPrecisePoint) -> Result<(), String> {
        let [x, y] = self.typed_place(point)?;
        if self.frame.sketch_move.is_some() {
            return self.give_typed_place_to_move([x, y]);
        }
        let had_center = self.waits_for_transform_value();
        self.enter_precise_point(&format!("{x},{y}"))?;
        // The window of Scale closes with the base point, and that of Rotate stays (scale-13).
        if !had_center && self.is_rotating() {
            self.hold_transform_value();
        }
        Ok(())
    }

    /// The typed position from the origin of the sketch, in the length unit of the document.
    pub(super) fn typed_place(&self, point: GuiPrecisePoint) -> Result<[f64; 2], String> {
        let start = if point.from_triad {
            self.triad_place()
        } else {
            [0.0; 2]
        };
        let units = self.sketch_units()?;
        let start = start.map(|at| units.to_preferred(Quantity::new(at, Dimension::Length)));
        Ok([0, 1].map(|axis| start[axis] + point.at[axis]))
    }

    pub(super) fn sketch_units(&self) -> Result<UnitsOfMeasure, String> {
        let document = self.workspace.active_document();
        let part = document.and_then(|document| document.as_part());
        let part = part.ok_or("Precise Input: expected an open sketch of a part")?;
        Ok(part.document().parameters().units().clone())
    }

    /// Typed positions now start at `place`, in centimeters.
    pub(super) fn set_triad_place(&mut self, place: [f64; 2]) {
        self.frame.precise_triad = PreciseTriad {
            sketch: self.frame.edited_sketch,
            place,
            moving: None,
            tool_steps: self.frame.precise_triad.tool_steps,
        };
    }

    /// The tool has a new step, and typed positions start at its place, in centimeters.
    pub(super) fn put_triad_at_tool_step(&mut self, place: [f64; 2]) {
        self.set_triad_place(place);
        self.frame.precise_triad.tool_steps += 1;
    }

    /// The triad in pixels while a tool or Move session can take a position.
    pub(super) fn sketch_triad(&self) -> Option<GuiSketchTriad> {
        let active = self.active_sketch_tool().is_some() || self.frame.sketch_move.is_some();
        let plane = active.then(|| self.known_sketch_plane()).flatten()?;
        let at = self.triad_place();
        let pixel = |place: [f64; 2]| self.view_pixel(plane.to_model(place).ok()?);
        let center = pixel(at)?;
        let end = |axis: usize| {
            let mut far = at;
            far[axis] += 1.0;
            triad_axis_end(center, pixel(far)?)
        };
        Some(GuiSketchTriad {
            center,
            ends: [end(0)?, end(1)?],
            step: self.frame.precise_triad.tool_steps,
            is_last: self.waits_for_transform_value(),
            has_base: self.transform_has_base(),
        })
    }
}

fn triad_axis_end(center: [i32; 2], far: [i32; 2]) -> Option<[i32; 2]> {
    let along = [0, 1].map(|side| f64::from(far[side] - center[side]));
    let length = along[0].hypot(along[1]).max(1.0);
    let step = along.map(|part| (part / length * AXIS_PIXELS).round() as i32);
    Some([center[0] + step[0], center[1] + step[1]])
}
