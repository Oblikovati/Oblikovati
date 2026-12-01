// SPDX-License-Identifier: GPL-2.0-only
//! Typed Fillet command with validation before publication (#4045).
use super::*;
use oblikovati_api::wire::{AddFeatureArgs, featureargs::Fillet};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn FilletAccess>,
    mut replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let input: Fillet = serde_json::from_value(
        request.args.0.unwrap_or_else(|| serde_json::json!({})),
    )
    .map_err(|cause| {
        Error(format!(
            "fillet arguments: expected the canonical Fillet object: {cause}"
        ))
    })?;
    require_supported(&input)?;
    let explicit_edges = parse_edge_refs(&input)?;
    let geom_selectors = input.edges_geom.as_deref().unwrap_or_default();
    if explicit_edges.is_empty() && geom_selectors.is_empty() {
        return Err(Error(format!(
            "fillet edgeRefs {:?}: expected one or more exact edge keys or edgesGeom selectors",
            input.edge_refs
        )));
    }
    let document = crate::part_owner::active_part(files)?;
    let geom_edges =
        super::resolve_geom_edges(files, &mut replay, document, geom_selectors, "fillet")?;
    let edges = super::merge_unique_keys(explicit_edges, geom_edges);
    let backend = backend
        .ok_or_else(|| Error("fillet: expected an injected certified geometry service".into()))?;
    let body = match &mut replay {
        Some(owner) => {
            super::blend_input_body(files, backend, Some(&mut **owner), document, &edges)?
        }
        None => super::blend_input_body(files, backend, None, document, &edges)?,
    };
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let guid = workspace
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let prepared = prepare_fillet(session.snapshot(), body, edges, &input.radius)?;
    let prefix = super::matching_blend_prefix(files, backend, replay.as_deref(), document)?;
    let ((reply, candidate), transition) =
        create(files, document, guid, backend, prepared, prefix)?;
    super::publish_blend_candidate(files, replay, document, candidate, &transition)?;
    Ok(reply)
}
fn parse_edge_refs(input: &Fillet) -> Result<Vec<Vec<u8>>, Error> {
    let Some(refs) = input.edge_refs.as_ref() else {
        return Ok(Vec::new());
    };
    refs.iter()
        .map(|key| crate::reference_bytes::hex_bytes(key))
        .collect()
}
fn require_supported(input: &Fillet) -> Result<(), Error> {
    let unsupported = input
        .edge_sets
        .as_ref()
        .is_some_and(|value| !value.is_empty())
        || input
            .face_refs_a
            .as_ref()
            .is_some_and(|value| !value.is_empty())
        || input
            .face_refs_b
            .as_ref()
            .is_some_and(|value| !value.is_empty())
        || !input.width.is_empty()
        || input.rho != 0.;
    if unsupported {
        return Err(Error(format!(
            "fillet options {input:?}: expected flat edgeRefs/edgesGeom and one constant radius without face or edgeSet selectors"
        )));
    }
    for (name, value, default) in [
        ("cornerType", &input.corner_type, "miter"),
        ("crossSection", &input.cross_section, "arc"),
        ("concaveStrategy", &input.concave_strategy, "outward"),
    ] {
        if !value.is_empty() && !value.eq_ignore_ascii_case(default) {
            return Err(Error(format!(
                "fillet {name} {value:?}: expected {default:?} or an empty default"
            )));
        }
    }
    Ok(())
}
fn create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    guid: oblikovati_model::identity::DocumentGuid,
    backend: &dyn FilletAccess,
    prepared: PreparedFillet,
    prefix: Option<crate::CertifiedPartPrefix>,
) -> Result<super::BlendTransaction, Error> {
    let name = prepared.name.clone();
    files.commands(document).map_err(api_error)?.run_private_candidate(
        "Create fillet",
        |candidate, ids| prepared.create(candidate, ids),
        |candidate, id, history| {
            let (bodies, captured) = if let Some(prefix) = prefix {
                backend.capture_with_prefix(oblikovati_model::feature::part::PartBlendKind::Fillet, history, guid, candidate, id, &prefix).map_err(Error)?
            } else { (backend.validate(guid, candidate, id).map_err(Error)?, None) };
            let feature = candidate.work_geometry.get(id).map_err(api_error)?;
            let reply = crate::encode(&serde_json::json!({"id": id.0, "name": feature.name(), "kind": feature.definition().kind(), "suppressed": candidate.feature_suppressed(id).map_err(api_error)?, "health": "", "feature": name, "bodies": bodies, "healthy": true}))?;
            Ok((reply, captured))
        },
    ).map_err(api_error)
}
fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}
