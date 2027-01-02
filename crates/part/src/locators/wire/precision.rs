// SPDX-License-Identifier: GPL-2.0-only
//! The requests for the number of isoparametric curves on a surface (#4405).

use super::{
    bodies::{KeyedBody, keyed_bodies, listed_bodies},
    fields::word_of,
};
use crate::{
    PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    kernel::body_queries::mesh_deviation::mesh_vertices::is_mesh,
};
use oblikovati_api::wire::{
    GetPatchPrecisionArgs, METHOD_SURFACES_GET_PATCH_PRECISION,
    METHOD_SURFACES_SET_PATCH_PRECISION, PatchPrecisionInfo, PatchPrecisionResult,
    SetPatchPrecisionArgs,
};
use oblikovati_foundation::DomainError;

const MODES: [(&str, bool); 2] = [("absolute", false), ("relative", true)];

/// The text of the body in a locator.
fn item_of(body: &KeyedBody<'_>) -> String {
    format!("body:{}", body.key)
}

/// A body without its own numbers has one curve for each span, to which a relative number adds.
fn precision_of(doc: &PartDocument, body: &KeyedBody<'_>) -> PatchPrecisionInfo {
    let [u, v] = doc.patch_precision(&item_of(body)).unwrap_or([1; 2]);
    PatchPrecisionInfo {
        body_key: body.key.clone(),
        u,
        v,
    }
}

fn precision_reply<'a>(
    doc: &PartDocument,
    bodies: impl Iterator<Item = &'a KeyedBody<'a>>,
) -> Result<String, DomainError> {
    let surfaces = bodies.map(|body| precision_of(doc, body)).collect();
    encode_json(&PatchPrecisionResult {
        surfaces: Some(surfaces),
    })
}

pub(super) fn read_precision(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: GetPatchPrecisionArgs = decode_json(METHOD_SURFACES_GET_PATCH_PRECISION, json)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies = keyed_bodies(&evaluated)?;
    let listed = listed_bodies(&bodies, args.body_keys.as_deref())?;
    match listed.is_empty() {
        true => precision_reply(doc, bodies.iter()),
        false => precision_reply(doc, listed.into_iter()),
    }
}

pub(super) fn set_precision(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetPatchPrecisionArgs = decode_json(METHOD_SURFACES_SET_PATCH_PRECISION, json)?;
    let is_relative = word_of("mode", &args.mode, &MODES)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies = keyed_bodies(&evaluated)?;
    let listed = listed_bodies(&bodies, args.body_keys.as_deref())?;
    if listed.is_empty() {
        return Err(wire_err("bodyKeys []", "the key of one or more bodies"));
    }
    refuse_meshes(&evaluated, &listed)?;
    let items: Vec<String> = listed.iter().map(|body| item_of(body)).collect();
    doc.set_patch_precision(&items, [args.u, args.v], is_relative)?;
    precision_reply(doc, listed.into_iter())
}

/// The triangles of a mesh have no isoparametric curves.
fn refuse_meshes(evaluated: &EvaluatedPart, bodies: &[&KeyedBody<'_>]) -> Result<(), DomainError> {
    for body in bodies {
        let shape = body
            .solid
            .native_shape(evaluated.scope(), evaluated.document_guid());
        let is_mesh = shape.and_then(is_mesh);
        if is_mesh.map_err(|cause| wire_err(format!("bodyKeys {:?}", body.key), cause))? {
            let subject = format!("bodyKeys {:?}", body.key);
            return Err(wire_err(subject, "a body with surfaces, got a mesh"));
        }
    }
    Ok(())
}
