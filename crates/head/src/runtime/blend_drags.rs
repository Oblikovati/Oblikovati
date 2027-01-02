// SPDX-License-Identifier: GPL-2.0-only
//! What the pointer drags in the tools of a blend curve: a box around blend points, an attached
//! end along its curve, and the length of a tangent (#4405). The change comes with the release of
//! the button, thus one drag is one undo step.

use super::{
    DesktopRuntime,
    blend_curve_tools::{CurveTool, front_part},
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};

const COLOR: [f32; 4] = [1.0, 0.75, 0.2, 1.0];
const REACH: f64 = 9.0;
/// Half a side of the square of an attached end, in pixels.
const SQUARE: i32 = 6;
/// The grip of a tangent is this number of pixels behind its end, thus also a very short tangent
/// has a grip beside the square.
const GRIP: f64 = 26.0;
/// A shorter movement is a click.
const LEAST_DRAG: i32 = 4;
const MM_PER_CM: f64 = 10.0;

/// The pixels, the color, and the text of a line over the view.
type GizmoLine = (Vec<[i32; 2]>, [f32; 4], String);

/// An attached end of a blend curve, as the view shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ShownEnd {
    feature: u64,
    is_start: bool,
    at: [f64; 3],
    /// The end and the length (cm) of the tangent.
    tangent: Option<([f64; 3], f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    Place,
    /// The place along the tangent (cm) where the pointer took the grip.
    Tangent(f64),
}

/// What the pointer holds.
#[derive(Clone, Debug, PartialEq)]
enum Held {
    Box([[i32; 2]; 2]),
    End(ShownEnd, Grip, Option<Value>),
}

#[derive(Default)]
pub(super) struct BlendDrags {
    key: Option<(DocumentId, u64)>,
    ends: Vec<ShownEnd>,
    held: Option<Held>,
}

