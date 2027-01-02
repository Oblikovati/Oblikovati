// SPDX-License-Identifier: GPL-2.0-only
//! The arrows of the sizes of the open panel: the distances of Extrude (#4432) and the tangents of
//! Align Surface (#4405). The user drags an arrow, and the field and the preview follow. The arrow
//! of Rotational Scale also turns about its base.

use super::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::{GuiCommandState, PropertyPanelEvent};
use oblikovati_viewport::{ViewRay, ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

const COLOR: [f32; 4] = [1.0, 0.75, 0.2, 1.0];
/// Sizes in pixels, thus the zoom does not change them.
const HEAD: f64 = 12.0;
const REACH: f64 = 10.0;
/// The square of the sine between the view line and an arrow. Below it a small move of the pointer
/// is a very large distance, thus the arrow does not take the pointer.
const LEAST_SLOPE: f64 = 1.0e-3; // tol:angular
const MM_PER_CM: f64 = 10.0;

/// One distance of the panel: a line from the profile to the end of its side.
struct Arrow {
    field: &'static str,
    /// The middle of the profile (cm).
    base: [f64; 3],
    direction: [f64; 3],
    /// The length of the line (cm).
    length: f64,
    /// The value in the field for each centimeter of the line, in the unit `suffix`.
    ratio: f64,
    /// `" mm"`, or no text for a number without a unit.
    suffix: &'static str,
    /// The word before the size in the view. A number without a unit does not tell what it is.
    word: &'static str,
    turn: Option<Turn>,
}

/// The second field of an arrow that turns about its base.
struct Turn {
    field: &'static str,
    axis: [f64; 3],
    /// The direction of the arrow at the angle 0.
    rest: [f64; 3],
}

impl Turn {
    const fn new(field: &'static str, axis: [f64; 3], rest: [f64; 3]) -> Self {
        Self { field, axis, rest }
    }
}

#[derive(PartialEq)]
struct HandleKey {
    document: (DocumentId, u64),
    command: String,
    values: BTreeMap<String, PanelValue>,
}

/// The arrows for the present values of the panel, and the one that the pointer holds.
#[derive(Default)]
pub(super) struct DistanceHandles {
    key: Option<HandleKey>,
    shown: Vec<Arrow>,
    held: Option<&'static str>,
}

fn tip(handle: &Arrow) -> [f64; 3] {
    let along = Vec3::scale(handle.direction, handle.length);
    Vec3::add(handle.base, along)
}

/// The place on the line of the arrow (cm from its base) that is nearest to the view line.
fn length_at(handle: &Arrow, ray: &ViewRay) -> Option<f64> {
    let cosine = Vec3::dot(handle.direction, ray.direction);
    let slope = 1.0 - cosine * cosine;
    let between = Vec3::sub(ray.origin, handle.base);
    let along = Vec3::dot(between, handle.direction);
    let depth = Vec3::dot(between, ray.direction);
    (slope > LEAST_SLOPE).then_some((along - depth * cosine) / slope)
}

/// The distance (cm) and the angle (degrees) from the base of an arrow that turns to the place where
/// the view line meets the plane of the turn. None for a plane that the view shows as a line.
fn turned_to(handle: &Arrow, ray: &ViewRay) -> Option<(f64, f64)> {
    let turn = handle.turn.as_ref()?;
    let slope = Vec3::dot(ray.direction, turn.axis);
    if slope * slope <= LEAST_SLOPE {
        return None;
    }
    let depth = Vec3::dot(Vec3::sub(handle.base, ray.origin), turn.axis) / slope;
    let place = Vec3::add(ray.origin, Vec3::scale(ray.direction, depth));
    let offset = Vec3::sub(place, handle.base);
    let along = Vec3::dot(offset, turn.rest);
    let across = Vec3::dot(offset, Vec3::cross(turn.axis, turn.rest));
    let length = along.hypot(across);
    (length > 0.0).then(|| (length, across.atan2(along).to_degrees()))
}

/// The next 1, 2, or 5 with zeros that is not smaller than a pixel, in the unit of the field.
fn step_for(pixel: f64) -> f64 {
    let decade = 10_f64.powf(pixel.log10().floor());
    let steps = [1.0, 2.0, 5.0].map(|part| part * decade);
    let fits = steps.into_iter().find(|step| *step >= pixel);
    fits.unwrap_or(10.0 * decade)
}

/// The number of units in a centimeter, and the unit.
const fn shown_unit(is_length: bool) -> (f64, &'static str) {
    match is_length {
        true => (MM_PER_CM, " mm"),
        false => (1.0, ""),
    }
}

fn size_text(value: f64, suffix: &str) -> String {
    // The sum with 0 removes the sign of a zero.
    let value = (value * 1000.0).round() / 1000.0 + 0.0;
    let digits = format!("{value:.3}");
    let digits = digits.trim_end_matches('0').trim_end_matches('.');
    format!("{digits}{suffix}")
}

/// The value in the field for this length of the arrow. A distance of zero makes no solid, and a
/// tangent of zero has no direction.
fn dragged_distance(handle: &Arrow, length: f64, pixel: f64) -> f64 {
    let step = step_for(pixel * handle.ratio);
    let distance = length * handle.ratio;
    (distance / step).round().max(1.0) * step
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Read the arrows and the ends that the pointer can drag.
    pub(super) fn refresh_handles(&mut self) {
        self.refresh_distance_handles();
        self.refresh_blend_ends();
        self.refresh_keypoints();
    }

    pub(super) fn apply_handles(&self, commands: &mut GuiCommandState) {
        self.apply_distance_handles(commands);
        self.apply_blend_drags(commands);
        self.apply_keypoint_drags(commands);
        self.apply_curve_tool(commands);
    }

    /// Make the arrows for the present values of the panel.
    pub(super) fn refresh_distance_handles(&mut self) {
        let key = self.handle_key();
        if self.frame.distance_handles.key == key {
            return;
        }
        let shown = key.as_ref().and_then(|key| self.handles_for(key));
        let handles = &mut self.frame.distance_handles;
        handles.shown = shown.unwrap_or_default();
        handles.key = key;
    }

    fn handle_key(&self) -> Option<HandleKey> {
        let document = self.workspace.active_document()?;
        let tool = self.workspace.repl().active_tool()?;
        document.as_part()?;
        Some(HandleKey {
            document: (document.id(), document.generation()),
            command: tool.command_id().to_owned(),
            values: tool.commit_values(),
        })
    }

    fn handles_for(&mut self, key: &HandleKey) -> Option<Vec<Arrow>> {
        let part = self.workspace.evaluate_part(key.document.0).ok()?;
        let document = self.workspace.active_document()?.as_part()?.document();
        let handles = part.distance_handles(document, &key.command, &key.values);
        let arrows = handles.into_iter().map(|handle| {
            let (factor, suffix) = shown_unit(handle.has_unit());
            Arrow {
                field: handle.field,
                base: handle.base,
                direction: handle.direction,
                length: handle.length,
                ratio: handle.ratio * factor,
                suffix,
                word: handle.word(),
                turn: handle.turn.map(|it| Turn::new(it.field, it.axis, it.rest)),
            }
        });
        Some(arrows.collect())
    }

    pub(super) fn apply_distance_handles(&self, commands: &mut GuiCommandState) {
        for handle in &self.frame.distance_handles.shown {
            let ends = [tip(handle), handle.base].map(|at| self.handle_pixel(at));
            let [Some(tip), Some(base)] = ends else {
                continue;
            };
            let size = size_text(handle.length * handle.ratio, handle.suffix);
            let size = format!("{}{size}", handle.word);
            let lines = &mut commands.gizmo_lines;
            lines.push((vec![tip, base], COLOR, size));
            lines.extend(arrow_head(tip, base).map(|head| (head, COLOR, String::new())));
        }
    }

    fn handle_pixel(&self, at: [f64; 3]) -> Option<[i32; 2]> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        self.current_camera.model_pixel(at, extent).ok().flatten()
    }

    /// Give the event to the arrows; `true` when it must not go to other consumers.
    fn try_route_distance_handle(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.distance_handles.held = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.drag_distance_to(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                ..
            }) => self.hold_distance_at(*position),
            ViewportEvent::Input(ViewportInput::Button { .. }) => self.let_distance_go(event),
            _ => false,
        }
    }

    fn let_distance_go(&mut self, event: &ViewportEvent) -> bool {
        let is_release = matches!(
            event,
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                ..
            })
        );
        is_release && self.frame.distance_handles.held.take().is_some()
    }

    /// Give the event to the consumers of the view; `true` when the GUI must not get it. The GUI
    /// also gets the events of a drag, because a field keeps the keyboard and its old text until
    /// there is a press outside it.
    pub(super) fn keep_event_from_gui(&mut self, event: &ViewportEvent) -> bool {
        let was_held = self.holds_handle();
        let consumed = self.try_route_distance_handle(event)
            || self.try_route_blend_drag(event)
            || self.try_route_keypoint_drag(event)
            // The GUI would end the selection with this press, and the tool moves the selection.
            || self.try_route_cv_drag(event)
            || self.try_route_crease_drag(event)
            || self.try_route_transform_drag(event)
            || self.try_route_object_drag(event)
            || self.delete_key_takes_objects(event)
            || self.consume_runtime_viewport_event(event);
        consumed && !was_held && !self.holds_handle()
    }

    fn holds_handle(&self) -> bool {
        self.holds_distance_handle() || self.holds_blend_drag() || self.holds_keypoint()
    }

    fn holds_distance_handle(&self) -> bool {
        self.frame.distance_handles.held.is_some()
    }

    fn hold_distance_at(&mut self, position: [i32; 2]) -> bool {
        // The capture of the pointer is from the last frame, and a fast press after a move from the
        // panel is before the next one. The places of the widgets tell where the pointer is now.
        if self.view_is_covered(position) {
            return false;
        }
        let near = |at: [i32; 2]| {
            let apart = [0, 1].map(|axis| f64::from(at[axis] - position[axis]));
            apart[0].hypot(apart[1]) <= REACH
        };
        let ray = self.handle_ray(position);
        let mut shown = self.frame.distance_handles.shown.iter();
        let held = shown.find(|handle| {
            let is_near = self.handle_pixel(tip(handle)).is_some_and(near);
            is_near && ray.is_some_and(|ray| length_at(handle, &ray).is_some())
        });
        self.frame.distance_handles.held = held.map(|handle| handle.field);
        self.frame.distance_handles.held.is_some()
    }

    fn handle_ray(&self, position: [i32; 2]) -> Option<ViewRay> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        self.current_camera.pixel_ray(position, extent).ok()
    }

    fn drag_distance_to(&mut self, position: [i32; 2]) -> bool {
        let Some(field) = self.frame.distance_handles.held else {
            return false;
        };
        for (field, size) in self.sizes_at(field, position).unwrap_or_default() {
            self.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
                field_id: field.into(),
                value: PanelValue::Expression(size),
            });
        }
        // One frame can have the press and the move, thus the field can still be in edit.
        self.shell.property_panel_mut().end_field_edit();
        self.refresh_distance_handles();
        true
    }

    /// The fields that the arrow `field` changes, and their texts for this place of the pointer.
    fn sizes_at(&self, field: &str, position: [i32; 2]) -> Option<Vec<(&'static str, String)>> {
        let mut shown = self.frame.distance_handles.shown.iter();
        let handle = shown.find(|handle| handle.field == field)?;
        let ray = self.handle_ray(position)?;
        let pixel = self.pixel_scale().ok()?.at(tip(handle));
        let size = |length| {
            let distance = dragged_distance(handle, length, pixel);
            (handle.field, size_text(distance, handle.suffix))
        };
        let turned = handle.turn.as_ref().zip(turned_to(handle, &ray));
        Some(match turned {
            Some((turn, (length, degrees))) => {
                let step = step_for((pixel / length).to_degrees());
                let degrees = (degrees / step).round() * step;
                vec![size(length), (turn.field, size_text(degrees, " deg"))]
            }
            None => vec![size(length_at(handle, &ray)?)],
        })
    }
}

/// The two sides of the arrow head in pixels. An arrow toward the viewer has no head.
pub(super) fn arrow_head(tip: [i32; 2], base: [i32; 2]) -> Option<Vec<[i32; 2]>> {
    let back = [0, 1].map(|axis| f64::from(base[axis] - tip[axis]));
    let length = back[0].hypot(back[1]);
    if length < HEAD {
        return None;
    }
    let back = back.map(|part| part / length * HEAD);
    let side = |way: f64| {
        let across = [-back[1] * 0.5 * way, back[0] * 0.5 * way];
        [0, 1].map(|axis| tip[axis] + (back[axis] + across[axis]).round() as i32)
    };
    Some(vec![side(1.0), tip, side(-1.0)])
}

#[cfg(test)]
#[path = "distance_handles_tests.rs"]
mod tests;
