// SPDX-License-Identifier: GPL-2.0-only
//! Parameter, unit, material, appearance, and color-scheme wire routing for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::{Error, types::ASSET_PROJECT, wire::*};
use oblikovati_assets::{AssetChange, AssetWireService, DocumentAssets};
use oblikovati_foundation::{Document, DocumentId, DocumentKind, UnitsOfMeasure};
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

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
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
    if AssetWireService::COMMAND_METHODS.contains(&method) {
        return Some(dispatch_asset_command(ws, method, request));
    }
    if AssetWireService::ASSIGNMENT_METHODS.contains(&method) {
        return Some(dispatch_asset_assignment(ws, method, request));
    }
    try_parameter_or_unit(ws, method, request)
}

fn try_parameter_or_unit<F: DocumentFiles>(
    ws: &mut Workspace<F>,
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

fn dispatch_param_query<F: DocumentFiles>(
    ws: &Workspace<F>,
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

fn dispatch_param_mutation<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error(format!("{method}: no active document")))?;
    let (reply, kind, generation) = mutate_document_params(ws, id, method, request)?;
    ws.after_document_mutated(id, kind, generation)
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply)
}

fn mutate_document_params<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<(Vec<u8>, DocumentKind, Option<u64>), Error> {
    let doc = ws
        .document_mut(id)
        .ok_or_else(|| Error("active document missing".into()))?;
    let kind = doc.kind();
    let (reply, generation) = match doc {
        OpenDocument::Part(s) => run_part_param_tx(s, method, request)?,
        OpenDocument::Assembly(s) => run_assembly_param_tx(s, method, request)?,
        OpenDocument::Presentation(s) => run_pres_param_tx(s, method, request)?,
        OpenDocument::Drawing(_) => {
            return Err(Error(format!("{method}: drawings do not own parameters")));
        }
    };
    Ok((reply, kind, generation))
}

