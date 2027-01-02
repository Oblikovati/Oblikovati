// SPDX-License-Identifier: GPL-2.0-only
//! Parameter, unit, material, appearance, and color-scheme wire routing for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::{session::OpenDocument, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::ASSET_PROJECT, wire::*};
use oblikovati_assets::{AssetChange, AssetWireService, DocumentAssets};
use oblikovati_foundation::{DocumentId, DocumentKind, UnitsOfMeasure};
use oblikovati_parameters::{ParameterSheet, ParameterWireService};
use oblikovati_storage::DocumentFiles;

pub(super) const MUTATION_METHODS: &[&str] = &[
    METHOD_PARAMETERS_ADD,
    METHOD_PARAMETERS_SET,
    METHOD_PARAMETERS_RENAME,
    METHOD_PARAMETERS_CONVERT,
    METHOD_PARAMETERS_DELETE,
    METHOD_PARAMETERS_UPDATE,
    METHOD_PARAMETERS_SET_TOLERANCE,
    METHOD_PARAMETERS_SET_EXPRESSION_LIST,
    METHOD_PARAMETERS_IMPORT,
    METHOD_PARAMETERS_SET_SETTINGS,
    METHOD_DOCUMENTS_SET_UNITS,
    METHOD_PARAMETERS_GROUPS_ADD,
    METHOD_PARAMETERS_GROUPS_DELETE,
    METHOD_PARAMETERS_GROUPS_SET_DISPLAY_NAME,
    METHOD_PARAMETERS_GROUPS_ADD_MEMBER,
    METHOD_PARAMETERS_GROUPS_REMOVE_MEMBER,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    try_asset_dispatch(ws, method, request)
        .or_else(|| super::derived_tables::try_dispatch(ws, method, request))
        .or_else(|| try_parameter_or_unit(ws, method, request))
}

/// A command can change the library of the project, which is on disk, thus it needs the files.
pub(super) fn try_library_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    AssetWireService::COMMAND_METHODS
        .contains(&method)
        .then(|| dispatch_asset_command(ws, method, request))
}

fn try_asset_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if AssetWireService::COLOR_SCHEME_METHODS.contains(&method) {
        let reg = &mut ws.preferences_mut().color_schemes;
        return Some(AssetWireService::apply_color_scheme(reg, method, request));
    }
    if AssetWireService::QUERY_METHODS.contains(&method) {
        return Some(dispatch_asset_query(ws, method, request));
    }
    if AssetWireService::ASSIGNMENT_METHODS.contains(&method) {
        return Some(dispatch_asset_assignment(ws, method, request));
    }
    None
}

fn try_parameter_or_unit(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if ParameterWireService::QUERY_METHODS.contains(&method) {
        return Some(dispatch_param_query(ws, method, request));
    }
    if MUTATION_METHODS.contains(&method) {
        return Some(dispatch_param_mutation(ws, method, request));
    }
    None
}

fn dispatch_param_query(
    ws: &WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let default_sheet = ParameterSheet::new(UnitsOfMeasure::default());
    let sheet = ws
        .active_document()
        .and_then(OpenDocument::parameters)
        .unwrap_or(&default_sheet);
    ParameterWireService::dispatch_query(sheet, method, request)
}

fn dispatch_param_mutation(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    ws.edit_active_parameters(method, |sheet, next_id| {
        apply_param_wire(sheet, next_id, method, request)
    })
}

fn call_param_wire<A, R>(
    method: &str,
    req: &[u8],
    f: impl FnOnce(A) -> Result<R, Error>,
) -> Result<Vec<u8>, Error>
where
    A: serde::de::DeserializeOwned + Default,
    R: serde::Serialize,
{
    encode_wire_reply(&f(decode_wire_arguments(method, req)?)?)
}

fn apply_param_wire(
    sheet: &mut ParameterSheet,
    next_id: &mut u64,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut alloc = || {
        *next_id += 1;
        Ok(*next_id)
    };
    match method {
        METHOD_PARAMETERS_ADD => call_param_wire(method, req, |a| {
            ParameterWireService::add(sheet, &mut alloc, a)
        }),
        METHOD_PARAMETERS_SET => {
            call_param_wire(method, req, |a| ParameterWireService::set(sheet, a))
        }
        _ => apply_param_wire_more(sheet, &mut alloc, method, req),
    }
}

fn apply_param_wire_more(
    sheet: &mut ParameterSheet,
    alloc: &mut impl FnMut() -> Result<u64, Error>,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_RENAME => {
            call_param_wire(method, req, |a| ParameterWireService::rename(sheet, a))
        }
        METHOD_PARAMETERS_CONVERT => {
            call_param_wire(method, req, |a| ParameterWireService::convert(sheet, a))
        }
        METHOD_PARAMETERS_DELETE => {
            ParameterWireService::delete(sheet, decode_wire_arguments(method, req)?)
        }
        _ => apply_param_wire_extended(sheet, alloc, method, req),
    }
}

fn apply_param_wire_extended(
    sheet: &mut ParameterSheet,
    alloc: &mut impl FnMut() -> Result<u64, Error>,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_UPDATE => {
            call_param_wire(method, req, |a| ParameterWireService::update(sheet, a))
        }
        METHOD_PARAMETERS_IMPORT => call_param_wire(method, req, |a| {
            ParameterWireService::import(sheet, alloc, a)
        }),
        METHOD_PARAMETERS_SET_TOLERANCE => call_param_wire(method, req, |a| {
            ParameterWireService::apply_tolerance(sheet, a)
        }),
        _ => apply_param_wire_settings(sheet, method, req),
    }
}

