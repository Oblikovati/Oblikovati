// SPDX-License-Identifier: GPL-2.0-only
//! Move with the pointer: a drag to the right moves the selection along X with the left button,
//! along Y with the middle one, and along Z with the right one (#4405).

use super::{DesktopRuntime, NAME};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const BUTTONS: [ViewportButton; 3] = [
    ViewportButton::Left,
    ViewportButton::Middle,
    ViewportButton::Right,
];
const PIXELS_IN_STEP: f64 = 100.0;

/// The drag that runs: the axis of its button, and the place of the press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HeldObjects {
    axis: usize,
    from: i32,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(in crate::runtime) fn try_route_object_drag(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.object_move.held = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.show_object_drag(position[0])
            }
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed,
                position,
                ..
            }) => self.press_object_button(*button, *pressed, *position),
            _ => false,
        }
    }

    fn press_object_button(&mut self, button: ViewportButton, pressed: bool, at: [i32; 2]) -> bool {
        match BUTTONS.iter().position(|it| *it == button) {
            Some(axis) if pressed => self.hold_objects(axis, at),
            Some(axis) => self.drop_objects(axis, at[0]),
            None => false,
        }
    }

    /// Without a selection the press selects an object.
    fn hold_objects(&mut self, axis: usize, position: [i32; 2]) -> bool {
        if !self.frame.object_move.is_running()
            || self.selected_model_items().is_empty()
            || self.view_is_covered(position)
        {
            return false;
        }
        let from = position[0];
        self.frame
            .object_move
            .held
            .get_or_insert(HeldObjects { axis, from });
        true
    }

    /// The step in mm of a drag to `at`.
    fn object_drag_step(&self, held: HeldObjects, at: i32) -> [f64; 3] {
        let sensitivity: f64 = self.frame.object_move.sensitivity.parse().unwrap_or(1.0);
        let mut step = [0.0; 3];
        step[held.axis] = f64::from(at - held.from) * sensitivity / PIXELS_IN_STEP;
        step
    }

    fn show_object_drag(&mut self, at: i32) -> bool {
        let Some(held) = self.frame.object_move.held else {
            return false;
        };
        let [x, y, z] = self.object_drag_step(held, at);
        self.status_message = format!("{NAME}: {x:.3} {y:.3} {z:.3} mm");
        true
    }

    fn drop_objects(&mut self, axis: usize, at: i32) -> bool {
        let Some(held) = self.frame.object_move.held else {
            return false;
        };
        if held.axis != axis {
            return true;
        }
        self.frame.object_move.held = None;
        // A click is not a move.
        if held.from != at
            && let Err(reason) = self.move_selection(self.object_drag_step(held, at))
        {
            self.status_message = reason;
        }
        true
    }
}
