// SPDX-License-Identifier: GPL-2.0-only
//! Bind validated blend candidates into `BlendNamedTopology` instances.
use super::*;

pub(super) fn bind_topology(
    cand: &BlendCandidate,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    names: result_names::ResultNames,
    split_body_tag: Option<&str>,
) -> Result<BlendNamedTopology, String> {
    let body = encode_body_key(cand, document, feature, split_body_tag)?;
    let entries = collect_binding_entries(cand, &body, split_body_tag, names.entries);
    let live_keys: Vec<_> = entries.iter().map(|(key, _)| key.clone()).collect();
    let deleted = cand.deleted_inputs(&live_keys, &names.splits)?;
    let (bindings, live) = bind_and_verify(cand, history, document, entries)?;
    let data = build_bound_data(cand, live, deleted, names.splits, body, split_body_tag);
    Ok(BlendNamedTopology {
        data: std::sync::Arc::new(data),
        bindings,
    })
}

fn encode_body_key(
    cand: &BlendCandidate,
    document: DocumentGuid,
    feature: FeatureId,
    split_body_tag: Option<&str>,
) -> Result<Vec<u8>, String> {
    let role = split_body_tag.unwrap_or("body");
    let parents = std::slice::from_ref(&cand.body_parent);
    DerivedReferenceName::new(document, feature.0, 4, role, parents)?.encode()
}

fn collect_binding_entries(
    cand: &BlendCandidate,
    body: &[u8],
    split_body_tag: Option<&str>,
    name_entries: Vec<(Vec<u8>, Shape)>,
) -> Vec<(Vec<u8>, Shape)> {
    let mut entries: Vec<_> = if split_body_tag.is_some() {
        Vec::new()
    } else {
        cand.source_bodies
            .iter()
            .filter(|key| key.as_slice() != body)
            .map(|key| (key.clone(), cand.shape.clone()))
            .collect()
    };
    entries.push((body.to_vec(), cand.shape.clone()));
    entries.extend(name_entries);
    entries
}

fn bind_and_verify(
    cand: &BlendCandidate,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    entries: Vec<(Vec<u8>, Shape)>,
) -> Result<(ExactReferenceBindings<Shape>, Vec<Vec<u8>>), String> {
    let expected = entries.clone();
    let bindings = ExactReferenceBindings::from_entries(document, cand.scope.clone(), entries)?;
    verify_round_trip(&bindings, history, document, &expected)?;
    let live = bindings
        .encoded_keys(history, document)?
        .map(<[u8]>::to_vec)
        .collect();
    Ok((bindings, live))
}

fn build_bound_data(
    cand: &BlendCandidate,
    live: Vec<Vec<u8>>,
    deleted: Vec<Vec<u8>>,
    new_splits: SplitTopologyNames,
    body: Vec<u8>,
    split_body_tag: Option<&str>,
) -> BlendNamedData {
    let mut splits = cand.inherited_splits.clone();
    splits.extend(new_splits);
    let primary = split_body_tag.map_or_else(|| cand.primary_body.clone(), |_| body.clone());
    let mut data = section_body::empty_blend_data(cand.shape.clone(), primary);
    data.resolution = cand.resolution;
    data.achieved_tolerance = cand.achieved_tolerance;
    (data.live, data.deleted, data.splits, data.active_body) = (live, deleted, splits, body);
    apply_cached_properties(cand, &mut data);
    data
}

fn apply_cached_properties(cand: &BlendCandidate, data: &mut BlendNamedData) {
    if let Some(cached) = cand.cached_properties.as_ref() {
        data.cached_properties = Some(cached.properties.clone());
        data.cached_face_volumes = cached.face_volumes.clone();
    }
}
