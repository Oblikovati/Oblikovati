// SPDX-License-Identifier: GPL-2.0-only
//! The move/rotate triad and the drag handles of the add-ins: `triad.*` and `manipulators.*`
//! (#4217, #4423).
//!
//! The window draws the strokes and gives the pointer as a line in model space. The drag math and
//! the events are here, thus a test does not need a window.

mod drag;
mod grips;
mod strokes;

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use drag::Gesture;
use oblikovati_api::{
    Error,
    types::{TRIAD_Z_RING, TriadSegment},
    wire::*,
};

pub(crate) use grips::Grip;

/// Interactive triad gizmo methods wired on `WorkspaceHost`.
pub const TRIAD_METHODS: [&str; 4] = [
    METHOD_TRIAD_SHOW,
    METHOD_TRIAD_UPDATE,
    METHOD_TRIAD_HIDE,
    METHOD_TRIAD_GET,
];

/// Direct-manipulation handle methods wired on `WorkspaceHost`.
pub const MANIPULATOR_METHODS: [&str; 2] = [METHOD_MANIPULATORS_SET, METHOD_MANIPULATORS_REMOVE];

/// The events that a pointer action makes, in their order.
pub(crate) type GizmoEvents = Vec<serde_json::Value>;

/// Session state of the add-in triad and the handle groups, in their order of creation.
#[derive(Default)]
pub(crate) struct SceneGizmosState {
    triad: TriadSpec,
    manipulators: Vec<SetManipulatorsArgs>,
    hovered: Option<Grip>,
    gesture: Option<Gesture>,
}

impl SceneGizmosState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        let done = match method {
            METHOD_TRIAD_GET => return Some(encode(&self.triad)),
            METHOD_TRIAD_SHOW | METHOD_TRIAD_UPDATE => self.show_triad(method, request),
            METHOD_TRIAD_HIDE => {
                self.hide_triad();
                Ok(())
            }
            METHOD_MANIPULATORS_SET => self.set_manipulators(request),
            METHOD_MANIPULATORS_REMOVE => self.remove_manipulators(request),
            _ => return None,
        };
        Some(done.and_then(|()| encode(&OKResult { ok: true })))
    }

    fn show_triad(&mut self, method: &str, request: &[u8]) -> Result<(), Error> {
        let mut args: ShowTriadArgs = decode(method, request)?;
        let allowed = args.triad.allowed.0.as_deref().unwrap_or_default();
        if let Some(wrong) = allowed.iter().find(|segment| segment.0 > TRIAD_Z_RING.0) {
            return Err(Error(format!(
                "{method}: allowed segment {}: expected 0 to {}",
                wrong.0, TRIAD_Z_RING.0
            )));
        }
        args.triad.visible |= method == METHOD_TRIAD_SHOW;
        self.triad = args.triad;
        if !self.triad.visible {
            self.hide_triad();
        }
        Ok(())
    }

    fn hide_triad(&mut self) {
        self.triad.visible = false;
        self.forget(|grip| matches!(grip, Grip::Triad(_)));
    }

    fn set_manipulators(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: SetManipulatorsArgs = decode(METHOD_MANIPULATORS_SET, request)?;
        let handles = args.handles.as_deref().unwrap_or_default();
        let unnamed = handles.iter().any(|handle| handle.id.trim().is_empty());
        if args.id.trim().is_empty() || unnamed {
            return Err(Error(format!(
                "{METHOD_MANIPULATORS_SET} {:?}: expected an id for the group and for each handle",
                args.id
            )));
        }
        match self.manipulators.iter_mut().find(|one| one.id == args.id) {
            Some(known) => *known = args,
            None => self.manipulators.push(args),
        }
        Ok(())
    }

    fn remove_manipulators(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: RemoveManipulatorsArgs = decode(METHOD_MANIPULATORS_REMOVE, request)?;
        let before = self.manipulators.len();
        self.manipulators.retain(|group| group.id != args.id);
        if self.manipulators.len() == before {
            return Err(Error(format!(
                "{METHOD_MANIPULATORS_REMOVE}: unknown manipulator group {:?}",
                args.id
            )));
        }
        self.forget(|grip| matches!(grip, Grip::Handle { group, .. } if *group == args.id));
        Ok(())
    }

    /// Remove the gizmos that belong to a command: the tool ended.
    pub(crate) fn drop_command_gizmos(&mut self) {
        if !self.triad.command.is_empty() {
            self.hide_triad();
        }
        self.manipulators.retain(|group| group.command.is_empty());
        let kept: Vec<String> = self.manipulators.iter().map(|one| one.id.clone()).collect();
        self.forget(|grip| matches!(grip, Grip::Handle { group, .. } if !kept.contains(group)));
    }

    /// A gizmo that is gone has no pointer over it and no gesture.
    fn forget(&mut self, gone: impl Fn(&Grip) -> bool) {
        self.hovered.take_if(|grip| gone(grip));
        self.gesture.take_if(|gesture| gone(&gesture.grip));
    }

    fn allows(&self, segment: TriadSegment) -> bool {
        let allowed = self.triad.allowed.0.as_deref().unwrap_or_default();
        allowed.is_empty() || allowed.contains(&segment)
    }
}
