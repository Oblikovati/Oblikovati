// SPDX-License-Identifier: GPL-2.0-only
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::MarkingMenus;

pub(crate) const METHODS: [&str; 2] = [METHOD_UI_GET_MARKING_MENU, METHOD_UI_SET_MARKING_MENU];
pub(crate) fn apply(
    menus: &mut MarkingMenus,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_UI_GET_MARKING_MENU => {
            let args: GetMarkingMenuArgs = decode(method, request)?;
            encode(&menus.get(args.environment))
        }
        METHOD_UI_SET_MARKING_MENU => {
            let args: SetMarkingMenuArgs = decode(method, request)?;
            menus.set(args.menu).map_err(Error)?;
            encode(&OKResult { ok: true })
        }
        _ => Err(Error(format!(
            "marking menu method {method:?}: expected one of {METHODS:?}"
        ))),
    }
}
