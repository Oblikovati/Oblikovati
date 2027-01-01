// SPDX-License-Identifier: GPL-2.0-only
//! The side of a surface that an edge selects, for `features.add` of `extend` (#4308).
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId, surfacing_feature::SurfacingGeometryRef},
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{ResolvedSurfaceInput, resolve_canonical_surface},
        wire_surfacing_selected::resolve_latest_surface_input,
    },
    kernel::{NamedSolid, body_queries::hex_key},
    surfacing::{
        primary_surfaces::{NurbsSurfacePatch, coons::COONS_CORNER_TOLERANCE},
        symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};
use oblikovati_api::wire::{
    EDGE_EVAL_POINT,
    featureargs::{Extend, KIND_EXTEND},
};
use oblikovati_foundation::DomainError;

const SIDES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::UMin,
    SurfaceBoundaryEdge::UMax,
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::VMax,
];

/// A surface, its side, and the edge that selected the side.
type ExtendTarget = (
    ResolvedSurfaceInput,
    SurfaceBoundaryEdge,
    Option<SurfacingGeometryRef>,
);

pub(super) fn resolve_extend_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Extend,
) -> Result<ExtendTarget, DomainError> {
    let key = only_edge(args)?;
    let named = parse_side(key).or(key.is_empty().then_some(SurfaceBoundaryEdge::UMax));
    if let Some(side) = named {
        let surface = resolve_latest_surface_input(doc, eval, KIND_EXTEND)?;
        let edge = edge_of_side(doc, eval, &surface, side)?;
        return Ok((surface, side, edge));
    }
    resolve_side(doc, eval, key, "extend.edgeRef")
}

/// The surface and the side of an edge key. The key of a surface means its last U side.
pub(super) fn resolve_side(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
    label: &str,
) -> Result<ExtendTarget, DomainError> {
    if let Ok(surface) = resolve_canonical_surface(doc, eval, 0, key, "", label) {
        let edge = edge_of_side(doc, eval, &surface, SurfaceBoundaryEdge::UMax)?;
        return Ok((surface, SurfaceBoundaryEdge::UMax, edge));
    }
    side_of_edge(doc, eval, key, label)
}

/// Whether the key is a surface with one face, or an edge of such a surface.
pub(super) fn is_on_single_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
) -> Result<bool, DomainError> {
    let part = eval.evaluate(doc)?;
    let (scope, guid) = (part.scope(), part.document_guid());
    for body in part.evaluation().ordered_bodies() {
        let faces = body.face_reference_keys(scope, guid);
        let faces = faces.map_err(|cause| wire_err(key, cause))?;
        let own = body.body_reference_key(scope, guid);
        let own = own.map_err(|cause| wire_err(key, cause))?;
        let is_key = |raw: &[u8]| hex_key(raw).eq_ignore_ascii_case(key);
        let is_part = is_key(own) || faces.iter().any(|face| is_key(face));
        if is_part || edge_number(body, &part, key).is_some() {
            return Ok(faces.len() == 1);
        }
    }
    Ok(false)
}

/// The tool extends one side; a second edge must not disappear without a message.
fn only_edge(args: &Extend) -> Result<&str, DomainError> {
    let listed = args.edge_refs.as_deref().unwrap_or_default().iter();
    let mut keys: Vec<&str> = listed
        .chain([&args.edge_ref])
        .map(|key| key.trim())
        .collect();
    keys.retain(|key| !key.is_empty());
    keys.dedup();
    match keys.as_slice() {
        [] => Ok(""),
        [only] => Ok(only),
        many => Err(wire_err(format!("extend.edgeRefs {many:?}"), "one edge")),
    }
}

pub(super) fn parse_side(name: &str) -> Option<SurfaceBoundaryEdge> {
    let is_same = |side: &SurfaceBoundaryEdge| format!("{side:?}").eq_ignore_ascii_case(name);
    SIDES.into_iter().find(is_same)
}

fn find_edge_owner<'a>(
    part: &'a EvaluatedPart,
    key: &str,
    label: &str,
) -> Result<(FeatureId, &'a NamedSolid, usize), DomainError> {
    part.evaluation()
        .ordered_body_slots()
        .find_map(|((owner, _), solid)| edge_number(solid, part, key).map(|n| (owner, solid, n)))
        .ok_or_else(|| wire_err(format!("{label} {key:?}"), "an existing surface or edge"))
}

fn side_of_edge(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
    label: &str,
) -> Result<ExtendTarget, DomainError> {
    let part = eval.evaluate(doc)?;
    let (owner, solid, edge_index) = find_edge_owner(&part, key, label)?;
    let points = edge_points(solid, &part, key, label)?;
    let faces = solid.incident_face_keys_for_edge(part.scope(), part.document_guid(), key);
    let faces = faces.map_err(|cause| wire_err(format!("{label} {key:?}"), cause))?;
    let edge = edge_reference(doc, owner, edge_index, key)?;
    let found = surface_at_side(doc, eval, &faces, (points, label))?;
    let expected = "an edge on a side of an untrimmed surface";
    let (surface, side) = found.ok_or_else(|| wire_err(format!("{label} {key:?}"), expected))?;
    Ok((surface, side, Some(edge)))
}

/// The side of `patch` that is the edge with this key, or nothing when no body has the edge.
pub(super) fn side_with_edge(
    part: &EvaluatedPart,
    patch: &NurbsSurfacePatch,
    (key, label): (&str, &str),
) -> Result<Option<SurfaceBoundaryEdge>, DomainError> {
    let Ok((_, solid, _)) = find_edge_owner(part, key, label) else {
        return Ok(None);
    };
    let edge = edge_points(solid, part, key, label)?;
    Ok(natural_side(patch, edge))
}

