// SPDX-License-Identifier: GPL-2.0-only
//! Typed Fillet command with validation before publication (#4045).
use super::*;
use oblikovati_api::wire::{AddFeatureArgs, featureargs::Fillet};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(crate) struct EdgeBlendRequest<'a> {
    pub label: &'a str,
    pub command_name: &'a str,
    pub blend_kind: oblikovati_model::feature::part::PartBlendKind,
    pub edge_refs: Option<&'a [String]>,
    pub edges_geom: Option<&'a [oblikovati_api::wire::featureargs::GeomEdgeSel]>,
    pub tangent_propagation: bool,
    pub face_refs: Option<&'a [String]>,
    pub faces_geom: Option<&'a [crate::draft::geom::GeomFaceSelector]>,
}

pub(crate) fn extract_tangent_propagation(
    request: &mut AddFeatureArgs,
    label: &str,
    default: bool,
) -> Result<bool, Error> {
    let Some(serde_json::Value::Object(map)) = request.args.0.as_mut() else {
        return Ok(default);
    };
    let Some(value) = map.remove("tangentPropagation") else {
        return Ok(default);
    };
    value.as_bool().ok_or_else(|| {
        Error(format!(
            "{label} tangentPropagation {value}: expected a boolean"
        ))
    })
}

pub(crate) fn parse_edge_refs(edge_refs: Option<&[String]>) -> Result<Vec<Vec<u8>>, Error> {
    match edge_refs {
        Some(refs) => refs
            .iter()
            .map(|key| crate::reference_bytes::hex_bytes(key))
            .collect(),
        None => Ok(Vec::new()),
    }
}

pub(crate) type EdgeBlendCreator = Box<
    dyn FnOnce(
        &mut oblikovati_model::history::DocumentSnapshot,
        &mut oblikovati_model::history::RecipeReservations<'_>,
    ) -> Result<oblikovati_model::feature::FeatureId, Error>,
>;

pub(crate) fn apply_edge_blend<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn FilletAccess>,
    mut replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    spec: EdgeBlendRequest<'_>,
    prepare: impl FnOnce(
        &oblikovati_model::history::DocumentSnapshot,
        Vec<u8>,
        Vec<Vec<u8>>,
    ) -> Result<(String, EdgeBlendCreator), Error>,
) -> Result<Vec<u8>, Error> {
    let explicit_edges = parse_edge_refs(spec.edge_refs)?;
    let geom_selectors = spec.edges_geom.unwrap_or_default();
    let face_refs = spec.face_refs.unwrap_or_default();
    let faces_geom = spec.faces_geom.unwrap_or_default();
    if explicit_edges.is_empty()
        && geom_selectors.is_empty()
        && face_refs.is_empty()
        && faces_geom.is_empty()
    {
        return Err(Error(format!(
            "{} edgeRefs {:?}: expected one or more edgeRefs, edgesGeom, faceRefs, or facesGeom selectors",
            spec.label, spec.edge_refs
        )));
    }
    let document = crate::part_owner::active_part(files)?;
    let geom_edges =
        super::resolve_geom_edges(files, &mut replay, document, geom_selectors, spec.label)?;
    let face_edges = super::resolve_face_boundary_edges(
        files,
        &mut replay,
        document,
        face_refs,
        faces_geom,
        spec.label,
    )?;
    let edges = super::merge_unique_keys(
        super::merge_unique_keys(explicit_edges, geom_edges),
        face_edges,
    );
    let backend = backend.ok_or_else(|| {
        Error(format!(
            "{}: expected an injected certified geometry service",
            spec.label
        ))
    })?;
    let body = match &mut replay {
        Some(owner) => {
            super::blend_input_body(files, backend, Some(&mut **owner), document, &edges)?
        }
        None => super::blend_input_body(files, backend, None, document, &edges)?,
    };
    let edges = if spec.tangent_propagation {
        super::expand_tangent_edges(files, &mut replay, document, &body, edges)?
    } else {
        edges
    };
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let guid = workspace
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let (name, create_fn) = prepare(session.snapshot(), body, edges)?;
    let prefix = super::matching_blend_prefix(files, backend, replay.as_deref(), document)?;
    let ((reply, candidate), transition) = files
        .commands(document)
        .map_err(api_error)?
        .run_private_candidate(spec.command_name, create_fn, |candidate, id, history| {
            let (bodies, captured) = if let Some(prefix) = prefix {
                backend
                    .capture_with_prefix(spec.blend_kind, history, guid, candidate, id, &prefix)
                    .map_err(Error)?
            } else {
                let count = match spec.blend_kind {
                    oblikovati_model::feature::part::PartBlendKind::Fillet => {
                        backend.validate(guid, candidate, id)
                    }
                    oblikovati_model::feature::part::PartBlendKind::Chamfer => {
                        backend.validate_chamfer(guid, candidate, id)
                    }
                }
                .map_err(Error)?;
                (count, None)
            };
            let feature = candidate.work_geometry.get(id).map_err(api_error)?;
            let reply = crate::encode(&serde_json::json!({
                "id": id.0,
                "name": feature.name(),
                "kind": feature.definition().kind(),
                "suppressed": candidate.feature_suppressed(id).map_err(api_error)?,
                "health": "",
                "feature": name,
                "bodies": bodies,
                "healthy": true,
            }))?;
            Ok((reply, captured))
        })
        .map_err(api_error)?;
    super::publish_blend_candidate(files, replay, document, candidate, &transition)?;
    Ok(reply)
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn FilletAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    mut request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let tangent_propagation = extract_tangent_propagation(&mut request, "fillet", true)?;
    let mut raw = request.args.0.unwrap_or_else(|| serde_json::json!({}));
    let face_selectors = super::extract_face_selectors(&mut raw, "fillet")?;
    let input: Fillet = serde_json::from_value(raw).map_err(|cause| {
        Error(format!(
            "fillet arguments: expected the canonical Fillet object: {cause}"
        ))
    })?;
    require_supported(&input)?;
    apply_edge_blend(
        files,
        backend,
        replay,
        EdgeBlendRequest {
            label: "fillet",
            command_name: "Create fillet",
            blend_kind: oblikovati_model::feature::part::PartBlendKind::Fillet,
            edge_refs: input.edge_refs.as_deref(),
            edges_geom: input.edges_geom.as_deref(),
            tangent_propagation,
            face_refs: face_selectors.face_refs.as_deref(),
            faces_geom: face_selectors.faces_geom.as_deref(),
        },
        |snapshot, body, edges| {
            let prepared = prepare_fillet(snapshot, body, edges, &input.radius)?;
            let name = prepared.name.clone();
            Ok((name, Box::new(move |c, ids| prepared.create(c, ids))))
        },
    )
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
fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}
