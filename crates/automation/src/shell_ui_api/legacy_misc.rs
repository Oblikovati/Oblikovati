// SPDX-License-Identifier: GPL-2.0-only
//! Remaining legacy `FileWorkspace`-dependent shell methods (`commandLine.submit`, `wire.offsetPlanar`).

use super::command_line::CommandLineState;
use crate::{brep_host::TransientBrepStore, decode, encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::keymap::Keymap;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Remaining legacy shell methods handled only on `FileHost`.
pub const LEGACY_SHELL_MISC_METHODS: [&str; 2] =
    [METHOD_COMMAND_LINE_SUBMIT, METHOD_WIRE_OFFSET_PLANAR];

/// State for the legacy command-line interpreter on `FileHost`.
#[derive(Default)]
pub(crate) struct LegacyShellMiscState {
    command_line: CommandLineState,
}

impl LegacyShellMiscState {
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        transient_brep: &mut TransientBrepStore<'_>,
        keymap: Option<&Keymap>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_COMMAND_LINE_SUBMIT => Some(self.submit_command_line(files, keymap, request)),
            METHOD_WIRE_OFFSET_PLANAR => Some(offset_planar_wire(files, transient_brep, request)),
            _ => None,
        }
    }

    fn submit_command_line<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        keymap: Option<&Keymap>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SubmitCommandLineArgs = decode(METHOD_COMMAND_LINE_SUBMIT, request)?;
        let result = self.command_line.submit(files, keymap, &args.line);
        encode(&result)
    }
}

fn offset_planar_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    transient_brep: &mut TransientBrepStore<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: OffsetPlanarWireArgs = decode(METHOD_WIRE_OFFSET_PLANAR, request)?;
    if args.wire_index < 0 {
        return Err(Error(format!(
            "wire.offsetPlanar: wireIndex must be >= 0, got {}",
            args.wire_index
        )));
    }
    if !args.distance.is_finite() || args.distance == 0.0 {
        return Err(Error(format!(
            "wire.offsetPlanar: distance must be finite and non-zero, got {}",
            args.distance
        )));
    }
    let normal = args
        .normal
        .as_deref()
        .ok_or_else(|| Error("wire.offsetPlanar: normal must be a 3-element vector".into()))?;
    if normal.len() != 3 || !normal.iter().all(|v| v.is_finite()) {
        return Err(Error(
            "wire.offsetPlanar: normal must be a 3-element finite vector".into(),
        ));
    }
    if normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2] <= 1e-18 {
        return Err(Error(
            "wire.offsetPlanar: normal vector must be non-zero".into(),
        ));
    }
    if !matches!(
        args.corner_closure.as_str(),
        "" | "arc" | "round" | "miter" | "intersection"
    ) {
        return Err(Error(format!(
            "wire.offsetPlanar: unknown cornerClosure {:?}",
            args.corner_closure
        )));
    }
    let handle = if args.handle > 0 {
        transient_brep
            .as_mut()
            .copy_handle(args.handle)
            .map_err(Error)?
            .handle
    } else {
        let _active = crate::part_owner::active_part(files)?;
        if args.body_index < 0 {
            return Err(Error(format!(
                "wire.offsetPlanar: bodyIndex must be >= 0, got {}",
                args.body_index
            )));
        }
        return Err(Error(format!(
            "wire.offsetPlanar: no planar wire {} on body {}",
            args.wire_index, args.body_index
        )));
    };
    encode(&OffsetPlanarWireResult {
        handle,
        wires: None,
    })
}