/// The first of the `faces` at an edge that has the edge as a side. The body can have other
/// surfaces, thus only these faces tell the surface (#4405).
fn surface_at_side(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    faces: &[String],
    (edge, label): ([[f64; 3]; 3], &str),
) -> Result<Option<(ResolvedSurfaceInput, SurfaceBoundaryEdge)>, DomainError> {
    for face in faces {
        let surface = resolve_canonical_surface(doc, eval, 0, face, "", label)?;
        if let Some(side) = natural_side(&surface.patch, edge) {
            return Ok(Some((surface, side)));
        }
    }
    Ok(None)
}

/// The edge of a named side, so that a panel can show it; a trimmed surface can have none.
fn edge_of_side(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    surface: &ResolvedSurfaceInput,
    side: SurfaceBoundaryEdge,
) -> Result<Option<SurfacingGeometryRef>, DomainError> {
    let part = eval.evaluate(doc)?;
    let owner = surface
        .geom_ref
        .as_ref()
        .and_then(SurfacingGeometryRef::bound_feature_id);
    let Some(((owner, _), solid)) = part
        .evaluation()
        .ordered_body_slots()
        .find(|((id, _), _)| Some(*id) == owner)
    else {
        return Ok(None);
    };
    matching_side_edge(doc, &part, solid, owner, &surface.patch, side)
}

fn matching_side_edge(
    doc: &PartDocument,
    part: &EvaluatedPart,
    solid: &NamedSolid,
    owner: FeatureId,
    patch: &NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
) -> Result<Option<SurfacingGeometryRef>, DomainError> {
    let keys = solid
        .edge_reference_keys(part.scope(), part.document_guid())
        .map_err(|cause| wire_err(KIND_EXTEND, cause))?;
    for (index, raw) in keys.iter().enumerate() {
        let key = hex_key(raw);
        if natural_side(patch, edge_points(solid, part, &key, KIND_EXTEND)?) == Some(side) {
            return edge_reference(doc, owner, index, &key).map(Some);
        }
    }
    Ok(None)
}

fn edge_reference(
    doc: &PartDocument,
    owner: FeatureId,
    edge_index: usize,
    key: &str,
) -> Result<SurfacingGeometryRef, DomainError> {
    let feature = doc.features().get(owner);
    let feature = feature.map_err(|cause| wire_err(KIND_EXTEND, cause))?;
    Ok(SurfacingGeometryRef::ModelEdge {
        feature: feature.name().to_owned(),
        feature_id: Some(owner),
        edge_index,
        reference_key: Some(key.to_owned()),
    })
}

fn edge_number(solid: &NamedSolid, part: &EvaluatedPart, key: &str) -> Option<usize> {
    let keys = solid
        .edge_reference_keys(part.scope(), part.document_guid())
        .ok()?;
    keys.iter()
        .position(|raw| hex_key(raw).eq_ignore_ascii_case(key))
}

fn eval_edge_points_at(
    solid: &NamedSolid,
    part: &EvaluatedPart,
    key: &str,
    label: &str,
    params: &[f64],
) -> Result<crate::kernel::BodyEdgeEvaluateOutput, DomainError> {
    solid
        .body_edge_evaluate(
            part.scope(),
            part.document_guid(),
            key,
            EDGE_EVAL_POINT,
            params,
        )
        .map_err(|cause| wire_err(format!("{label} {key:?}"), cause))
}

/// The start, middle, and end of an edge.
fn edge_points(
    solid: &NamedSolid,
    part: &EvaluatedPart,
    key: &str,
    label: &str,
) -> Result<[[f64; 3]; 3], DomainError> {
    let [start, end] = eval_edge_points_at(solid, part, key, label, &[])?.param_range;
    let params = [start, 0.5 * (start + end), end];
    let points = eval_edge_points_at(solid, part, key, label, &params)?
        .points
        .unwrap_or_default();
    match points.as_slice() {
        [a, b, c, d, e, f, g, h, i] => Ok([[*a, *b, *c], [*d, *e, *f], [*g, *h, *i]]),
        other => Err(wire_err(
            format!("extend.edgeRef points {other:?}"),
            "9 coordinates",
        )),
    }
}

/// The side with the ends of the edge. A closed surface has two such sides, so the middle decides.
fn natural_side(patch: &NurbsSurfacePatch, edge: [[f64; 3]; 3]) -> Option<SurfaceBoundaryEdge> {
    let distance = |a: [f64; 3], b: [f64; 3]| vec3::norm(vec3::sub(a, b));
    let ends_apart = |side: &[[f64; 3]; 3]| {
        let same = distance(side[0], edge[0]).max(distance(side[2], edge[2]));
        let turned = distance(side[0], edge[2]).max(distance(side[2], edge[0]));
        same.min(turned)
    };
    let sides = SIDES.map(|side| (side, side_points(patch, side)));
    let matching = sides
        .iter()
        .filter(|(_, points)| ends_apart(points) <= COONS_CORNER_TOLERANCE);
    let nearest = matching
        .min_by(|(_, a), (_, b)| distance(a[1], edge[1]).total_cmp(&distance(b[1], edge[1])));
    nearest.map(|(side, _)| *side)
}

fn side_points(patch: &NurbsSurfacePatch, side: SurfaceBoundaryEdge) -> [[f64; 3]; 3] {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    [0.0, 0.5, 1.0].map(|part| {
        let (u, v) = (u0 + part * (u1 - u0), v0 + part * (v1 - v0));
        match side {
            SurfaceBoundaryEdge::UMin => patch.eval(u0, v),
            SurfaceBoundaryEdge::UMax => patch.eval(u1, v),
            SurfaceBoundaryEdge::VMin => patch.eval(u, v0),
            SurfaceBoundaryEdge::VMax => patch.eval(u, v1),
        }
    })
}
