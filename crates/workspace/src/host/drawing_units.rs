// SPDX-License-Identifier: GPL-2.0-only
//! The units of a drawing. A drawing has no parameters, thus it keeps only a length unit (#4434).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{
    session::OpenDocument, workspace_state::WorkspaceState, workspace_tool_commit::domain_err,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::{ParameterSheet, ParameterWireService};

type Reply = Result<Vec<u8>, Error>;

/// Read or change the units when a drawing is active; other documents have a parameter table.
pub(super) fn try_dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Option<Reply> {
    let drawing = ws.active_document().and_then(OpenDocument::as_drawing)?;
    let unit = drawing.document().length_unit();
    match method {
        METHOD_DOCUMENTS_GET_UNITS => {
            Some(units_in(unit).and_then(|units| encode_wire_reply(&units)))
        }
        METHOD_DOCUMENTS_SET_UNITS => Some(set_units(ws, unit, request)),
        _ => None,
    }
}

fn units_in(length: &str) -> Result<DocumentUnitsInfo, Error> {
    let args = SetDocumentUnitsArgs {
        length_unit: Some(Box::new(length.to_owned())),
        ..Default::default()
    };
    checked_units(args)
}

/// The usual units with these changes; an unknown unit is refused by its name.
fn checked_units(args: SetDocumentUnitsArgs) -> Result<DocumentUnitsInfo, Error> {
    let mut usual = ParameterSheet::new(UnitsOfMeasure::default());
    ParameterWireService::apply_units(&mut usual, args)
}

fn set_units(ws: &mut WorkspaceState, now: &str, request: &[u8]) -> Reply {
    let method = METHOD_DOCUMENTS_SET_UNITS;
    let asked = resolve_drawing_units(method, now, request)?;
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error(format!("{method}: expected an open drawing")))?;
    let set = ws.edit_drawing(id, "Document Units", |drawing| {
        drawing
            .set_length_unit(&asked.length_unit)
            .map_err(|cause| domain_err("document units", cause.to_string()))
    });
    set.map_err(|cause| Error(cause.to_string()))?;
    encode_wire_reply(&asked)
}

fn resolve_drawing_units(
    method: &str,
    now: &str,
    request: &[u8],
) -> Result<DocumentUnitsInfo, Error> {
    let mut args: SetDocumentUnitsArgs = decode_wire_arguments(method, request)?;
    let unit = args
        .length_unit
        .get_or_insert_with(|| Box::new(now.to_owned()))
        .clone();
    let asked = checked_units(args)?;
    let stored = units_in(&unit)?;
    if asked != stored {
        return Err(Error(format!(
            "{method}: a drawing keeps only a length unit; expected {stored:?}, got {asked:?}"
        )));
    }
    Ok(asked)
}

#[cfg(test)]
#[path = "drawing_units_tests.rs"]
mod tests;
