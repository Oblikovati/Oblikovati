// SPDX-License-Identifier: GPL-2.0-only
//! Drag Keypoints: the user drags a point of the keypoint curves, and all curves that have it
//! follow (#4405). The change comes with the release of the button as one undo step.

mod arc_side;
mod stretch;
mod stroke;

use super::{DesktopRuntime, blend_curve_tools::front_part, blend_drags::ring};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;
use serde_json::json;

const COMMAND: &str = "Surface.DragKeypoints";
const NAME: &str = "Drag Keypoints";
const PROMPT: &str = "Drag a keypoint to a new place";
const COLOR: [f32; 4] = [1.0, 0.75, 0.2, 1.0];
const REACH: f64 = 9.0;
/// Half a side of the square of a keypoint, in pixels.
const SQUARE: i32 = 5;

/// A keypoint: its place (cm), and the features with the position of the keypoint in their points.
type Keypoint = ([f64; 3], Vec<(u64, usize)>);

/// The tool while it runs.
#[derive(Default)]
pub(super) struct KeypointDrags {
    document: Option<DocumentId>,
    /// The document and its generation for which `keypoints` are correct.
    key: Option<(DocumentId, u64)>,
    keypoints: Vec<Keypoint>,
    /// The keypoint that the pointer holds, and its new place.
    held: Option<(Keypoint, Option<[f64; 3]>)>,
    stroke: stroke::StrokeTool,
    /// The end of a curve that the pointer holds in the Stretch tool.
    stretched: Option<stretch::HeldEnd>,
}

impl KeypointDrags {
    pub(super) fn stop(&mut self) {
        *self = Self::default();
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_keypoint_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return self.try_stroke_command(command);
        }
        front_part!(self).map_err(|cause| format!("{NAME}: {cause}"))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.keypoint_drags.document = self.workspace.active_document_id();
        self.refresh_keypoints();
        self.status_message = match self.frame.keypoint_drags.keypoints.is_empty() {
            true => format!("{NAME}: the part has no visible keypoint curve"),
            false => format!("{NAME}: {PROMPT}"),
        };
        Ok(true)
    }

    /// Read the keypoints again after each change of the document.
    pub(super) fn refresh_keypoints(&mut self) {
        let front = self.workspace.active_document();
        let running = self.frame.keypoint_drags.document;
        let front = front.filter(|document| Some(document.id()) == running);
        let key = front.map(|document| (document.id(), document.generation()));
        if self.frame.keypoint_drags.key == key {
            return;
        }
        let found = key.map_or(Ok(Vec::new()), |_| self.read_keypoints());
        self.frame.keypoint_drags.keypoints = found.unwrap_or_else(|cause| {
            self.status_message = cause;
            Vec::new()
        });
        self.frame.keypoint_drags.key = key;
    }

    fn read_keypoints(&mut self) -> Result<Vec<Keypoint>, String> {
        let shown = self.visible_features()?;
        Ok(front_part!(self)?.keypoints(&shown))
    }

    pub(super) fn holds_keypoint(&self) -> bool {
        self.frame.keypoint_drags.held.is_some() || self.holds_stroke() || self.holds_curve_end()
    }

    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(super) fn try_route_keypoint_drag(&mut self, event: &ViewportEvent) -> bool {
        self.try_route_stroke(event)
            || self.try_route_stretch_drag(event)
            || self.try_route_held_keypoint(event)
    }

    fn try_route_held_keypoint(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.keypoint_drags.held = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.drag_keypoint_to(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            }) => self.press_keypoint(*pressed, *position),
            _ => false,
        }
    }

    fn press_keypoint(&mut self, pressed: bool, position: [i32; 2]) -> bool {
        match pressed {
            true => self.hold_keypoint_at(position),
            false => self.drop_keypoint(),
        }
    }

    fn hold_keypoint_at(&mut self, position: [i32; 2]) -> bool {
        let is_idle = self.frame.keypoint_drags.keypoints.is_empty();
        if is_idle || self.view_is_covered(position) {
            return false;
        }
        let gap = |at: [f64; 3]| {
            let pixel = self.end_pixel(at)?;
            let apart = [0, 1].map(|axis| f64::from(pixel[axis] - position[axis]));
            Some(apart[0].hypot(apart[1])).filter(|gap| *gap <= REACH)
        };
        let keypoints = self.frame.keypoint_drags.keypoints.iter();
        let near = keypoints.filter_map(|keypoint| Some((gap(keypoint.0)?, keypoint)));
        let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
        self.frame.keypoint_drags.held = nearest.map(|(_, keypoint)| (keypoint.clone(), None));
        self.holds_keypoint()
    }

    /// The keypoint moves in the plane through its start that is parallel to the screen.
    fn drag_keypoint_to(&mut self, position: [i32; 2]) -> bool {
        let Some(((at, _), _)) = &self.frame.keypoint_drags.held else {
            return false;
        };
        let to = self.point_beside(position, *at);
        match (to, &mut self.frame.keypoint_drags.held) {
            (Ok(to), Some((_, place))) => *place = Some(to),
            (Err(reason), _) => self.status_message = reason,
            _ => {}
        }
        true
    }

    fn drop_keypoint(&mut self) -> bool {
        let Some(((_, owners), to)) = self.frame.keypoint_drags.held.take() else {
            return false;
        };
        let Some(to) = to else {
            return true;
        };
        self.status_message = match self.move_keypoint(&owners, to) {
            Ok(()) => format!("{NAME}: {PROMPT}"),
            Err(reason) => format!("{NAME}: {reason}"),
        };
        true
    }

    fn move_keypoint(&mut self, owners: &[(u64, usize)], to: [f64; 3]) -> Result<(), String> {
        let edits = front_part!(self)?.moved_keypoint(owners, to);
        let edits = edits.map_err(|cause| cause.to_string())?;
        self.in_one_step(NAME, |rt| {
            edits.iter().try_for_each(|(feature, args)| {
                let edit = json!({ "id": feature, "args": args });
                rt.call_freeform_wire(METHOD_FEATURES_EDIT, &edit).map(drop)
            })
        })
    }

    pub(super) fn apply_keypoint_drags(&self, commands: &mut GuiCommandState) {
        self.show_stroke(commands);
        self.apply_stretch_drag(commands);
        self.show_keypoints(commands);
    }

    /// The square of each keypoint, and the way of the one that the pointer holds.
    fn show_keypoints(&self, commands: &mut GuiCommandState) {
        let drags = &self.frame.keypoint_drags;
        let places = drags.keypoints.iter().map(|(at, _)| *at);
        let held = drags
            .held
            .as_ref()
            .and_then(|((at, _), to)| Some([*at, (*to)?]));
        let lines = &mut commands.gizmo_lines;
        for at in places.chain(held.map(|[_, to]| to)) {
            let corners = self
                .end_pixel(at)
                .map(|at| [-SQUARE, SQUARE].map(|side| at.map(|place| place + side)));
            lines.extend(corners.map(|corners| (ring(corners), COLOR, String::new())));
        }
        let way = held.map(|ends| ends.map(|at| self.end_pixel(at)));
        if let Some([Some(from), Some(to)]) = way {
            lines.push((vec![from, to], COLOR, String::new()));
        }
    }
}

#[cfg(test)]
#[path = "keypoint_drags_tests.rs"]
mod tests;
