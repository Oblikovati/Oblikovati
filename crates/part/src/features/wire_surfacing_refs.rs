// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `(FeatureId, ReferenceKey)` and `(SketchIndex, EntityId)` input resolver
//! for Part surfacing features (#4261).

#[path = "wire_surfacing_refs_lookup.rs"]
mod lookup;

pub(in crate::features) use lookup::{
    eval_length_expr, eval_length_expr_or, eval_scalar_expr, eval_scalar_expr_or,
    parse_canonical_points, parse_continuity_str, resolve_sketch_curve_input,
};

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        non_parametric_base::{BrepBodyModel, BsplineCurveModel},
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, MeshFeatureOptions, SurfacingEvalOptions, SurfacingFeatureDefinition,
            SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation, resolve_curve_ref,
            resolve_surface_body_ref,
        },
    },
    features::{wire_helpers::wire_err, wire_surfacing_fill::match_curve_to_patch_edge},
    kernel::body_queries::hex_key,
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge},
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

/// Resolved surface input with its bound `(FeatureId, ReferenceKey)` reference.
pub(super) struct ResolvedSurfaceInput {
    pub(super) patch: NurbsSurfacePatch,
    pub(super) body: Option<BrepBodyModel>,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
}

/// Resolved 3D curve input with its bound `(FeatureId, ReferenceKey)` or sketch reference.
pub(super) struct ResolvedCurveInput {
    pub(super) curve: NurbsCurve3D,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
}

/// Validate, bind IDs, and construct a [`PartFeatureDefinition::Surfacing`] with provenance refs.
pub(super) fn finalize_with_refs(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    finalize_with_curve_recipe(doc, kind, requested, op, input_refs, None)
}

/// Validate, bind IDs, attach an optional [`CurveEditRecipe`], and construct a surfacing feature.
pub(super) fn finalize_with_curve_recipe(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
    curve_recipe: Option<CurveEditRecipe>,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    finalize_surfacing_def(
        doc,
        kind,
        requested,
        op,
        input_refs,
        curve_recipe,
        SurfacingEvalOptions::default(),
    )
}

/// Validate, bind IDs, attach explicit [`MeshFeatureOptions`], and construct a surfacing feature.
pub(super) fn finalize_with_mesh_options(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
    mesh_options: MeshFeatureOptions,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    finalize_surfacing_def(
        doc,
        kind,
        requested,
        op,
        input_refs,
        None,
        SurfacingEvalOptions::from_mesh(Some(mesh_options)),
    )
}

/// Validate, bind IDs, attach [`SurfacingEvalOptions`], and construct a surfacing feature (#4251).
pub(super) fn finalize_with_eval_options(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
    eval_options: SurfacingEvalOptions,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    finalize_surfacing_def(doc, kind, requested, op, input_refs, None, eval_options)
}

fn finalize_surfacing_def(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
    curve_recipe: Option<CurveEditRecipe>,
    eval_options: SurfacingEvalOptions,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let prefix = op.default_feature_prefix();
    let snap = doc.to_eval_snapshot();
    let mut def = SurfacingFeatureDefinition::new_with_eval_options(op, input_refs, eval_options)
        .map_err(|e| wire_err(kind, e))?
        .with_bound_ids(&snap);
    if let Some(recipe) = curve_recipe {
        def = def.with_curve_edit_recipe(recipe);
    }
    let name = next_feature_name(doc, prefix, requested);
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(def))))
}

pub(super) fn next_feature_name(
    doc: &PartDocument,
    prefix: &str,
    requested: Option<String>,
) -> String {
    requested
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{prefix}{}", doc.features().features().len() + 1))
}

/// Collect optional geometry refs into a `Vec<SurfacingGeometryRef>`.
pub(super) fn collect_refs(
    refs: impl IntoIterator<Item = Option<SurfacingGeometryRef>>,
) -> Vec<SurfacingGeometryRef> {
    refs.into_iter().flatten().collect()
}

