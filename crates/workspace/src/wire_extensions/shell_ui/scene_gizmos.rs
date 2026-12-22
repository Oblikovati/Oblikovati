// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `triad.*` and `manipulators.*` (#4217).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};
use std::collections::BTreeMap;

/// Interactive triad gizmo methods wired on `WorkspaceHost`.
pub const TRIAD_METHODS: [&str; 4] = [
    METHOD_TRIAD_SHOW,
    METHOD_TRIAD_UPDATE,
    METHOD_TRIAD_HIDE,
    METHOD_TRIAD_GET,
];

/// Direct-manipulation handle methods wired on `WorkspaceHost`.
pub const MANIPULATOR_METHODS: [&str; 2] = [METHOD_MANIPULATORS_SET, METHOD_MANIPULATORS_REMOVE];

#[derive(Clone)]
struct ManipulatorGroup {
    handles: Vec<ManipulatorHandleSpec>,
    command: String,
}

/// Session state of the add-in triad and manipulator groups.
#[derive(Default)]
pub(crate) struct SceneGizmosState {
    triad: TriadSpec,
    manipulators: BTreeMap<String, ManipulatorGroup>,
}

impl SceneGizmosState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_TRIAD_SHOW => Some(self.show_triad(request, true)),
            METHOD_TRIAD_UPDATE => Some(self.show_triad(request, false)),
            METHOD_TRIAD_HIDE => {
                self.triad.visible = false;
                Some(encode(&OKResult { ok: true }))
            }
            METHOD_TRIAD_GET => Some(encode(&self.triad)),
            METHOD_MANIPULATORS_SET => Some(self.set_manipulators(request)),
            METHOD_MANIPULATORS_REMOVE => Some(self.remove_manipulators(request)),
            _ => None,
        }
    }

    fn show_triad(&mut self, request: &[u8], force_visible: bool) -> Result<Vec<u8>, Error> {
        let method = if force_visible {
            METHOD_TRIAD_SHOW
        } else {
            METHOD_TRIAD_UPDATE
        };
        let mut args: ShowTriadArgs = decode(method, request)?;
        if force_visible {
            args.triad.visible = true;
        }
        self.triad = args.triad;
        encode(&OKResult { ok: true })
    }

    fn set_manipulators(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetManipulatorsArgs = decode(METHOD_MANIPULATORS_SET, request)?;
        if args.id.trim().is_empty() {
            return Err(Error("manipulators.set: id is required".into()));
        }
        let group = ManipulatorGroup {
            handles: args.handles.unwrap_or_default(),
            command: args.command,
        };
        let _ = (&group.handles, &group.command);
        self.manipulators.insert(args.id, group);
        encode(&OKResult { ok: true })
    }

    fn remove_manipulators(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RemoveManipulatorsArgs = decode(METHOD_MANIPULATORS_REMOVE, request)?;
        if self.manipulators.remove(&args.id).is_none() {
            return Err(Error(format!(
                "manipulators.remove: unknown manipulator group {:?}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }
}