fn run_part_param_tx(
    session: &mut crate::session::DocumentSession<oblikovati_part::PartDocument>,
    method: &str,
    request: &[u8],
) -> Result<(Vec<u8>, Option<u64>), Error> {
    let mut sheet = session.document().parameters().clone();
    let mut next_id = session.document().base().reservations().high_water();
    let reply = apply_param_wire(&mut sheet, &mut next_id, method, request)?;
    let ((), generation) = session
        .edit_atomic(method, |doc| {
            reserve_up_to(doc.base_mut(), next_id)?;
            doc.replace_parameters(sheet)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok((reply, generation))
}

fn run_assembly_param_tx(
    session: &mut crate::session::DocumentSession<oblikovati_assembly::AssemblyDocument>,
    method: &str,
    request: &[u8],
) -> Result<(Vec<u8>, Option<u64>), Error> {
    let mut sheet = session.document().parameters().clone();
    let mut next_id = session.document().base().reservations().high_water();
    let reply = apply_param_wire(&mut sheet, &mut next_id, method, request)?;
    let ((), generation) = session
        .edit_atomic(method, |doc| {
            reserve_up_to(doc.base_mut(), next_id)?;
            *doc.parameters_mut() = sheet;
            Ok(())
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok((reply, generation))
}

fn run_pres_param_tx(
    session: &mut crate::session::DocumentSession<crate::session::PresentationDocument>,
    method: &str,
    request: &[u8],
) -> Result<(Vec<u8>, Option<u64>), Error> {
    let mut sheet = session.document().parameters().clone();
    let mut next_id = session.document().base().reservations().high_water();
    let reply = apply_param_wire(&mut sheet, &mut next_id, method, request)?;
    let ((), generation) = session
        .edit_atomic(method, |doc| {
            reserve_up_to(doc.base_mut(), next_id)?;
            *doc.parameters_mut() = sheet;
            Ok(())
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok((reply, generation))
}

fn reserve_up_to(
    base: &mut oblikovati_foundation::DocumentBase,
    target: u64,
) -> Result<(), oblikovati_foundation::DomainError> {
    while base.reservations().high_water() < target {
        base.reservations_mut().allocate()?;
    }
    Ok(())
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
        METHOD_PARAMETERS_ADD => {
            let a = decode_wire_arguments(method, req)?;
            encode_wire_reply(&ParameterWireService::add(sheet, &mut alloc, a)?)
        }
        METHOD_PARAMETERS_SET => {
            let a = decode_wire_arguments(method, req)?;
            encode_wire_reply(&ParameterWireService::set(sheet, a)?)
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
        METHOD_PARAMETERS_RENAME => encode_wire_reply(&ParameterWireService::rename(
            sheet,
            decode_wire_arguments(method, req)?,
        )?),
        METHOD_PARAMETERS_CONVERT => encode_wire_reply(&ParameterWireService::convert(
            sheet,
            decode_wire_arguments(method, req)?,
        )?),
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
        METHOD_PARAMETERS_UPDATE => encode_wire_reply(&ParameterWireService::update(
            sheet,
            decode_wire_arguments(method, req)?,
        )?),
        METHOD_PARAMETERS_IMPORT => encode_wire_reply(&ParameterWireService::import(
            sheet,
            alloc,
            decode_wire_arguments(method, req)?,
        )?),
        METHOD_PARAMETERS_SET_TOLERANCE => encode_wire_reply(
            &ParameterWireService::apply_tolerance(sheet, decode_wire_arguments(method, req)?)?,
        ),
        _ => apply_param_wire_settings(sheet, method, req),
    }
}

fn apply_param_wire_settings(
    sheet: &mut ParameterSheet,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_SET_EXPRESSION_LIST => encode_wire_reply(
            &ParameterWireService::replace_choices(sheet, decode_wire_arguments(method, req)?)?,
        ),
        METHOD_PARAMETERS_SET_SETTINGS => {
            ParameterWireService::apply_settings(sheet, decode_wire_arguments(method, req)?)?;
            ok_reply()
        }
        METHOD_DOCUMENTS_SET_UNITS => encode_wire_reply(&ParameterWireService::apply_units(
            sheet,
            decode_wire_arguments(method, req)?,
        )?),
        _ => apply_param_group_wire(sheet, method, req),
    }
}

fn apply_param_group_wire(
    sheet: &mut ParameterSheet,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_PARAMETERS_GROUPS_ADD => encode_wire_reply(&ParameterWireService::group_add(
            sheet,
            decode_wire_arguments(method, req)?,
        )?),
        METHOD_PARAMETERS_GROUPS_DELETE => {
            ParameterWireService::group_delete(sheet, decode_wire_arguments(method, req)?)
        }
        METHOD_PARAMETERS_GROUPS_SET_DISPLAY_NAME => {
            let a = decode_wire_arguments(method, req)?;
            encode_wire_reply(&ParameterWireService::group_rename(sheet, a)?)
        }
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

fn dispatch_asset_query<F: DocumentFiles>(
    ws: &Workspace<F>,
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

fn dispatch_asset_command<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let assets = ws
        .active_document()
        .and_then(OpenDocument::assets)
        .cloned()
        .unwrap_or_default();
    let prefs = ws.preferences();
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
        let next = apply_project_asset(&ws.preferences().project_assets, change)?;
        ws.preferences_mut().project_assets = next;
        return Ok(());
    }
    let (id, mut updated) = active_doc_assets(ws, method)?;
    apply_document_asset(&mut updated, change)?;
    commit_document_assets(ws, id, updated, method)
}

fn active_doc_assets<F: DocumentFiles>(
    ws: &Workspace<F>,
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

fn dispatch_asset_assignment<F: DocumentFiles>(
    ws: &mut Workspace<F>,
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

fn commit_document_assets<F: DocumentFiles>(
    ws: &mut Workspace<F>,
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
