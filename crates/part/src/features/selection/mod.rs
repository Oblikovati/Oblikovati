// SPDX-License-Identifier: GPL-2.0-only
//! The faces and the edges that the arguments of a feature select.
//!
//! A caller names an entity by its reference key, or by its geometry when it cannot know the
//! key (`GeomFaceSel`, `GeomEdgeSel`). All entities of one feature are on one body.
use super::wire_helpers::{
    dto::{decode_wire_ref, decode_wire_refs, vec3_from},
    wire_err,
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    kernel::NamedSolid,
};
use oblikovati_api::wire::featureargs::{GeomEdgeSel, GeomFaceSel};
use oblikovati_foundation::DomainError;
use serde_json::Value;

mod edge_geom;
mod face_geom;

pub(crate) use face_geom::face_at;

/// Entities of one kind and the body that has them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BodySelection {
    pub(crate) body: Vec<u8>,
    pub(crate) keys: Vec<Vec<u8>>,
}

/// Select the faces that `keys` and `geometry` name.
pub(crate) fn face_selection(
    ev: &EvaluatedPart,
    mut faces: Vec<Vec<u8>>,
    geometry: Option<&[GeomFaceSel]>,
    subject: &str,
) -> Result<BodySelection, DomainError> {
    for (index, selector) in geometry.unwrap_or_default().iter().enumerate() {
        let label = format!("{subject} facesGeom[{index}]");
        faces.push(face_at(ev, selector, &label)?);
    }
    if faces.is_empty() {
        return Err(wire_err(
            subject,
            "at least one item in faceRefs or facesGeom",
        ));
    }
    on_one_body(ev, faces, &format!("{subject} faces"))
}

/// The ways to select edges for a fillet or a chamfer.
pub(crate) struct EdgeSource<'a> {
    pub(crate) refs: Option<&'a [String]>,
    pub(crate) geometry: Option<&'a [GeomEdgeSel]>,
    /// The other arguments: `faceRefs` and `facesGeom` select all edges of a face (#4235), and
    /// `tangentPropagation` adds the edges that continue smoothly (#4234, default true).
    pub(crate) args: &'a Value,
}

fn collect_edge_keys(
    ev: &EvaluatedPart,
    source: &EdgeSource<'_>,
    subject: &str,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let mut edges = decode_wire_refs(source.refs, "edgeRefs")?;
    edges.extend(edge_geom::edges_at(
        ev,
        source.geometry.unwrap_or_default(),
        subject,
    )?);
    edges.extend(edges_of_faces(ev, source.args, subject)?);
    if edges.is_empty() {
        let msg = "at least one item in edgeRefs, edgesGeom, faceRefs, or facesGeom";
        return Err(wire_err(subject, msg));
    }
    Ok(edges)
}

/// Select edges directly, or as the boundary of faces.
pub(crate) fn edge_selection(
    ev: &EvaluatedPart,
    source: &EdgeSource<'_>,
    subject: &str,
) -> Result<BodySelection, DomainError> {
    let edges = collect_edge_keys(ev, source, subject)?;
    let picked = on_one_body(ev, edges, &format!("{subject} edges"))?;
    if tangent_propagation(source.args, subject)? {
        with_tangent_edges(ev, picked, subject)
    } else {
        Ok(picked)
    }
}

pub(crate) fn tangent_propagation(args: &Value, subject: &str) -> Result<bool, DomainError> {
    let raw = args.get("tangentPropagation").unwrap_or(&Value::Null);
    match raw {
        Value::Null => Ok(true),
        Value::Bool(value) => Ok(*value),
        _ => Err(wire_err(
            format!("{subject} tangentPropagation {raw}"),
            "true or false",
        )),
    }
}

fn edges_of_faces(
    ev: &EvaluatedPart,
    args: &Value,
    subject: &str,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let refs: Option<Vec<String>> = list_arg(args, "faceRefs", subject)?;
    let geometry: Option<Vec<GeomFaceSel>> = list_arg(args, "facesGeom", subject)?;
    let keys = decode_wire_refs(refs.as_deref(), "faceRefs")?;
    if keys.is_empty() && geometry.as_ref().is_none_or(Vec::is_empty) {
        return Ok(Vec::new());
    }
    let faces = face_selection(ev, keys, geometry.as_deref(), subject)?;
    let body = find_body_by_key(ev, &faces.body, subject)?;
    let mut edges = Vec::new();
    for face in &faces.keys {
        let boundary = body.face_boundary_edges(ev.scope(), ev.document_guid(), face);
        edges.extend(boundary.map_err(|cause| wire_err(subject, cause))?);
    }
    Ok(edges)
}

