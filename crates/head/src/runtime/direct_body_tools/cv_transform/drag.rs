// SPDX-License-Identifier: GPL-2.0-only
//! Transform CV with the pointer: a drag to the right changes the picked CVs along the first axis
//! with the left button, along the second one with the middle button, and along the third one with
//! the right button. A click picks (#4405).

use super::{
    DesktopRuntime, NAME,
    choices::{Choices, Mode, Transform},
};
use crate::runtime::direct_body_tools::cv_moves::cv_parts;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const BUTTONS: [ViewportButton; 3] = [
    ViewportButton::Left,
    ViewportButton::Middle,
    ViewportButton::Right,
];
const PIXELS_IN_STEP: f64 = 100.0;
/// The falloff cannot have a radius of 0.
const LEAST_RADIUS_MM: f64 = 0.001;

/// The drag that runs: the axis of its button, and the place of the press.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HeldCvs {
    axis: usize,
    from: [i32; 2],
    /// The radius of Prop Mod in mm at the press with Shift. The drag changes only the radius.
    radius: Option<f64>,
}

/// The values of a drag of `pixels` to the right.
fn drag_values(choices: &Choices, axis: usize, pixels: i32) -> [f64; 3] {
    let way = f64::from(pixels) / PIXELS_IN_STEP;
    let mut values = [choices.transform.neutral(); 3];
    match choices.transform {
        // The factor is always more than 0.
        Transform::Scale => values = [way.exp2(); 3],
        Transform::NonPScale => values[axis] = way.exp2(),
        _ => values[axis] = way * choices.sensitivity(),
    }
    values
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(in crate::runtime) fn try_route_transform_drag(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.cv_transform.held = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.show_transform_drag(position[0])
            }
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed,
                position,
                modifiers,
            }) => self.press_cv_transform(*button, *pressed, *position, modifiers.shift),
            _ => false,
        }
    }

    fn press_cv_transform(
        &mut self,
        button: ViewportButton,
        is_down: bool,
        at: [i32; 2],
        is_shift: bool,
    ) -> bool {
        match BUTTONS.iter().position(|it| *it == button) {
            Some(axis) if is_down => self.hold_points(axis, at, is_shift),
            Some(axis) => self.drop_points(axis, at),
            None => false,
        }
    }

    /// Without a picked CV the press goes to the selection tool.
    fn hold_points(&mut self, axis: usize, at: [i32; 2], is_shift: bool) -> bool {
        let Ok(choices) = self.running_choices() else {
            return false;
        };
        let mut items = self.selected_model_items().iter();
        let has_cvs = items.any(|item| cv_parts(item).is_some());
        let is_pivot = choices.transform == Transform::Pivot;
        if self.view_is_covered(at) || !(has_cvs || is_pivot) {
            return false;
        }
        if is_pivot || choices.mode == Mode::Project {
            return axis == 0 && self.click_place_for_transform(choices, at);
        }
        if let Err(reason) = self.begin_transform_drag(&choices, axis, at, is_shift) {
            self.status_message = reason;
        }
        true
    }

    fn begin_transform_drag(
        &mut self,
        choices: &Choices,
        axis: usize,
        from: [i32; 2],
        is_shift: bool,
    ) -> Result<(), String> {
        let changes_radius = is_shift && choices.transform == Transform::PropMod;
        let radius = changes_radius.then(|| self.falloff_radius(choices));
        let radius = radius.transpose()?;
        let held = HeldCvs { axis, from, radius };
        self.frame.cv_transform.held.get_or_insert(held);
        Ok(())
    }

    /// A click gives the pivot, or the surface for the projection.
    fn click_place_for_transform(&mut self, choices: Choices, at: [i32; 2]) -> bool {
        let hit = self.pick_surface_at(at).and_then(|hit| {
            hit.ok_or_else(|| format!("{NAME}: no surface at this place. {}", choices.prompt()))
        });
        let done = hit.and_then(|hit| match choices.transform {
            Transform::Pivot => {
                self.put_pivot(choices, hit.point.map(|at| at * 10.0));
                Ok(())
            }
            _ => self.project_cvs(&hit),
        });
        if let Err(reason) = done {
            self.status_message = reason;
        }
        true
    }

    fn show_transform_drag(&mut self, at: i32) -> bool {
        let Some(held) = self.frame.cv_transform.held else {
            return false;
        };
        let Ok(choices) = self.running_choices() else {
            return false;
        };
        let pixels = at - held.from[0];
        if let Some(radius) = held.radius {
            self.show_radius(choices, radius, pixels);
            return true;
        }
        let [x, y, z] = choices.unlocked(drag_values(&choices, held.axis, pixels));
        self.status_message = format!("{NAME}: {x:.3} {y:.3} {z:.3}");
        true
    }

    fn show_radius(&mut self, mut choices: Choices, start: f64, pixels: i32) {
        let way = f64::from(pixels) / PIXELS_IN_STEP * choices.sensitivity();
        let radius = (start + way).max(LEAST_RADIUS_MM);
        choices.radius = format!("{radius:.3} mm");
        self.show_transform(choices);
        self.status_message = format!("{NAME}: radius {radius:.3} mm");
    }

    fn drop_points(&mut self, axis: usize, at: [i32; 2]) -> bool {
        let Some(held) = self.frame.cv_transform.held else {
            return false;
        };
        if held.axis != axis {
            return true;
        }
        self.frame.cv_transform.held = None;
        if let Err(reason) = self.end_transform_drag(held, at) {
            self.status_message = reason;
        }
        true
    }

    fn end_transform_drag(&mut self, held: HeldCvs, at: [i32; 2]) -> Result<(), String> {
        if held.radius.is_some() {
            return Ok(());
        }
        // A click is not a drag, and it changes the picks.
        if held.from == at {
            return self.pick_with_button(BUTTONS[held.axis], at);
        }
        let choices = self.running_choices()?;
        let values = drag_values(&choices, held.axis, at[0] - held.from[0]);
        self.transform_cvs(&choices, values, false)
    }
}
