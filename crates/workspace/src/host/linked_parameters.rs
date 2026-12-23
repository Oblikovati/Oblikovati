// SPDX-License-Identifier: GPL-2.0-only
//! Wire methods of `parameters.derivedTables.*` and `parameters.setAllModelValueType` (#4391).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_parameters::ParameterWireService;

pub(super) const METHODS: &[&str] = &[
    METHOD_PARAMETERS_DERIVED_TABLES_ADD,
    METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
    METHOD_PARAMETERS_DERIVED_TABLES_LIST,
    METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED,
    METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_PARAMETERS_DERIVED_TABLES_LIST => list(ws),
        METHOD_PARAMETERS_DERIVED_TABLES_ADD => add(ws, request),
        METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED => set_linked(ws, request),
        METHOD_PARAMETERS_DERIVED_TABLES_DELETE => delete(ws, request),
        METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE => sweep(ws, request),
        _ => return None,
    })
}

fn list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&ListDerivedParameterTablesResult {
        tables: Some(ws.linked_tables()?),
    })
}

fn add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DerivedParameterTableAddArgs =
        decode_wire_arguments(METHOD_PARAMETERS_DERIVED_TABLES_ADD, request)?;
    let linked = args.linked.unwrap_or_default();
    let id = ws.link_parameters(None, &args.source_document, &linked)?;
    encode_wire_reply(&table(ws, id)?)
}

fn set_linked(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DerivedParameterTableSetLinkedArgs =
        decode_wire_arguments(METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED, request)?;
    let source = table(ws, args.id)?.source_document;
    let linked = args.linked.unwrap_or_default();
    ws.link_parameters(Some(args.id), &source, &linked)?;
    encode_wire_reply(&table(ws, args.id)?)
}

fn table(ws: &WorkspaceState, id: i64) -> Result<DerivedParameterTableInfo, Error> {
    let mut tables = ws.linked_tables()?.into_iter();
    let found = tables.find(|table| table.id == id);
    found.ok_or_else(|| {
        Error(format!(
            "parameter table {id}: expected an existing table ID"
        ))
    })
}

fn delete(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args = decode_wire_arguments(METHOD_PARAMETERS_DERIVED_TABLES_DELETE, request)?;
    ws.edit_active_parameters("Delete Linked Parameters", |sheet, _| {
        ParameterWireService::derived_delete(sheet, args)
    })
}

fn sweep(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args = decode_wire_arguments(METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE, request)?;
    ws.edit_active_parameters("Set Model Values", |sheet, _| {
        encode_wire_reply(&ParameterWireService::sweep_choices(sheet, args)?)
    })
}