fn list_arg<T: serde::de::DeserializeOwned>(
    args: &Value,
    key: &str,
    subject: &str,
) -> Result<Option<Vec<T>>, DomainError> {
    let raw = args.get(key).cloned().unwrap_or(Value::Null);
    serde_json::from_value(raw).map_err(|cause| wire_err(format!("{subject} {key}"), cause))
}

fn with_tangent_edges(
    ev: &EvaluatedPart,
    picked: BodySelection,
    subject: &str,
) -> Result<BodySelection, DomainError> {
    let body = find_body_by_key(ev, &picked.body, subject)?;
    let mut edges = Vec::new();
    for seed in &picked.keys {
        let chain = body.tangent_edge_chain(ev.scope(), ev.document_guid(), seed);
        edges.extend(chain.map_err(|cause| wire_err(subject, cause))?);
    }
    Ok(BodySelection {
        body: picked.body,
        keys: without_repeats(edges),
    })
}

/// Find the body that has all `keys`, and refuse a key that no body has now.
fn on_one_body(
    ev: &EvaluatedPart,
    keys: Vec<Vec<u8>>,
    subject: &str,
) -> Result<BodySelection, DomainError> {
    for body in ev.evaluation().ordered_bodies() {
        if let Some(body_key) = matching_owner_body(ev, body, &keys, subject)? {
            return Ok(BodySelection {
                body: body_key,
                keys: without_repeats(keys),
            });
        }
    }
    let expected = "one body that has all of them now; read the reference keys again";
    Err(wire_err(
        format!("{subject} ({} selected)", keys.len()),
        expected,
    ))
}

fn matching_owner_body(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    keys: &[Vec<u8>],
    subject: &str,
) -> Result<Option<Vec<u8>>, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let refuse = |cause: String| wire_err(subject, cause);
    let mut own = body.subentity_reference_keys(scope, guid).map_err(refuse)?;
    own.extend(body.face_reference_keys(scope, guid).map_err(refuse)?);
    if !keys.iter().all(|key| own.contains(key)) {
        return Ok(None);
    }
    body.body_reference_key(scope, guid)
        .map(|k| Some(k.to_vec()))
        .map_err(refuse)
}

fn without_repeats(keys: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut seen = std::collections::BTreeSet::new();
    let first = |key: &Vec<u8>| seen.insert(key.clone());
    keys.into_iter().filter(first).collect()
}

/// Find the evaluated body with this reference key.
pub(crate) fn find_body_by_key<'a>(
    ev: &'a EvaluatedPart,
    body_key: &[u8],
    label: &str,
) -> Result<&'a NamedSolid, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    for body in ev.evaluation().ordered_bodies() {
        let key = body
            .body_reference_key(scope, guid)
            .map_err(|e| wire_err(label, e))?;
        if key == body_key {
            return Ok(body);
        }
    }
    Err(wire_err(label, "a body that is in the part now"))
}

/// Read a list of body references; each one must be a body of the part now.
pub(crate) fn body_key_list(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
    subject: &str,
    key: &str,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let subject = format!("{subject} {key}");
    let raw = args.get(key).cloned().unwrap_or_default();
    let refs: Option<Vec<String>> =
        serde_json::from_value(raw).map_err(|cause| wire_err(&subject, cause))?;
    let refs = refs.unwrap_or_default();
    let keys = refs.iter().map(|text| decode_wire_ref(text, &subject));
    let keys: Vec<_> = keys.collect::<Result<_, _>>()?;
    let part = eval.evaluate(doc)?;
    for body in &keys {
        find_body_by_key(&part, body, &subject)?;
    }
    Ok(keys)
}

/// Read an optional direction and make its length 1.
pub(crate) fn parse_opt_unit_vec(
    raw: Option<&[f64]>,
    label: &str,
) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(vec) = raw.filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let dir =
        vec3_from(Some(vec), [0.0, 0.0, 1.0]).map_err(|_| wire_err(label, "non-zero 3D vector"))?;
    let norm = crate::vec3::norm(dir);
    if !norm.is_finite() || norm <= crate::tolerances::DIRECTION_TOL {
        return Err(wire_err(label, "non-zero finite 3D vector"));
    }
    Ok(Some([dir[0] / norm, dir[1] / norm, dir[2] / norm]))
}
