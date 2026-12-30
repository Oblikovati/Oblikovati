// SPDX-License-Identifier: GPL-2.0-only
//! Persistent face `reference_key` resolution for `SurfacingGeometryRef::SurfaceBody`,
//! matching `NamedSolid` semantic provenance before any legacy `face_index` fallback (#4251).

use crate::feature::{
    FeatureId, non_parametric_base::BrepBodyModel, sketch_prism::SketchPrismDefinition,
};
use crate::identity::{DocumentGuid, ReferenceEnvelope, SemanticReferenceName};
use crate::kernel::body_queries::decode_hex_key;
use crate::prism_name::{SketchPrismReferenceRole, sketch_prism_output_reference_name};

const BASE_TAGS_SOLID: &[&str] = &["base-solid", "base-surface"];
const BASE_TAGS_SURFACE: &[&str] = &["base-surface", "base-solid"];

/// Resolve a face index in `body` by persistent `reference_key` first, falling back to
/// `face_index` only when `reference_key` is `None` (legacy recipes) or is a body key (`kind == 4`).
pub(crate) fn resolve_body_face_index(
    body: &BrepBodyModel,
    name: &str,
    face_index: usize,
    reference_key: Option<&str>,
    owners: (FeatureId, FeatureId),
) -> Result<usize, String> {
    let Some(key) = reference_key else {
        return Ok(face_index);
    };
    let tags = if body.solid {
        BASE_TAGS_SOLID
    } else {
        BASE_TAGS_SURFACE
    };
    if let Some(idx) = match_associative_face_key(body, key) {
        return Ok(idx);
    }
    resolve_semantic_face_index(body.faces.len(), tags, name, face_index, key, owners)
}

/// Validate an optional `reference_key` against a single-face surfacing patch. An additional body
/// of a feature has its own `tag` in its keys.
pub(crate) fn validate_single_patch_ref_key(
    (name, tag): (&str, Option<&str>),
    reference_key: Option<&str>,
    owners: (FeatureId, FeatureId),
) -> Result<(), String> {
    let Some(key) = reference_key else {
        return Ok(());
    };
    if key == "face:0" {
        return Ok(());
    }
    let own = tag.map(|tag| [tag]);
    let tags = own.as_ref().map_or(BASE_TAGS_SURFACE, |tag| &tag[..]);
    resolve_semantic_face_index(1, tags, name, 0, key, owners).map(|_| ())
}

/// Resolve a face index for a tagged multi-face body (e.g. `Freeform` or `NonParametricBase`).
pub(crate) fn resolve_tagged_face_index(
    face_count: usize,
    tags: &[&str],
    name: &str,
    face_index: usize,
    reference_key: Option<&str>,
    owner: FeatureId,
) -> Result<usize, String> {
    let Some(key) = reference_key else {
        return Ok(face_index);
    };
    resolve_semantic_face_index(face_count, tags, name, face_index, key, (owner, owner))
}

/// Resolve a face index on a `SketchPrism` feature by persistent semantic face key first.
pub(crate) fn resolve_prism_face_index(
    def: &SketchPrismDefinition,
    name: &str,
    face_index: usize,
    reference_key: Option<&str>,
    owner: FeatureId,
) -> Result<usize, String> {
    let Some(key) = reference_key else {
        return Ok(face_index);
    };
    let (bytes, kind, doc_guid) = decode_semantic_key(key, name)?;
    if kind == 4 {
        return Ok(face_index);
    }
    match_prism_role_index(def, doc_guid, owner, &bytes).ok_or_else(|| {
        format!("referenced prism {name:?}: face reference_key {key:?} not found on body")
    })
}

fn match_prism_role_index(
    def: &SketchPrismDefinition,
    doc: DocumentGuid,
    owner: FeatureId,
    want: &[u8],
) -> Option<usize> {
    let (sk, outer) = (def.sketch(), &def.selection().outer);
    let hit = |r| prism_role_matches(doc, owner, sk, r, want);
    if let Some(i) = outer
        .iter()
        .position(|dc| hit(SketchPrismReferenceRole::Side(dc.curve.0)))
    {
        return Some(i);
    }
    if hit(SketchPrismReferenceRole::StartCap) {
        return Some(outer.len());
    }
    hit(SketchPrismReferenceRole::EndCap).then_some(outer.len() + 1)
}

fn prism_role_matches(
    doc: DocumentGuid,
    owner: FeatureId,
    sketch: crate::document_sketch::DocumentSketchId,
    role: SketchPrismReferenceRole,
    want: &[u8],
) -> bool {
    sketch_prism_output_reference_name(doc, owner, sketch, 0, role)
        .is_ok_and(|encoded| encoded == want)
}

fn match_associative_face_key(body: &BrepBodyModel, key: &str) -> Option<usize> {
    let id = key.strip_prefix("face:")?.parse::<i32>().ok()?;
    if id == 0 {
        return None;
    }
    body.faces.iter().position(|f| f.associative_id == id)
}

fn resolve_semantic_face_index(
    face_count: usize,
    tags: &[&str],
    name: &str,
    face_index: usize,
    key: &str,
    owners: (FeatureId, FeatureId),
) -> Result<usize, String> {
    let (bytes, kind, doc_guid) = decode_semantic_key(key, name)?;
    if kind == 4 {
        return Ok(face_index);
    }
    if kind != 1 {
        return Err(format!(
            "referenced feature {name:?}: reference_key {key:?} kind {kind}, expected face/body"
        ));
    }
    match_semantic_face(face_count, tags, doc_guid, owners, &bytes)
        .ok_or_else(|| format!("referenced feature {name:?}: face key {key:?} not found"))
}

fn decode_semantic_key(key: &str, name: &str) -> Result<(Vec<u8>, u32, DocumentGuid), String> {
    let bytes = decode_hex_key(key)
        .map_err(|e| format!("referenced feature {name:?}: invalid reference_key {key:?}: {e}"))?;
    let kind = ReferenceEnvelope::decode(&bytes)
        .map_err(|e| format!("referenced feature {name:?}: malformed reference_key {key:?}: {e}"))?
        .kind;
    let doc = SemanticReferenceName::decode(&bytes)
        .map_err(|e| {
            format!("referenced feature {name:?}: non-semantic reference_key {key:?}: {e}")
        })?
        .document();
    Ok((bytes, kind, doc))
}

fn match_semantic_face(
    face_count: usize,
    tags: &[&str],
    doc: DocumentGuid,
    (latest_id, root_id): (FeatureId, FeatureId),
    want: &[u8],
) -> Option<usize> {
    let owner_ids = if latest_id == root_id {
        vec![latest_id]
    } else {
        vec![latest_id, root_id]
    };
    for fid in owner_ids {
        if let Some(idx) = match_owner_tags(face_count, tags, doc, fid, want) {
            return Some(idx);
        }
    }
    None
}

fn match_owner_tags(
    face_count: usize,
    tags: &[&str],
    doc: DocumentGuid,
    fid: FeatureId,
    want: &[u8],
) -> Option<usize> {
    for &tag in tags {
        if let Some(idx) = (0..face_count).find(|&i| {
            SemanticReferenceName::new(doc, fid.0, 1, tag, "face", &[(i + 1) as u64])
                .and_then(|s| s.encode())
                .is_ok_and(|encoded| encoded == want)
        }) {
            return Some(idx);
        }
    }
    None
}
