// SPDX-License-Identifier: GPL-2.0-only
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::Keymap;

pub(crate) const METHODS: [&str; 7] = [
    METHOD_KEYMAP_LIST,
    METHOD_KEYMAP_SET_CHORD,
    METHOD_KEYMAP_SET_ALIAS,
    METHOD_KEYMAP_RESET,
    METHOD_KEYMAP_RESET_ALL,
    METHOD_KEYMAP_EXPORT,
    METHOD_KEYMAP_IMPORT,
];

pub(crate) fn apply(map: &mut Keymap, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_KEYMAP_LIST => encode(&ListBindingsResult {
            bindings: Some(map.catalog()),
        }),
        METHOD_KEYMAP_EXPORT => encode(&map.export()),
        METHOD_KEYMAP_SET_CHORD => set_chord(map, method, request),
        METHOD_KEYMAP_SET_ALIAS => set_alias(map, method, request),
        METHOD_KEYMAP_RESET => reset(map, method, request),
        METHOD_KEYMAP_RESET_ALL => {
            map.reset_all();
            success()
        }
        METHOD_KEYMAP_IMPORT => {
            map.restore_saved(&decode(method, request)?)
                .map_err(Error)?;
            success()
        }
        _ => Err(Error(format!(
            "keymap method {method:?}: expected one of {METHODS:?}"
        ))),
    }
}
fn set_chord(map: &mut Keymap, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetChordArgs = decode(method, request)?;
    map.set_chord(&args.action_id, &args.chord).map_err(Error)?;
    success()
}
fn set_alias(map: &mut Keymap, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetAliasArgs = decode(method, request)?;
    map.set_alias(&args.action_id, &args.alias).map_err(Error)?;
    success()
}
fn reset(map: &mut Keymap, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ResetBindingArgs = decode(method, request)?;
    map.reset(&args.action_id).map_err(Error)?;
    success()
}
fn success() -> Result<Vec<u8>, Error> {
    encode(&OKResult { ok: true })
}
