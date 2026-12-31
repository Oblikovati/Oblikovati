// SPDX-License-Identifier: GPL-2.0-only
//! Move Locator: drag the label of a value away from the model. The value does not change (#4405).

use super::drawing::{DrawnLocator, Label};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.MoveLocator";
const PROMPT: &str = "Select and / or move locator(s)";
/// The pointer can be this far from the start of a label, in pixels.
const REACH: i32 = 12;
/// The size of the text of a label in pixels: the height, and the width of a character.
const TEXT: [i32; 2] = [28, 9];

/// The label that follows the mouse, in centimeters.
pub(super) struct LabelDrag {
    locator: u64,
    value: String,
    /// The place of the label before the drag.
    at: [f64; 3],
    /// The pixel of the press, and the place below it from which the label is `by` away.
    pressed: [i32; 2],
    start: [f64; 3],
    by: [f64; 3],
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_move_locator_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let document = part.map(|document| document.id());
        let document = document.ok_or("Move Locator: expected an open part")?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.mover = Some((document, None));
        self.status_message = PROMPT.into();
        Ok(true)
    }

    fn moves_locators(&self) -> bool {
        let front = self.workspace.active_document_id();
        let mover = self.frame.locators.mover.as_ref();
        mover.is_some_and(|(document, _)| Some(*document) == front)
    }

    /// Take the label at the pointer. False when Move Locator does not run.
    pub(super) fn press_locator_label(&mut self, position: [i32; 2]) -> bool {
        if !self.moves_locators() {
            return false;
        }
        let drag = self.label_below(position);
        self.status_message = match &drag {
            Some(drag) => format!("Move {}", drag.value),
            None => PROMPT.into(),
        };
        if let Some((_, held)) = &mut self.frame.locators.mover {
            *held = drag;
        }
        true
    }

    fn label_below(&self, position: [i32; 2]) -> Option<LabelDrag> {
        let (locator, label, pixel) = self.nearest_label(position)?;
        let (value, _, at, _) = label;
        let by = self.note_offset(locator, label, pixel)?;
        Some(LabelDrag {
            locator: locator.row.id,
            value: value.clone(),
            at: *at,
            pressed: position,
            start: Vec3::sub(self.place_beside(*at, position)?, by),
            by: [0.0; 3],
        })
    }

    fn nearest_label(&self, position: [i32; 2]) -> Option<(&DrawnLocator, &Label, [i32; 2])> {
        let labels = self
            .visible_locators()
            .flat_map(|locator| locator.labels.iter().map(move |it| (locator, it)));
        let below = labels.filter_map(|(locator, label)| {
            let [pixel, _] = self.label_pixels(locator, label)?;
            let away = [0, 1].map(|axis| position[axis] - pixel[axis]);
            let far = away[0].pow(2) + away[1].pow(2);
            is_on_label(away, &label.1).then_some((far, (locator, label, pixel)))
        });
        below.min_by_key(|(far, _)| *far).map(|(_, found)| found)
    }

    /// From the place of the value to an annotation that has its usual distance on the screen.
    fn note_offset(
        &self,
        locator: &DrawnLocator,
        (_, _, at, measured): &Label,
        pixel: [i32; 2],
    ) -> Option<[f64; 3]> {
        if !locator.is_note || at != measured {
            return Some([0.0; 3]);
        }
        Some(Vec3::sub(self.place_beside(*at, pixel)?, *at))
    }

    /// The place below the pointer that is as far away in the view as `at`.
    fn place_beside(&self, at: [f64; 3], position: [i32; 2]) -> Option<[f64; 3]> {
        let (ray, _) = self.view_line_at(position).ok()?;
        let normal = Vec3::sub(self.current_camera.target, self.current_camera.eye);
        let slope = Vec3::dot(ray.direction, normal);
        let part = Vec3::dot(Vec3::sub(at, ray.origin), normal) / slope;
        let place = Vec3::add(ray.origin, Vec3::scale(ray.direction, part));
        place.iter().all(|value| value.is_finite()).then_some(place)
    }

    pub(in crate::runtime) fn drag_locator_label(&mut self, position: [i32; 2]) {
        let held = self.frame.locators.mover.as_ref();
        let drag = held.and_then(|(_, drag)| drag.as_ref());
        let Some(drag) = drag.filter(|drag| drag.by != [0.0; 3] || drag.pressed != position) else {
            return;
        };
        let place = self.place_beside(drag.at, position);
        if let (Some(place), Some((_, Some(drag)))) = (place, &mut self.frame.locators.mover) {
            drag.by = Vec3::sub(place, drag.start);
        }
    }

    /// The new place of the label is one step of the history. The tool stays for the next label.
    pub(in crate::runtime) fn release_locator_label(&mut self, position: [i32; 2]) {
        self.drag_locator_label(position);
        let mover = self.frame.locators.mover.as_mut();
        let Some((document, Some(drag))) = mover.map(|(document, drag)| (*document, drag.take()))
        else {
            return;
        };
        if drag.by == [0.0; 3] {
            return;
        }
        let moved = self.workspace.edit_part(document, "Move Locator", |part| {
            part.move_locator_label(drag.locator, &drag.value, drag.by)
        });
        self.status_message = match moved {
            Ok(_) => PROMPT.into(),
            Err(cause) => cause.to_string(),
        };
        self.refresh_locators();
    }

    /// Where the label `value` is while the user moves it.
    pub(super) fn held_label_place(&self, locator: u64, value: &str) -> Option<[f64; 3]> {
        let (_, drag) = self.frame.locators.mover.as_ref()?;
        let drag = drag.as_ref()?;
        let is_held = drag.locator == locator && drag.value == value;
        is_held.then(|| Vec3::add(drag.at, drag.by))
    }

    /// Escape puts a held label back, and the next one ends the tool.
    pub(super) fn end_label_move(&mut self) -> bool {
        let Some((_, held)) = &mut self.frame.locators.mover else {
            return false;
        };
        if held.take().is_none() {
            self.frame.locators.mover = None;
            self.status_message = "Ready".into();
        }
        true
    }
}

/// The text is to the right of the place of the label and below it.
fn is_on_label([x, y]: [i32; 2], text: &str) -> bool {
    let width = TEXT[1] * i32::try_from(text.chars().count()).unwrap_or(i32::MAX / TEXT[1]);
    (-REACH..=REACH.saturating_add(width)).contains(&x) && (-REACH..=TEXT[0]).contains(&y)
}

#[cfg(test)]
#[path = "locator_move_tests.rs"]
mod tests;
