// SPDX-License-Identifier: GPL-2.0-only
//! The left button of the pointer for the running tool of the view (#4405).

use super::{Change, ViewTool, angles};
use crate::runtime::{
    DesktopRuntime,
    input_routing::{left_button_press_position, released_button},
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::{CameraState, DocumentFiles};

/// Turn of the camera for each pixel, in degrees.
const DEGREES_PER_PIXEL: f64 = 0.25;
/// The distance from the eye to the center of interest after one pixel to the right.
const DOLLY_PER_PIXEL: f64 = 0.99;
/// A clipping plane is two times as far after this number of pixels.
const PIXELS_PER_DOUBLE: f64 = 100.0;
/// Nearer to the middle of the window, the pointer has no angle.
const LEAST_TWIST_RADIUS: f64 = 2.0;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the left button to the running tool. True when no other part of the window may read the
    /// event.
    pub(in crate::runtime) fn try_route_view_tool(&mut self, event: &ViewportEvent) -> bool {
        let Some(tool) = self.frame.view_tools.tool else {
            return false;
        };
        if let Some(position) = left_button_press_position(event) {
            return self.press_view_tool(tool, position);
        }
        match self.frame.view_tools.last_drag {
            Some(last) => self.follow_view_drag(tool, last, event),
            None => false,
        }
    }

    fn follow_view_drag(&mut self, tool: &ViewTool, last: [i32; 2], event: &ViewportEvent) -> bool {
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event {
            self.drag_view_tool(tool, [last, *position]);
            return true;
        }
        let is_end = released_button(event).is_some_and(|(it, _)| it == ViewportButton::Left);
        if is_end {
            self.frame.view_tools.last_drag = None;
            self.show_view_form(tool);
        }
        is_end
    }

    fn press_view_tool(&mut self, tool: &ViewTool, position: [i32; 2]) -> bool {
        if !tool.change.has_drag() || self.view_is_covered(position) {
            return false;
        }
        if let Some(reason) = self.refused_by_window(tool) {
            self.status_message = reason;
            return true;
        }
        // One drag is one entry of the view history.
        self.remember_view();
        self.frame.view_tools.last_drag = Some(position);
        true
    }

    fn drag_view_tool(&mut self, tool: &ViewTool, [last, position]: [[i32; 2]; 2]) {
        self.frame.view_tools.last_drag = Some(position);
        let moved = [0, 1].map(|axis| f64::from(position[axis] - last[axis]));
        match tool.change {
            Change::Scales | Change::Display | Change::Grid => {}
            Change::Track => self.pan_view(moved),
            Change::Planes => {
                let [near, far] = self.shown_planes();
                let factor = ((moved[0] - moved[1]) / PIXELS_PER_DOUBLE).exp2();
                self.set_planes([near * factor, far]);
                self.status_message = self.camera_tool_prompt(tool);
            }
            change => {
                let middle = self.view_extent().map(|size| f64::from(size) / 2.0);
                let places = [last, position].map(|at| from_middle(at, middle));
                let next = dragged(change, self.workspace.camera(), moved, places);
                self.show_view(next);
            }
        }
    }
}

fn from_middle(at: [i32; 2], middle: [f64; 2]) -> [f64; 2] {
    [f64::from(at[0]) - middle[0], middle[1] - f64::from(at[1])]
}

/// The camera after a drag by `moved` pixels between two places from the middle of the window.
fn dragged(
    change: Change,
    camera: &CameraState,
    moved: [f64; 2],
    places: [[f64; 2]; 2],
) -> CameraState {
    let turn = [moved[0], -moved[1]].map(|pixels| pixels * DEGREES_PER_PIXEL);
    let next = match change {
        Change::Dolly => Some(angles::dollied(camera, DOLLY_PER_PIXEL.powf(moved[0]))),
        Change::Twist => {
            let twist = angles::twist_of(camera).zip(angle_between(places));
            twist.map(|(twist, angle)| angles::twisted(camera, twist + angle))
        }
        Change::YawPitch => Some(angles::yawed(camera, turn)),
        _ => angles::angles_of(camera).map(|[azimuth, elevation]| {
            angles::at_angles(camera, [azimuth + turn[0], elevation + turn[1]])
        }),
    };
    next.unwrap_or_else(|| camera.clone())
}

/// The turn of the pointer about the middle of the window in degrees, counter-clockwise.
fn angle_between([from, to]: [[f64; 2]; 2]) -> Option<f64> {
    let is_far = |place: [f64; 2]| place[0].hypot(place[1]) > LEAST_TWIST_RADIUS;
    let across = from[0] * to[1] - from[1] * to[0];
    let along = from[0] * to[0] + from[1] * to[1];
    (is_far(from) && is_far(to)).then(|| across.atan2(along).to_degrees())
}

#[cfg(test)]
#[path = "drag_tests.rs"]
mod tests;
