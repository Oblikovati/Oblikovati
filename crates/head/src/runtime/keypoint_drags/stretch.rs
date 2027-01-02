// SPDX-License-Identifier: GPL-2.0-only
//! Stretch: the user drags an end of a curve, and the panel gets the curve, the end and its new
//! place (#4405). The preview follows the release of the button, and OK makes the feature.

use crate::runtime::{DesktopRuntime, blend_drags::ring};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.EditCurve";
const OPERATION: &str = "Stretch";
const COLOR: [f32; 4] = [1.0, 0.75, 0.2, 1.0];
const REACH: f64 = 9.0;
/// Half a side of the square of the end, in pixels.
const SQUARE: i32 = 5;

/// The end that the pointer holds, and its new place (cm).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct HeldEnd {
    curve: String,
    is_start: bool,
    at: [f64; 3],
    to: Option<[f64; 3]>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(super) fn try_route_stretch_drag(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.keypoint_drags.stretched = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.drag_stretched_end_to(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            }) => self.press_curve_end(*pressed, *position),
            _ => false,
        }
    }

    fn press_curve_end(&mut self, pressed: bool, position: [i32; 2]) -> bool {
        match pressed {
            true => self.hold_curve_end_at(position),
            false => self.drop_stretched_end(),
        }
    }

    pub(super) fn holds_curve_end(&self) -> bool {
        self.frame.keypoint_drags.stretched.is_some()
    }

    fn stretch_is_open(&self) -> bool {
        let tool = self.workspace.repl().active_tool();
        let tool = tool.filter(|tool| tool.command_id() == COMMAND);
        let operation = tool.and_then(|tool| tool.commit_values().get("operation").cloned());
        operation == Some(PanelValue::Choice(OPERATION.into()))
    }

    fn hold_curve_end_at(&mut self, position: [i32; 2]) -> bool {
        if self.stretch_is_open() && !self.view_is_covered(position) {
            self.frame.keypoint_drags.stretched = self.curve_end_at(position);
        }
        self.holds_curve_end()
    }

    /// The end at the pixel of the curve that is there.
    fn curve_end_at(&mut self, position: [i32; 2]) -> Option<HeldEnd> {
        let curve = self.item_at(SelectorKind::Curve, position).ok()??;
        let document = self.workspace.active_document_id()?;
        let part = self.workspace.evaluate_part(document).ok()?;
        let places = part.edge_points(curve.strip_prefix("edge:")?)?;
        let ends = [(true, *places.first()?), (false, *places.last()?)];
        let gaps = ends.into_iter().filter_map(|(is_start, at)| {
            let pixel = self.end_pixel(at)?;
            let apart = [0, 1].map(|axis| f64::from(pixel[axis] - position[axis]));
            Some((apart[0].hypot(apart[1]), is_start, at))
        });
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
        let (_, is_start, at) = nearest.filter(|(gap, ..)| *gap <= REACH)?;
        Some(HeldEnd {
            curve,
            is_start,
            at,
            to: None,
        })
    }

    /// The end moves in the plane through its start that is parallel to the screen.
    fn drag_stretched_end_to(&mut self, position: [i32; 2]) -> bool {
        let Some(held) = self.frame.keypoint_drags.stretched.as_ref() else {
            return false;
        };
        let to = self.point_beside(position, held.at);
        match (to, &mut self.frame.keypoint_drags.stretched) {
            (Ok(to), Some(held)) => held.to = Some(to),
            (Err(reason), _) => self.status_message = reason,
            _ => {}
        }
        true
    }

    /// The user interface makes a click of a press without a movement.
    fn drop_stretched_end(&mut self) -> bool {
        let Some(held) = self.frame.keypoint_drags.stretched.take() else {
            return false;
        };
        if let Some(to) = held.to
            && let Err(reason) = self.store_stretch(&held, to)
        {
            self.status_message = format!("{OPERATION}: {reason}");
        }
        true
    }

    fn store_stretch(&mut self, held: &HeldEnd, to: [f64; 3]) -> Result<(), String> {
        let end = if held.is_start { "Start" } else { "End" };
        let end = PanelValue::Choice(end.into());
        let chosen = self.workspace.edit_active_tool_field("movedEnd", end);
        if !chosen.error.is_empty() {
            return Err(chosen.error);
        }
        self.store_items("curve", vec![held.curve.clone()])?;
        let place = to.map(|value| value.to_string()).join(",");
        self.store_items("position", vec![place])
    }

    /// The square of the held end at its new place, and its way.
    pub(super) fn apply_stretch_drag(&self, commands: &mut GuiCommandState) {
        let held = self.frame.keypoint_drags.stretched.as_ref();
        let way = held.and_then(|held| Some([held.at, held.to?].map(|at| self.end_pixel(at))));
        let Some([Some(from), Some(to)]) = way else {
            return;
        };
        let corners = [-SQUARE, SQUARE].map(|side| to.map(|place| place + side));
        let lines = &mut commands.gizmo_lines;
        lines.push((ring(corners), COLOR, String::new()));
        lines.push((vec![from, to], COLOR, String::new()));
    }
}

#[cfg(test)]
#[path = "stretch_tests.rs"]
mod tests;