/// Resolve a surface body/face from the Part document via canonical `(FeatureId, ReferenceKey)`.
pub(super) fn resolve_surface_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let (fid, face_index, resolved_key) =
        lookup::locate_surface_slot(doc, &evaluated, selector, label)?;
    let feat_name = lookup::feature_name(doc, fid, label)?;
    let geom_ref = SurfacingGeometryRef::SurfaceBody {
        feature: feat_name,
        feature_id: Some(fid),
        face_index,
        reference_key: Some(resolved_key),
    };
    build_resolved_surface(doc, geom_ref, label)
}

fn build_resolved_surface(
    doc: &PartDocument,
    geom_ref: SurfacingGeometryRef,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let snap = doc.to_eval_snapshot();
    let (patch, body) =
        resolve_surface_body_ref(&snap, &geom_ref).map_err(|e| wire_err(label, e))?;
    Ok(ResolvedSurfaceInput {
        patch,
        body,
        geom_ref: Some(geom_ref),
    })
}

/// Resolve the latest live surface body in `doc`.
pub(super) fn resolve_latest_surface_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let mut last = resolve_last_n_surfaces(doc, eval, 1, label)?;
    Ok(last.remove(0))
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

/// Resolve a 3D curve from a sketch `(sketchIndex, entityId)` or Part feature `(FeatureId, ReferenceKey)`.
pub(super) fn resolve_curve_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    if let Some(sk_idx) = selector.sketch_index.as_deref().copied() {
        return lookup::resolve_sketch_curve_input(doc, sk_idx, selector.entity_id, label);
    }
    let evaluated = eval.evaluate(doc)?;
    let (fid, edge_index, resolved_key) =
        lookup::locate_curve_slot(doc, &evaluated, selector, label)?;
    let geom_ref = SurfacingGeometryRef::ModelEdge {
        feature: lookup::feature_name(doc, fid, label)?,
        feature_id: Some(fid),
        edge_index,
        reference_key: Some(resolved_key),
    };
    build_resolved_curve(doc, geom_ref, label)
}

fn build_resolved_curve(
    doc: &PartDocument,
    geom_ref: SurfacingGeometryRef,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let snap = doc.to_eval_snapshot();
    let curve = resolve_curve_ref(&snap, &geom_ref).map_err(|e| wire_err(label, e))?;
    Ok(ResolvedCurveInput {
        curve,
        geom_ref: Some(geom_ref),
    })
}

pub(super) fn is_empty_ref(r: &SurfacingEntityRef) -> bool {
    r.feature_id == 0
        && r.reference_key.trim().is_empty()
        && r.body_key.trim().is_empty()
        && r.sketch_index.is_none()
}

pub(super) fn resolve_canonical_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    feature_id: u64,
    reference_key: &str,
    body_key: &str,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let sel = SurfacingEntityRef {
        feature_id,
        reference_key: reference_key.trim().to_owned(),
        body_key: body_key.trim().to_owned(),
        ..Default::default()
    };
    if is_empty_ref(&sel) {
        return Err(wire_err(label, "non-empty featureId/referenceKey/bodyKey"));
    }
    resolve_surface_input(doc, eval, &sel, label)
}

pub(super) fn single_body_refs(geom_ref: Option<SurfacingGeometryRef>) -> SurfacingInputRefs {
    SurfacingInputRefs {
        body_refs: collect_refs([geom_ref]),
        ..Default::default()
    }
}

pub(super) fn parse_vec3_slice(
    raw: Option<&[f64]>,
    label: &str,
) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(v) = raw.filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if v.len() != 3 || v.iter().any(|c| !c.is_finite()) {
        return Err(wire_err(
            label,
            format!("finite 3D vector [x, y, z], got {v:?}"),
        ));
    }
    Ok(Some([v[0], v[1], v[2]]))
}

type NamedFeatureSlot = (FeatureId, String, Option<String>);

