// SPDX-License-Identifier: GPL-2.0-only
//! Client application registry, and routes of assembly interference and PDF import.

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};

pub(super) const METHODS: &[&str] = &[
    METHOD_CLIENT_APPS_LIST,
    METHOD_CLIENT_APPS_REGISTER,
    METHOD_CLIENT_APPS_UNREGISTER,
    METHOD_INTERFERENCE_ANALYZE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_CLIENT_APPS_LIST => client_list(ws),
        METHOD_CLIENT_APPS_REGISTER => client_register(ws, request),
        METHOD_CLIENT_APPS_UNREGISTER => client_unregister(ws, request),
        METHOD_INTERFERENCE_ANALYZE => super::interference::analyze(ws, request),
        METHOD_IMPORT_PDF => super::pdf_import::import_pdf(ws, request),
        _ => return None,
    })
}

fn client_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&ListClientApplicationsResult {
        clients: Some(ws.host_ext.clients.clone()),
    })
}

fn client_register(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegisterClientApplicationArgs =
        decode_wire_arguments(METHOD_CLIENT_APPS_REGISTER, request)?;
    let name = args.name.trim();
    if name.is_empty() {
        return Err(Error("clientApps.register: name must not be empty".into()));
    }
    let id = ws.host_ext.next_client_id;
    ws.host_ext.next_client_id += 1;
    ws.host_ext.clients.push(ClientApplicationInfo {
        id,
        name: name.to_owned(),
    });
    encode_wire_reply(&RegisterClientApplicationResult { id })
}

fn client_unregister(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: UnregisterClientApplicationArgs =
        decode_wire_arguments(METHOD_CLIENT_APPS_UNREGISTER, request)?;
    let before = ws.host_ext.clients.len();
    ws.host_ext.clients.retain(|c| c.id != args.id);
    if ws.host_ext.clients.len() == before {
        return Err(Error(format!(
            "clientApps.unregister: client {} is not registered",
            args.id
        )));
    }
    ok_reply()
}
