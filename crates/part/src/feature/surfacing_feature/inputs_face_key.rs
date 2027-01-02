// SPDX-License-Identifier: GPL-2.0-only
//! Persistent face `reference_key` resolution for `SurfacingGeometryRef::SurfaceBody`,
//! matching `NamedSolid` semantic provenance before any legacy `face_index` fallback (#4251).

use super::{LiveInputs, SurfacingGeometryRef, form_names::FORM_TAG};
use crate::feature::{
    FeatureId, non_parametric_base::BrepBodyModel, sketch_prism::SketchPrismDefinition,
};
use crate::identity::{DocumentGuid, ReferenceEnvelope, SemanticReferenceName};
use crate::kernel::{
    BlendNamedTopology,
    body_queries::decode_hex_key,
    transient_brep::{FaceOrder, build_model_definition_shape},
};
use crate::prism_name::{SketchPrismReferenceRole, sketch_prism_output_reference_name};

/// How a reference selects a face of its body. The number is the one in the definition.
#[derive(Debug, PartialEq)]
pub(super) enum FacePlace {
    Number(usize),
    Key(String),
}

impl FacePlace {
    /// Whether two references to one body can select the same face. A key that has no number and a
    /// number do not tell, thus they can be the same.
    pub(super) fn may_be_same(
        one: &SurfacingGeometryRef,
        other: &SurfacingGeometryRef,
        order: &FaceOrder,
    ) -> bool {
        match (Self::of(one, order), Self::of(other, order)) {
            (Some(Self::Number(one)), Some(Self::Number(other))) => one == other,
            (Some(Self::Key(one)), Some(Self::Key(other))) => one == other,
            _ => true,
        }
    }

    fn of(reference: &SurfacingGeometryRef, order: &FaceOrder) -> Option<Self> {
        match reference.face_selection()? {
            (index, Some(key)) => Self::of_key(key, index, order),
            (index, None) => Some(Self::Number(index)),
        }
    }

    /// The key of a body leaves the selection to the number.
    fn of_key(key: &str, face_index: usize, order: &FaceOrder) -> Option<Self> {
        let bytes = decode_hex_key(key).ok()?;
        if ReferenceEnvelope::decode(&bytes).ok()?.kind != FACE_KIND {
            return Some(Self::Number(face_index));
        }
        match base_face_place(&bytes) {
            Some(place) => order.number_at(place).map(Self::Number),
            None => Some(Self::Key(key.to_ascii_lowercase())),
        }
    }
}

/// The place, from 0, of a face that has its name from its place in the evaluated body.
pub(super) fn base_face_place(key: &[u8]) -> Option<usize> {
    let payload = ReferenceEnvelope::decode(key).ok()?.payload;
    let (_, number) = payload.split_last_chunk::<8>()?;
    let number = u64::from_le_bytes(*number);
    let document = SemanticReferenceName::decode(key).ok()?.document();
    let producer = FeatureId(ReferenceEnvelope::decode(key).ok()?.context);
    let index = usize::try_from(number.checked_sub(1)?).ok()?;
    let is_name = |tag: &str| base_face_key(document, producer, tag, index).as_deref() == Some(key);
    BASE_TAGS.iter().any(|tag| is_name(tag)).then_some(index)
}

/// The feature that made the entity with this key.
pub(crate) fn producer_of_key(key: &str) -> Option<FeatureId> {
    let bytes = decode_hex_key(key).ok()?;
    let envelope = ReferenceEnvelope::decode(&bytes).ok()?;
    Some(FeatureId(envelope.context))
}

fn base_face_key(
    document: DocumentGuid,
    producer: FeatureId,
    tag: &str,
    index: usize,
) -> Option<Vec<u8>> {
    let number = index as u64 + 1;
    let name = SemanticReferenceName::new(document, producer.0, FACE_KIND, tag, "face", &[number]);
    name.ok()?.encode().ok()
}

/// The keys that the face at the place `index` of an evaluated body can have.
pub(super) fn base_face_keys(
    document: DocumentGuid,
    producer: FeatureId,
    index: usize,
) -> impl Iterator<Item = Vec<u8>> {
    let tags = BASE_TAGS.iter();
    tags.filter_map(move |tag| base_face_key(document, producer, tag, index))
}

/// The kind of a face in a reference envelope.
pub(super) const FACE_KIND: u32 = 1;
const BASE_TAGS: &[&str] = &["base-surface", "base-solid", FORM_TAG];

