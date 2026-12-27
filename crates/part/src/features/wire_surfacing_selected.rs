// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces that a surfacing tool uses: the selected ones, or the newest ones (#4308).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::FeatureId,
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, resolve_canonical_surface, resolve_surface_input,
        },
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

/// Resolve the latest live surface body in `doc`.
pub(super) fn resolve_latest_surface_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let mut last = resolve_last_n_surfaces(doc, eval, 1, label)?;
    Ok(last.remove(0))
}

fn parse_unique_surface_keys(
    keys: &serde_json::Value,
    count: usize,
    label: &str,
) -> Result<Vec<String>, DomainError> {
    let subject = format!("{label} surfaceKeys {keys}");
    let keys: Vec<String> =
        serde_json::from_value(keys.clone()).map_err(|cause| wire_err(&subject, cause))?;
    let is_repeated = (1..keys.len()).any(|index| keys[..index].contains(&keys[index]));
    if keys.len() != count || is_repeated {
        return Err(wire_err(subject, format!("{count} different surfaces")));
    }
    Ok(keys)
}

/// The surfaces that `surfaceKeys` selects, or the newest `count` surfaces of the part.
///
/// The contract has no selection for these kinds, so the key is an addition of this host.
pub(super) fn selected_surfaces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &serde_json::Value,
    count: usize,
    label: &str,
) -> Result<Vec<ResolvedSurfaceInput>, DomainError> {
    let Some(keys) = args.get("surfaceKeys").filter(|keys| !keys.is_null()) else {
        return resolve_last_n_surfaces(doc, eval, count, label);
    };
    parse_unique_surface_keys(keys, count, label)?
        .iter()
        .map(|key| resolve_canonical_surface(doc, eval, 0, key, "", label))
        .collect()
}

/// Resolve the last `count` live surface bodies in `doc` (oldest-to-newest among those `count`).
pub(super) fn resolve_last_n_surfaces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    count: usize,
    label: &str,
) -> Result<Vec<ResolvedSurfaceInput>, DomainError> {
    let selectors = collect_last_surface_selectors(doc, eval, count, label)?;
    selectors
        .iter()
        .map(|sel| resolve_surface_input(doc, eval, sel, label))
        .collect()
}

fn collect_last_surface_selectors(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    count: usize,
    label: &str,
) -> Result<Vec<SurfacingEntityRef>, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let slots = collect_surface_slots(&evaluated);
    if slots.len() < count {
        let msg = format!(
            "at least {count} existing surface bodies, found {}",
            slots.len()
        );
        return Err(wire_err(label, msg));
    }
    Ok(slots[slots.len() - count..].to_vec())
}

fn collect_surface_slots(evaluated: &crate::eval::EvaluatedPart) -> Vec<SurfacingEntityRef> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    evaluated
        .evaluation()
        .ordered_body_slots()
        .filter_map(|((fid, _), s)| surface_selector_from_slot(fid, s, scope, guid))
        .collect()
}

fn surface_selector_from_slot(
    fid: FeatureId,
    solid: &crate::kernel::NamedSolid,
    scope: &oblikovati_foundation::EvaluationScope,
    guid: oblikovati_foundation::DocumentGuid,
) -> Option<SurfacingEntityRef> {
    let raw = solid.body_reference_key(scope, guid).ok()?;
    let topo = solid.topology_summary(scope, guid, raw).ok()?;
    if topo.faces == 0 {
        return None;
    }
    let key = hex_key(raw);
    Some(SurfacingEntityRef {
        feature_id: fid.0,
        reference_key: key.clone(),
        body_key: key,
        ..Default::default()
    })
}