fn apply_param_wire_settings(
    sheet: &mut ParameterSheet,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_SET_EXPRESSION_LIST => call_param_wire(method, req, |a| {
            ParameterWireService::replace_choices(sheet, a)
        }),
        METHOD_PARAMETERS_SET_SETTINGS => {
            ParameterWireService::apply_settings(sheet, decode_wire_arguments(method, req)?)?;
            ok_reply()
        }
        METHOD_DOCUMENTS_SET_UNITS => {
            call_param_wire(method, req, |a| ParameterWireService::apply_units(sheet, a))
        }
        _ => apply_param_group_wire(sheet, method, req),
    }
}

fn apply_param_group_wire(
    sheet: &mut ParameterSheet,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_GROUPS_ADD => {
            call_param_wire(method, req, |a| ParameterWireService::group_add(sheet, a))
        }
        METHOD_PARAMETERS_GROUPS_DELETE => {
            ParameterWireService::group_delete(sheet, decode_wire_arguments(method, req)?)
        }
        METHOD_PARAMETERS_GROUPS_SET_DISPLAY_NAME => call_param_wire(method, req, |a| {
            ParameterWireService::group_rename(sheet, a)
        }),
        METHOD_PARAMETERS_GROUPS_ADD_MEMBER => apply_group_member(sheet, method, req, true),
        METHOD_PARAMETERS_GROUPS_REMOVE_MEMBER => apply_group_member(sheet, method, req, false),
        _ => Err(Error(format!("unsupported parameter method {method:?}"))),
    }
}

fn apply_group_member(
    sheet: &mut ParameterSheet,
    method: &str,
    req: &[u8],
    add: bool,
) -> Result<Vec<u8>, Error> {
    let args = decode_wire_arguments(method, req)?;
    encode_wire_reply(&ParameterWireService::group_membership(sheet, args, add)?)
}

fn dispatch_asset_query(
    ws: &WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let empty = DocumentAssets::default();
    let doc_assets = ws
        .active_document()
        .and_then(OpenDocument::assets)
        .unwrap_or(&empty);
    let prefs = ws.preferences();
    AssetWireService::query(
        doc_assets,
        &prefs.project_assets,
        &prefs.builtin_assets,
        method,
        request,
    )
}

fn active_assets_or_default(ws: &WorkspaceState) -> DocumentAssets {
    ws.active_document()
        .and_then(OpenDocument::assets)
        .cloned()
        .unwrap_or_default()
}

fn dispatch_asset_command<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let assets = active_assets_or_default(&ws.state);
    let prefs = ws.state.preferences();
    let change = AssetWireService::prepare_command(
        &assets,
        &prefs.project_assets,
        &prefs.builtin_assets,
        method,
        request,
    )?;
    let reply = change.response()?;
    commit_asset_change(ws, change, method)?;
    Ok(reply)
}

fn commit_asset_change<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    change: AssetChange,
    method: &str,
) -> Result<(), Error> {
    if change.source() == ASSET_PROJECT {
        let next = apply_project_asset(&ws.state.preferences().project_assets, change)?;
        return ws.keep_project_assets(next).map_err(Error);
    }
    let (id, mut updated) = active_doc_assets(&ws.state, method)?;
    apply_document_asset(&mut updated, change)?;
    commit_document_assets(&mut ws.state, id, updated, method)
}

fn active_doc_assets(
    ws: &WorkspaceState,
    method: &str,
) -> Result<(DocumentId, DocumentAssets), Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error(format!("{method}: no active document")))?;
    let assets = ws
        .document(id)
        .and_then(OpenDocument::assets)
        .cloned()
        .ok_or_else(|| Error(format!("{method}: document does not support assets")))?;
    Ok((id, assets))
}

fn apply_project_asset(
    project: &oblikovati_assets::ProjectAssetLibrary,
    change: AssetChange,
) -> Result<oblikovati_assets::ProjectAssetLibrary, Error> {
    match change {
        AssetChange::Material(m) => project.with_material(m).map_err(Error),
        AssetChange::Appearance(a) => project.with_appearance(a).map_err(Error),
    }
}

fn apply_document_asset(assets: &mut DocumentAssets, change: AssetChange) -> Result<(), Error> {
    match change {
        AssetChange::Material(m) => assets.embed_material(&m).map(|_| ()).map_err(Error),
        AssetChange::Appearance(a) => assets.embed_appearance(&a).map(|_| ()).map_err(Error),
    }
}

fn dispatch_asset_assignment(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (id, current) = active_doc_assets(ws, method)?;
    let prefs = ws.preferences();
    let updated = AssetWireService::prepare_assignment(
        &current,
        &prefs.project_assets,
        &prefs.builtin_assets,
        method,
        request,
        |_, _| Ok(()),
    )?;
    commit_document_assets(ws, id, updated, method)?;
    ok_reply()
}

pub(crate) fn commit_document_assets(
    ws: &mut WorkspaceState,
    id: DocumentId,
    assets: DocumentAssets,
    label: &str,
) -> Result<(), Error> {
    let kind = ws.document(id).map(OpenDocument::kind);
    let res = match kind {
        Some(DocumentKind::Part) => ws.edit_part(id, label, |d| {
            d.replace_assets(assets);
            Ok(())
        }),
        Some(DocumentKind::Assembly) => ws.edit_assembly(id, label, |d| {
            *d.assets_mut() = assets;
            Ok(())
        }),
        _ => return Err(Error(format!("{label}: document does not support assets"))),
    };
    res.map(|_| ()).map_err(|e| Error(e.to_string()))
}