/// Resolve a face index in the definition `body` by persistent `reference_key` first, falling back to
/// `face_index` only when `reference_key` is `None` (legacy recipes) or is a body key (`kind == 4`).
/// The key has the place of the face in the evaluated body, which `live` gives in the definition.
pub(crate) fn resolve_body_face_index(
    live: &LiveInputs,
    body: &BrepBodyModel,
    (name, owners): (&str, (FeatureId, FeatureId)),
    (face_index, reference_key): (usize, Option<&str>),
) -> Result<usize, String> {
    let Some(key) = reference_key else {
        return Ok(face_index);
    };
    if let Some(idx) = match_associative_face_key(body, key) {
        return Ok(idx);
    }
    let found = resolve_semantic_face(body.faces.len(), BASE_TAGS, name, key, owners)?;
    let Some((made_by, place)) = found else {
        return Ok(face_index);
    };
    let order = face_order_of(live, made_by, body)?;
    let missing = || format!("referenced feature {name:?}: face key {key:?} has no face {place}");
    order.number_at(place).ok_or_else(missing)
}

/// The order of the faces in the body that `made_by` made from the definition `body`. Inputs without
/// an evaluated body give it from a new shape.
pub(super) fn face_order_of(
    live: &LiveInputs,
    made_by: FeatureId,
    body: &BrepBodyModel,
) -> Result<FaceOrder, String> {
    match live.face_order(made_by) {
        Some(order) => Ok(order.clone()),
        None if body.faces.len() < 2 => Ok(FaceOrder::default()),
        None => build_model_definition_shape(body).map(|built| built.face_order),
    }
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
    let tags = own.as_ref().map_or(BASE_TAGS, |tag| &tag[..]);
    resolve_semantic_face(1, tags, name, key, owners).map(|_| ())
}

/// Resolve a face index for a body that came from the evaluated faces (e.g. `RuledSurface`), which has
/// their order.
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
    let found = resolve_semantic_face(face_count, tags, name, key, (owner, owner))?;
    Ok(found.map_or(face_index, |(_, place)| place))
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
    if def.is_surface() {
        return match_sheet_face_index(def, (doc, owner), want);
    }
    let is_side = |curve| hit(SketchPrismReferenceRole::Side(curve));
    if let Some(i) = outer.iter().position(|dc| is_side(dc.curve.0)) {
        return Some(i);
    }
    if hit(SketchPrismReferenceRole::StartCap) {
        return Some(outer.len());
    }
    hit(SketchPrismReferenceRole::EndCap).then_some(outer.len() + 1)
}

/// An extruded surface has its own names, and it has no caps.
fn match_sheet_face_index(
    def: &SketchPrismDefinition,
    (doc, owner): (DocumentGuid, FeatureId),
    want: &[u8],
) -> Option<usize> {
    let sketch = def.sketch().0;
    let key = |curve| BlendNamedTopology::profile_sheet_face_key(doc, owner, sketch, curve);
    let is_wanted = |curve| key(curve).is_ok_and(|key| key == want);
    let mut curves = def.selection().outer.iter();
    curves.position(|directed| is_wanted(directed.curve.0))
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

/// The feature that gave the key, and the place of the face in its evaluated body. No result for the
/// key of a complete body.
fn resolve_semantic_face(
    face_count: usize,
    tags: &[&str],
    name: &str,
    key: &str,
    owners: (FeatureId, FeatureId),
) -> Result<Option<(FeatureId, usize)>, String> {
    let (bytes, kind, doc_guid) = decode_semantic_key(key, name)?;
    if kind == 4 {
        return Ok(None);
    }
    if kind != FACE_KIND {
        return Err(format!(
            "referenced feature {name:?}: reference_key {key:?} kind {kind}, expected face/body"
        ));
    }
    match_semantic_face(face_count, tags, doc_guid, owners, &bytes)
        .map(Some)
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
) -> Option<(FeatureId, usize)> {
    let owner_ids = if latest_id == root_id {
        vec![latest_id]
    } else {
        vec![latest_id, root_id]
    };
    let in_owner = |fid| Some((fid, match_owner_tags(face_count, tags, doc, fid, want)?));
    owner_ids.into_iter().find_map(in_owner)
}

fn match_owner_tags(
    face_count: usize,
    tags: &[&str],
    doc: DocumentGuid,
    fid: FeatureId,
    want: &[u8],
) -> Option<usize> {
    for &tag in tags {
        let is_wanted =
            |&index: &usize| base_face_key(doc, fid, tag, index).as_deref() == Some(want);
        if let Some(idx) = (0..face_count).find(is_wanted) {
            return Some(idx);
        }
    }
    None
}
