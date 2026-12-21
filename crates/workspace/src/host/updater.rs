// SPDX-License-Identifier: GPL-2.0-only
//! Headless `application.*Update*` wire handlers for [`crate::WorkspaceHost`] (`#4315`).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    types::{
        INSTALL_ORIGIN_LINUX_STANDALONE, INSTALL_ORIGIN_MAC_OS_APP_BUNDLE,
        INSTALL_ORIGIN_WINDOWS_PORTABLE, InstallOriginKind, UPDATE_CHANNEL_NIGHTLY,
        UPDATE_CHANNEL_STABLE, UPDATE_PHASE_IDLE, UpdateChannel, UpdateStatusInfo,
    },
    wire::{
        METHOD_APPLICATION_APPLY_UPDATE, METHOD_APPLICATION_CHECK_UPDATES,
        METHOD_APPLICATION_DOWNLOAD_UPDATE, METHOD_APPLICATION_SET_UPDATE_CHANNEL,
        METHOD_APPLICATION_UPDATE_STATUS, SetUpdateChannelArgs, UpdateStatusResult,
    },
};

pub(super) const METHODS: &[&str] = &[
    METHOD_APPLICATION_UPDATE_STATUS,
    METHOD_APPLICATION_CHECK_UPDATES,
    METHOD_APPLICATION_DOWNLOAD_UPDATE,
    METHOD_APPLICATION_APPLY_UPDATE,
    METHOD_APPLICATION_SET_UPDATE_CHANNEL,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_APPLICATION_UPDATE_STATUS => Some(status_reply(ws, version)),
        METHOD_APPLICATION_SET_UPDATE_CHANNEL => Some(set_channel(ws, version, request)),
        METHOD_APPLICATION_CHECK_UPDATES
        | METHOD_APPLICATION_DOWNLOAD_UPDATE
        | METHOD_APPLICATION_APPLY_UPDATE => Some(Err(Error(format!(
            "method {method:?}: requires a desktop runtime updater host"
        )))),
        _ => None,
    }
}

fn status_reply(ws: &WorkspaceState, version: &str) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&UpdateStatusResult {
        status: UpdateStatusInfo {
            current_version: version.to_owned(),
            channel: ws.session_scalars.update_channel.clone(),
            origin: default_origin(),
            phase: UPDATE_PHASE_IDLE,
            available: None,
            staged_path: String::new(),
            last_checked_unix: None,
            last_error: String::new(),
        },
    })
}

fn set_channel(ws: &mut WorkspaceState, version: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetUpdateChannelArgs =
        decode_wire_arguments(METHOD_APPLICATION_SET_UPDATE_CHANNEL, request)?;
    ws.session_scalars.update_channel = parse_channel(&args.channel)?;
    status_reply(ws, version)
}

fn parse_channel(raw: &UpdateChannel) -> Result<UpdateChannel, Error> {
    match raw.0.as_ref() {
        "stable" => Ok(UPDATE_CHANNEL_STABLE),
        "nightly" => Ok(UPDATE_CHANNEL_NIGHTLY),
        other => Err(Error(format!(
            "update channel {other:?}: expected \"stable\" or \"nightly\""
        ))),
    }
}

fn default_origin() -> InstallOriginKind {
    if cfg!(target_os = "windows") {
        return INSTALL_ORIGIN_WINDOWS_PORTABLE;
    }
    if cfg!(target_os = "macos") {
        return INSTALL_ORIGIN_MAC_OS_APP_BUNDLE;
    }
    INSTALL_ORIGIN_LINUX_STANDALONE
}
