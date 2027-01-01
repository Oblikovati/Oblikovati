// SPDX-License-Identifier: GPL-2.0-only
//! Move CV Normal with the pointer: a drag to the right with the left button moves the picked CVs
//! along the normal, the middle button along U, and the right button along V (#4405).

use super::{CvMoveTool, DesktopRuntime, PickedCvs, SENSITIVITY, no_steps, picked_cvs};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

/// The permitted steps in mm for each pixel.
const LIMITS: std::ops::RangeInclusive<f64> = 0.001..=1.0;
const BUTTONS: [ViewportButton; 3] = [
    ViewportButton::Left,
    ViewportButton::Middle,
    ViewportButton::Right,
];

/// The drag that runs: the position of its button in `BUTTONS`, and the place of the press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Held {
    button: usize,
    from: i32,
}

/// The typed step for one pixel.
fn sensitivity(text: &str) -> Result<f64, String> {
    let typed = text.trim().parse::<f64>().ok();
    let typed = typed.filter(|step| LIMITS.contains(step));
    typed.ok_or_else(|| format!("{SENSITIVITY} {text:?}: expected a number from 0.001 to 1"))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(in crate::runtime) fn try_route_cv_drag(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.cv_moves.held = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.show_cv_drag(position[0])
            }
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed,
                position,
                ..
            }) => self.press_cv_button(*button, *pressed, *position),
            _ => false,
        }
    }

    fn press_cv_button(&mut self, button: ViewportButton, pressed: bool, at: [i32; 2]) -> bool {
        match BUTTONS.iter().position(|it| *it == button) {
            Some(button) if pressed => self.hold_cvs(button, at),
            Some(button) => self.drop_cvs(button, at[0]),
            None => false,
        }
    }

    /// Without a picked CV the press goes to the selection.
    fn hold_cvs(&mut self, button: usize, position: [i32; 2]) -> bool {
        let tool = self.frame.cv_moves.tool.filter(|tool| !tool.has_steps);
        let picked: PickedCvs = picked_cvs(self.selected_model_items());
        if tool.is_none() || picked.is_empty() || self.view_is_covered(position) {
            return false;
        }
        self.frame.cv_moves.held.get_or_insert(Held {
            button,
            from: position[0],
        });
        true
    }

    /// The step in mm of a drag to `at`.
    fn cv_drag_step(&self, held: Held, at: i32) -> Result<f64, String> {
        let step = sensitivity(&self.frame.cv_moves.sensitivity)?;
        Ok(f64::from(at - held.from) * step)
    }

    fn show_cv_drag(&mut self, at: i32) -> bool {
        let Some(held) = self.frame.cv_moves.held else {
            return false;
        };
        let axis = ["N", "U", "V"][held.button];
        self.status_message = match self.cv_drag_step(held, at) {
            Ok(step) => format!("Move CV Normal: {axis} {step:.3} mm"),
            Err(reason) => reason,
        };
        true
    }

    fn drop_cvs(&mut self, button: usize, at: i32) -> bool {
        let held = self.frame.cv_moves.held;
        let Some((held, tool)) = held.zip(self.frame.cv_moves.tool) else {
            return false;
        };
        if held.button != button {
            return true;
        }
        self.frame.cv_moves.held = None;
        // A click is not a move.
        if held.from != at
            && let Err(reason) = self.end_cv_drag(tool, held, at)
        {
            self.status_message = reason;
        }
        true
    }

    fn end_cv_drag(&mut self, tool: &CvMoveTool, held: Held, at: i32) -> Result<(), String> {
        let mut steps = no_steps();
        steps[tool.order[held.button]] = format!("{} mm", self.cv_drag_step(held, at)?);
        self.move_picked_cvs(tool, &steps)
    }
}