/// The end as the part has it now, or a return with `None`. This crate cannot name its type.
macro_rules! attached_end {
    ($runtime:expr, $end:expr) => {{
        let part = front_part!($runtime).ok()?;
        let handles = part.blend_handles(&[$end.feature].into()).ok()?;
        let mut handles = handles.into_iter();
        handles.find(|it| it.is_start() == $end.is_start)?
    }};
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Read the attached ends again after each change of the document.
    pub(super) fn refresh_blend_ends(&mut self) {
        let is_open = self.open_curve_tool() == Some(CurveTool::Edit);
        let document = self.workspace.active_document().filter(|_| is_open);
        let key = document.map(|it| (it.id(), it.generation()));
        if self.frame.blend_drags.key == key {
            return;
        }
        let ends = key.map_or(Ok(Vec::new()), |_| self.read_blend_ends());
        self.frame.blend_drags.ends = ends.unwrap_or_else(|cause| {
            self.status_message = cause;
            Vec::new()
        });
        self.frame.blend_drags.key = key;
    }

    fn read_blend_ends(&mut self) -> Result<Vec<ShownEnd>, String> {
        let shown = self.visible_features()?;
        let handles = front_part!(self)?.blend_handles(&shown);
        let handles = handles.map_err(|cause| cause.to_string())?.into_iter();
        let ends = handles.map(|handle| ShownEnd {
            feature: handle.feature(),
            is_start: handle.is_start(),
            at: handle.at(),
            tangent: handle
                .tangent()
                .map(|(_, length)| (handle.tip(length), length)),
        });
        Ok(ends.collect())
    }

    pub(super) fn holds_blend_drag(&self) -> bool {
        self.frame.blend_drags.held.is_some()
    }

    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(super) fn try_route_blend_drag(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.blend_drags.held = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.drag_blend_to(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            }) => self.press_blend(*pressed, *position),
            _ => self.delete_key_takes_blend_points(event),
        }
    }

    fn press_blend(&mut self, pressed: bool, position: [i32; 2]) -> bool {
        match pressed {
            true => self.hold_blend_at(position),
            false => self.end_blend_drag(),
        }
    }

    fn delete_key_takes_blend_points(&mut self, event: &ViewportEvent) -> bool {
        let is_delete = matches!(
            event,
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Delete,
                pressed: true,
                ..
            })
        );
        let is_text = self.frame.want_text_input || self.frame.popup_open;
        if !is_delete || is_text || self.picked_blend_points().is_empty() {
            return false;
        }
        let done = self.delete_picked_blend_points();
        self.report_blend_action("Delete Blend Points", done);
        true
    }

    fn hold_blend_at(&mut self, position: [i32; 2]) -> bool {
        let tool = self.open_curve_tool();
        if tool.is_none() || self.view_is_covered(position) {
            return false;
        }
        let held = match tool {
            Some(CurveTool::Pick) => Some(Held::Box([position; 2])),
            Some(CurveTool::Edit) => self.end_at(position),
            _ => None,
        };
        self.frame.blend_drags.held = held;
        self.holds_blend_drag()
    }

    fn end_at(&self, position: [i32; 2]) -> Option<Held> {
        let is_near = |at: [i32; 2]| {
            f64::from(at[0] - position[0]).hypot(f64::from(at[1] - position[1])) <= REACH
        };
        let ends = &self.frame.blend_drags.ends;
        let tangent = ends.iter().find_map(|end| {
            self.grip_pixel(end).filter(|at| is_near(*at))?;
            Some(Held::End(
                *end,
                Grip::Tangent(self.along(end, position)?),
                None,
            ))
        });
        tangent.or_else(|| {
            let mut ends = ends.iter();
            let end = ends.find(|end| self.end_pixel(end.at).is_some_and(is_near))?;
            Some(Held::End(*end, Grip::Place, None))
        })
    }

    fn along(&self, end: &ShownEnd, position: [i32; 2]) -> Option<f64> {
        let (ray, _) = self.view_line_at(position).ok()?;
        let handle = attached_end!(self, end);
        handle.along([ray.origin, ray.direction])
    }

    fn drag_blend_to(&mut self, position: [i32; 2]) -> bool {
        let Some(mut held) = self.frame.blend_drags.held.take() else {
            return false;
        };
        match &mut held {
            Held::Box([_, corner]) => *corner = position,
            Held::End(end, grip, args) => {
                if let Some((moved, change)) = self.dragged_end(end, *grip, position) {
                    (*end, *args) = (moved, Some(change));
                }
            }
        }
        self.frame.blend_drags.held = Some(held);
        true
    }

    /// The end with its new place or its new tangent, and the arguments for it.
    fn dragged_end(
        &self,
        end: &ShownEnd,
        grip: Grip,
        position: [i32; 2],
    ) -> Option<(ShownEnd, Value)> {
        let (ray, _) = self.view_line_at(position).ok()?;
        let line = [ray.origin, ray.direction];
        match grip {
            Grip::Place => self.slid_end(end, line),
            Grip::Tangent(from) => self.lengthened_end(end, line, from),
        }
    }

    /// The direction at the new place comes with the release, thus the drag shows no tangent.
    fn slid_end(&self, end: &ShownEnd, line: [[f64; 3]; 2]) -> Option<(ShownEnd, Value)> {
        let handle = attached_end!(self, end);
        let slid = handle.slid(line);
        let moved = ShownEnd {
            at: slid.at,
            tangent: None,
            ..*end
        };
        Some((moved, slid.args))
    }

    fn lengthened_end(
        &self,
        end: &ShownEnd,
        line: [[f64; 3]; 2],
        from: f64,
    ) -> Option<(ShownEnd, Value)> {
        let handle = attached_end!(self, end);
        let (_, before) = handle.tangent()?;
        let (length, args) = handle.lengthened(before + handle.along(line)? - from);
        let tangent = Some((handle.tip(length), length));
        Some((ShownEnd { tangent, ..*end }, args))
    }

    fn end_blend_drag(&mut self) -> bool {
        match self.frame.blend_drags.held.take() {
            None => return false,
            Some(Held::Box(corners)) if is_drag(corners) => {
                let done = self.box_blend_points(corners);
                self.report_blend_action(CurveTool::Pick.title(), done);
            }
            Some(Held::End(end, _, Some(args))) => {
                let edit = json!({ "id": end.feature, "args": args });
                let done = self.call_freeform_wire(METHOD_FEATURES_EDIT, &edit);
                let done = done.map(|_| "The blend curve is changed".to_owned());
                self.report_blend_action(CurveTool::Edit.title(), done);
            }
            // The user interface makes a click of a press without a movement.
            Some(_) => {}
        }
        true
    }

    pub(super) fn end_pixel(&self, at: [f64; 3]) -> Option<[i32; 2]> {
        self.view_pixel(self.view_mirror().shown_point(at))
    }

    /// The grip of the tangent is on the line of the tangent, behind its end.
    fn grip_pixel(&self, end: &ShownEnd) -> Option<[i32; 2]> {
        let (tip, _) = end.tangent?;
        let handle = attached_end!(self, end);
        // One centimeter gives the direction in the picture, also for a very short tangent.
        let [from, ahead] = [handle.at(), handle.tip(1.0)].map(|at| self.end_pixel(at));
        let (from, ahead, tip) = (from?, ahead?, self.end_pixel(tip)?);
        let way = [0, 1].map(|axis| f64::from(ahead[axis] - from[axis]));
        let size = way[0].hypot(way[1]);
        (size >= 1.0)
            .then(|| [0, 1].map(|axis| tip[axis] + (way[axis] / size * GRIP).round() as i32))
    }

    /// The squares, the tangents, and the box over the view.
    pub(super) fn apply_blend_drags(&self, commands: &mut GuiCommandState) {
        let drags = &self.frame.blend_drags;
        let lines = &mut commands.gizmo_lines;
        if let Some(Held::Box(corners)) = drags.held.as_ref() {
            lines.push((ring(*corners), COLOR, String::new()));
        }
        for end in &drags.ends {
            let held = match &drags.held {
                Some(Held::End(held, ..)) if is_same_end(held, end) => held,
                _ => end,
            };
            self.add_end_lines(held, lines);
        }
    }

    fn add_end_lines(&self, end: &ShownEnd, lines: &mut Vec<GizmoLine>) {
        let Some(at) = self.end_pixel(end.at) else {
            return;
        };
        let name = if end.is_start { "A" } else { "B" };
        let corners = [-SQUARE, SQUARE].map(|side| at.map(|place| place + side));
        lines.push((ring(corners), COLOR, String::new()));
        if let (Some(grip), Some((_, length))) = (self.grip_pixel(end), end.tangent) {
            let size = format!("Tangent {name} {:.3} mm", length * MM_PER_CM);
            lines.push((vec![grip, at], COLOR, size));
            let corners = [-SQUARE / 2, SQUARE / 2].map(|side| grip.map(|place| place + side));
            lines.push((ring(corners), COLOR, String::new()));
        }
    }
}

fn is_same_end(a: &ShownEnd, b: &ShownEnd) -> bool {
    (a.feature, a.is_start) == (b.feature, b.is_start)
}

fn is_drag([from, to]: [[i32; 2]; 2]) -> bool {
    (0..2).any(|axis| (to[axis] - from[axis]).abs() >= LEAST_DRAG)
}

pub(super) fn ring([[left, top], [right, bottom]]: [[i32; 2]; 2]) -> Vec<[i32; 2]> {
    let start = [left, top];
    vec![start, [right, top], [right, bottom], [left, bottom], start]
}

#[cfg(test)]
#[path = "blend_drags_tests.rs"]
mod tests;
