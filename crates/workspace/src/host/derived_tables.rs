// SPDX-License-Identifier: GPL-2.0-only
//! `parameters.derivedTables.*`: list and change the linked parameter tables (#4424, #4391).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_parameters::ParameterWireService;

pub(super) const METHODS: &[&str] = &[
    METHOD_PARAMETERS_DERIVED_TABLES_LIST,
    METHOD_PARAMETERS_DERIVED_TABLES_ADD,
    METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED,
    METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
    METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    METHODS
        .contains(&method)
        .then(|| dispatch(ws, method, request))
}

fn dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_DERIVED_TABLES_LIST => {
            let tables = Some(ws.derived_table_infos()?);
            encode_wire_reply(&ListDerivedParameterTablesResult { tables })
        }
        METHOD_PARAMETERS_DERIVED_TABLES_ADD => {
            let args = decode_wire_arguments(method, request)?;
            encode_wire_reply(&ws.add_derived_table(args)?)
        }
        METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED => {
            let args = decode_wire_arguments(method, request)?;
            encode_wire_reply(&ws.set_derived_table_linked(args)?)
        }
        METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE => {
            let args = decode_wire_arguments(method, request)?;
            ws.edit_active_parameters("Set Model Values", |sheet, _| {
                encode_wire_reply(&ParameterWireService::sweep_choices(sheet, args)?)
            })
        }
        _ => {
            let args = decode_wire_arguments(method, request)?;
            ws.edit_active_parameters("Delete Derived Parameters", |sheet, _| {
                ParameterWireService::derived_delete(sheet, args)
            })
        }
    }
}
