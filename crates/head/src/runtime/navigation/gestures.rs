// SPDX-License-Identifier: GPL-2.0-only
//! Mouse and arrow-key gestures of the 3D view: middle drag pans, Shift + middle drag orbits,
//! the wheel zooms at the pointer (#4308).

use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey,
};

/// Turn of the view for each pixel of an orbit drag, in radians.
const ORBIT_RADIANS_PER_PIXEL: f64 = 0.01;
/// View-height factor of one wheel notch.
const WHEEL_ZOOM_FACTOR: f64 = 0.9;
/// Turn of the view for one press of an arrow key, in degrees.
const ARROW_STEP_DEGREES: f64 = 15.0;

/// The middle-button drag that is in progress.
#[derive(Default)]
pub(in crate::runtime) struct ViewGestures {
    last: Option<[i32; 2]>,
}

impl ViewGestures {
    /// A drag keeps the pointer, also when the pointer goes over a panel.
    pub(super) fn dragging(&self) -> bool {
        self.last.is_some()
    }

    /// The camera move of one event, or `None` when the event is not navigation.
    pub(super) fn command(&mut self, event: &ViewportEvent) -> Option<ViewportNavigation> {
        match event {
            ViewportEvent::Input(input) => self.input_command(*input),
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.last = None;
                None
            }
            _ => None,
        }
    }

    fn input_command(&mut self, input: ViewportInput) -> Option<ViewportNavigation> {
        match input {
            ViewportInput::Button {
                button: ViewportButton::Middle,
                pressed,
                position,
                ..
            } => {
                self.last = pressed.then_some(position);
                None
            }
            ViewportInput::Motion {
                position,
                modifiers,
            } => self.drag_command(position, modifiers),
            ViewportInput::Wheel { notches, position } => Some(wheel_zoom(notches, position)),
            _ => None,
        }
    }

    fn drag_command(
        &mut self,
        position: [i32; 2],
        modifiers: ViewportModifiers,
    ) -> Option<ViewportNavigation> {
        // Only a press starts a drag: a movement without a button must not turn into one.
        let last = self.last?;
        self.last = Some(position);
        let [x, y] = [0, 1].map(|axis| position[axis].saturating_sub(last[axis]));
        // Alt and Shift together move the view while another tool runs, as in a surface program.
        if !modifiers.shift || modifiers.alt {
            return Some(ViewportNavigation::Pan([x, y]));
        }
        Some(ViewportNavigation::Orbit {
            yaw: -f64::from(x) * ORBIT_RADIANS_PER_PIXEL,
            pitch: -f64::from(y) * ORBIT_RADIANS_PER_PIXEL,
        })
    }
}

fn wheel_zoom(notches: i32, position: [i32; 2]) -> ViewportNavigation {
    ViewportNavigation::Zoom {
        factor: WHEEL_ZOOM_FACTOR.powi(notches),
        anchor: Some(position),
    }
}

/// One press of an arrow key turns the view; the opposite key turns it back.
pub(super) fn arrow_navigation(event: &ViewportEvent) -> Option<ViewportNavigation> {
    let key = unmodified_pressed_key(event)?;
    let step = ARROW_STEP_DEGREES.to_radians();
    let (yaw, pitch) = match key {
        ViewportPhysicalKey::LeftArrow => (-step, 0.0),
        ViewportPhysicalKey::RightArrow => (step, 0.0),
        ViewportPhysicalKey::UpArrow => (0.0, -step),
        ViewportPhysicalKey::DownArrow => (0.0, step),
        _ => return None,
    };
    Some(ViewportNavigation::Orbit { yaw, pitch })
}

fn unmodified_pressed_key(event: &ViewportEvent) -> Option<ViewportPhysicalKey> {
    match event {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            pressed: true,
            modifiers,
            ..
        }) if *modifiers == ViewportModifiers::default() => Some(*key),
        _ => None,
    }
}

#[cfg(test)]
#[path = "gestures_tests.rs"]
mod tests;
