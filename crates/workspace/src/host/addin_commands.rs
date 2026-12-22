// SPDX-License-Identifier: GPL-2.0-only
//! `commands.create` and `commands.setState` on the one command catalog of the workspace.

use super::{decode_wire_arguments, ok_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, types::RibbonKey, wire::*};

/// Largest inline SVG icon of an add-in command, in bytes.
const MAX_INLINE_ICON_SVG_BYTES: usize = 16 * 1024;

/// Ribbon keys that the API contract names; the empty key is the ribbon of the active document.
const RIBBON_KEYS: [&str; 8] = [
    "",
    "ZeroDoc",
    "Part",
    "Assembly",
    "Drawing",
    "Presentation",
    "iFeatures",
    "UnknownDocument",
];

pub(super) fn create(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CreateCommandArgs = decode_wire_arguments(METHOD_COMMANDS_CREATE, request)?;
    validate_create(&args)?;
    ws.catalog_mut()
        .create_addin_command(&args)
        .map_err(|cause| Error(format!("commands.create: {cause}")))?;
    ok_reply()
}

pub(super) fn set_state(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetCommandStateArgs = decode_wire_arguments(METHOD_COMMANDS_SET_STATE, request)?;
    ws.catalog_mut()
        .set_state(&args)
        .map_err(|cause| Error(format!("commands.setState: {cause}")))?;
    ok_reply()
}

fn validate_create(args: &CreateCommandArgs) -> Result<(), Error> {
    if args.id.trim().is_empty() || args.display_name.trim().is_empty() {
        return Err(Error(format!(
            "commands.create: id={:?}, displayName={:?}: expected both non-empty",
            args.id, args.display_name
        )));
    }
    let ribbons = args.ribbons.as_deref().unwrap_or_default();
    std::iter::once(&args.ribbon)
        .chain(ribbons)
        .try_for_each(validate_ribbon)?;
    validate_icon("iconSvg", &args.icon_svg)?;
    validate_icon("iconSmallSvg", &args.icon_small_svg)
}

fn validate_ribbon(key: &RibbonKey) -> Result<(), Error> {
    if RIBBON_KEYS.contains(&key.0.as_ref()) {
        return Ok(());
    }
    Err(Error(format!(
        "commands.create: ribbon {:?}: expected one of {RIBBON_KEYS:?}",
        key.0
    )))
}

fn validate_icon(field: &str, svg: &str) -> Result<(), Error> {
    if svg.len() <= MAX_INLINE_ICON_SVG_BYTES {
        return Ok(());
    }
    Err(Error(format!(
        "commands.create: {field} of {} bytes: expected at most {MAX_INLINE_ICON_SVG_BYTES} bytes",
        svg.len()
    )))
}