/// Locate an existing feature in `doc` by exact name, `#<id>`, or evaluated body hex key.
pub(super) fn locate_named_body_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    query: &str,
    label: &str,
) -> Result<NamedFeatureSlot, DomainError> {
    if let Some((fid, name)) = find_feature_by_name_or_id(doc, query) {
        let key = eval
            .evaluate(doc)
            .ok()
            .and_then(|e| lookup::body_key_for_feature(&e, fid));
        return Ok((fid, name, key));
    }
    find_feature_by_body_key(doc, eval, query)?.ok_or_else(|| {
        wire_err(
            label,
            format!("existing mesh or surface feature named {query:?}"),
        )
    })
}

fn find_feature_by_name_or_id(doc: &PartDocument, query: &str) -> Option<(FeatureId, String)> {
    if let Some(f) = doc
        .features()
        .features()
        .iter()
        .rev()
        .find(|f| f.name() == query)
    {
        return Some((f.id(), f.name().to_owned()));
    }
    let id = query
        .strip_prefix('#')
        .and_then(|s| s.parse::<u64>().ok())?;
    let f = doc.features().get(FeatureId(id)).ok()?;
    Some((f.id(), f.name().to_owned()))
}

fn find_feature_by_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
) -> Result<Option<NamedFeatureSlot>, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let Some(fid) = slot_fid_for_hex_key(&evaluated, key) else {
        return Ok(None);
    };
    let Ok(f) = doc.features().get(fid) else {
        return Ok(None);
    };
    Ok(Some((
        fid,
        f.name().to_owned(),
        Some(key.to_ascii_lowercase()),
    )))
}

fn slot_fid_for_hex_key(evaluated: &crate::eval::EvaluatedPart, key: &str) -> Option<FeatureId> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|(_, s)| {
            s.body_reference_key(scope, guid)
                .is_ok_and(|k| hex_key(k).eq_ignore_ascii_case(key))
        })
        .map(|((fid, _), _)| fid)
}

/// Refine a resolved model edge to its exact evaluated NURBS curve and optional adjacent surface edge.
pub(super) fn resolve_edge_curve_and_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    geom_ref: Option<&SurfacingGeometryRef>,
    fallback: NurbsCurve3D,
    label: &str,
) -> (
    NurbsCurve3D,
    Option<(NurbsSurfacePatch, SurfaceBoundaryEdge)>,
) {
    let Some(SurfacingGeometryRef::ModelEdge {
        feature,
        feature_id: Some(fid),
        reference_key: Some(rk),
        ..
    }) = geom_ref
    else {
        return (fallback, None);
    };
    let curve = extract_evaluated_edge_curve(doc, eval, *fid, rk).unwrap_or(fallback);
    let adjacent = resolve_adjacent_surface_edge(doc, feature, *fid, &curve, label);
    (curve, adjacent)
}

fn extract_evaluated_edge_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
    edge_key: &str,
) -> Option<NurbsCurve3D> {
    let evaluated = eval.evaluate(doc).ok()?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let (_, solid) = evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)?;
    let geom = solid.body_edge_geometry(scope, guid, edge_key, true).ok()?;
    nurbs_from_bspline_curve(geom.curve.bspline.as_ref()?).ok()
}

fn nurbs_from_bspline_curve(bs: &BsplineCurveModel) -> Result<NurbsCurve3D, String> {
    let deg = usize::try_from(bs.degree).map_err(|_| "negative curve degree".to_string())?;
    let pts: Vec<[f64; 3]> = bs.poles.iter().map(|p| [p.x, p.y, p.z]).collect();
    NurbsCurve3D::from_explicit(deg, pts, bs.weights.clone(), bs.knots.clone())
}

fn resolve_adjacent_surface_edge(
    doc: &PartDocument,
    feature: &str,
    fid: FeatureId,
    curve: &NurbsCurve3D,
    label: &str,
) -> Option<(NurbsSurfacePatch, SurfaceBoundaryEdge)> {
    let surf_ref = SurfacingGeometryRef::SurfaceBody {
        feature: feature.to_owned(),
        feature_id: Some(fid),
        face_index: 0,
        reference_key: None,
    };
    let (patch, _) = resolve_surface_body_ref(&doc.to_eval_snapshot(), &surf_ref).ok()?;
    let side = match_curve_to_patch_edge(&patch, curve, label)?;
    Some((patch, side))
}
