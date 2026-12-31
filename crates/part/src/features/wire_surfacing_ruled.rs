// SPDX-License-Identifier: GPL-2.0-only
//! `features.add` of `ruledSurface` (#4251, #4308).
//!
//! One edge on a side of a spline surface makes an exact flange. Other edges use the ruled surface
//! feature of the kernel. A sketch profile makes a wall; the host also reads `curve`, a
//! `SurfacingEntityRef` for one curve of a sketch.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        ruled_surface::{
            RuledSurfaceDefinition, RuledSurfaceRecipe, RuledSurfaceType, RuledSurfaceVector,
        },
        surfacing_feature::{SurfacingInputRefs, SurfacingOperation, to_edge_side},
    },
    features::{
        feature_args::refuse_unused,
        wire_helpers::{dto::decode_wire_ref, wire_err},
        wire_surfacing_refs::{
            collect_refs, eval_length_expr, finalize_with_refs, parse_vec3_slice,
            resolve_canonical_surface, single_body_refs,
        },
        wire_surfacing_ruled_sketch::ruled_from_sketch,
        wire_surfacing_side::{is_on_single_face, resolve_side},
    },
    kernel::body_queries::hex_key,
    surfacing::{
        fillets_blends::{FlangeDirection, FlangeSpec, SurfaceEdgeSide},
        iso_curve::IsoCurve,
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::featureargs::{KIND_RULED_SURFACE, RuledSurface};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::Value;

/// The direction of the straight lines of the surface.
#[derive(Clone, Copy)]
pub(super) enum Ruling {
    Normal,
    Tangent,
    Along([f64; 3]),
}

pub(super) struct RuledSpec {
    pub(super) ruling: Ruling,
    pub(super) distance: f64,
    pub(super) draft_deg: f64,
    pub(super) flip: bool,
    pub(super) automatic_edge_chain: bool,
}

/// Parse `features.add` for canonical `ruledSurface`.
pub(crate) fn wire_add_ruled_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: RuledSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_RULED_SURFACE, e))?;
    refuse_unused(
        KIND_RULED_SURFACE,
        &[("filletRadius", !args.fillet_radius.trim().is_empty())],
    )?;
    let spec = ruled_spec(doc, &args, p)?;
    match args.edge_refs.as_deref().unwrap_or_default() {
        [] => ruled_from_sketch(doc, (p, &args), &spec),
        keys => ruled_from_keys(doc, eval, keys, &spec),
    }
}

fn ruled_from_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    keys: &[String],
    spec: &RuledSpec,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if let Some(curve) = iso_source(keys)? {
        return ruled_from_iso(doc, eval, &curve, spec);
    }
    match keys {
        [only] => ruled_from_edge(doc, eval, only, spec),
        many => ruled_from_edges(doc, eval, many, spec),
    }
}

fn ruled_spec(
    doc: &PartDocument,
    args: &RuledSurface,
    raw: &Value,
) -> Result<RuledSpec, DomainError> {
    let distance = eval_length_expr(doc, &args.distance, "ruledSurface.distance")?;
    if !distance.is_finite() || distance == 0.0 {
        let subject = format!("ruledSurface.distance {:?}", args.distance);
        return Err(wire_err(subject, "a finite distance that is not zero"));
    }
    // A recipe holds a length and a side: a negative distance is the length on the other side.
    let flip = args.flip != (distance < 0.0);
    Ok(RuledSpec {
        ruling: ruling(args)?,
        distance: distance.abs(),
        draft_deg: draft_degrees(doc, &args.draft_angle)?,
        flip,
        automatic_edge_chain: raw["automaticEdgeChain"].as_bool().unwrap_or(false),
    })
}

/// A number without a unit is in degrees.
fn draft_degrees(doc: &PartDocument, text: &str) -> Result<f64, DomainError> {
    if text.trim().is_empty() {
        return Ok(0.0);
    }
    let subject = format!("ruledSurface.draftAngle {text:?}");
    let angle = doc.parameters().evaluate_expression(text);
    let angle = angle.map_err(|cause| wire_err(&subject, cause))?;
    match angle.dimension {
        Dimension::Angle => Ok(angle.value.to_degrees()),
        Dimension::Unitless => Ok(angle.value),
        _ => Err(wire_err(subject, "an angle")),
    }
}

fn ruling(args: &RuledSurface) -> Result<Ruling, DomainError> {
    let pull = parse_vec3_slice(args.pull_direction.as_deref(), "ruledSurface.pullDirection")?;
    let along = parse_vec3_slice(args.direction.as_deref(), "ruledSurface.direction")?;
    let mode = args.flange_mode.trim().to_ascii_lowercase();
    if !["", "none", "draft", "normal", "tangent"].contains(&mode.as_str()) {
        return Err(wire_err(
            format!("ruledSurface.flangeMode {:?}", args.flange_mode),
            "none, draft, normal, or tangent",
        ));
    }
    resolve_ruling_kind(&args.type_, &mode, pull.or(along))
}

fn resolve_ruling_kind(
    raw_type: &str,
    mode: &str,
    dir: Option<[f64; 3]>,
) -> Result<Ruling, DomainError> {
    let kind = raw_type.trim().to_ascii_lowercase();
    match (kind.as_str(), dir) {
        ("" | "sweep", Some(direction)) => Ok(Ruling::Along(direction)),
        ("sweep", None) => Err(wire_err("ruledSurface.direction", "a direction for sweep")),
        ("" | "normal" | "tangent", None) if mode == "tangent" => Ok(Ruling::Tangent),
        ("tangent", None) => Ok(Ruling::Tangent),
        ("" | "normal", None) => Ok(Ruling::Normal),
        ("normal" | "tangent", Some(d)) => Err(ruling_unexpected_dir(&kind, d)),
        _ => Err(ruling_invalid_type(raw_type)),
    }
}

fn ruling_invalid_type(raw_type: &str) -> DomainError {
    wire_err(
        format!("ruledSurface.type {raw_type:?}"),
        "normal, tangent, or sweep",
    )
}

fn ruling_unexpected_dir(kind: &str, d: [f64; 3]) -> DomainError {
    let subj = format!("ruledSurface.direction {d:?} with the type {kind}");
    wire_err(subj, "no direction, or the type sweep")
}

fn ruled_from_edge(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
    spec: &RuledSpec,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if !is_on_single_face(doc, eval, key)? {
        return ruled_from_edges(doc, eval, &[key.to_owned()], spec);
    }
    let (base, side, edge) = resolve_side(doc, eval, key, "ruledSurface.edgeRefs")?;
    let op = SurfacingOperation::Flange {
        spec: Box::new(build_flange_spec(base.patch, to_edge_side(side), spec)),
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([edge]),
        ..single_body_refs(base.geom_ref)
    };
    finalize_with_refs(doc, KIND_RULED_SURFACE, op, refs)
}

/// The isoparametric curve of `edgeRefs`. It makes a flange alone, because the other edges can be
/// on another surface.
fn iso_source(keys: &[String]) -> Result<Option<IsoCurve>, DomainError> {
    let mut curves = keys.iter().filter_map(|key| IsoCurve::parse(key));
    let Some(first) = curves.next() else {
        return Ok(None);
    };
    if keys.len() > 1 {
        let subject = format!("ruledSurface.edgeRefs {keys:?}");
        return Err(wire_err(subject, "one isoparametric curve, or only edges"));
    }
    let first = first.map_err(|cause| wire_err("ruledSurface.edgeRefs", cause))?;
    Ok(Some(first))
}

fn ruled_from_iso(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    curve: &IsoCurve,
    spec: &RuledSpec,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let label = format!("ruledSurface.edgeRefs {curve}");
    let base = resolve_canonical_surface(doc, eval, 0, &curve.face, "", &label)?;
    if base.is_trimmed() {
        return Err(wire_err(label, "a curve of a surface without trims"));
    }
    let flange = FlangeSpec {
        iso_at: Some(curve.at),
        ..build_flange_spec(base.patch, end_side(curve), spec)
    };
    let op = SurfacingOperation::Flange {
        spec: Box::new(flange),
    };
    finalize_with_refs(doc, KIND_RULED_SURFACE, op, single_body_refs(base.geom_ref))
}

/// The side that the surface has at the curve when the surface ends there.
fn end_side(curve: &IsoCurve) -> SurfaceEdgeSide {
    match curve.constant_v {
        true => SurfaceEdgeSide::VMax,
        false => SurfaceEdgeSide::UMax,
    }
}

fn build_flange_spec(
    base_surface: NurbsSurfacePatch,
    edge: SurfaceEdgeSide,
    spec: &RuledSpec,
) -> FlangeSpec {
    FlangeSpec {
        base_surface,
        edge,
        direction: ruling_flange_direction(spec.ruling),
        draft_angle_deg: spec.draft_deg,
        length: spec.distance,
        crown: 0.0,
        flip: spec.flip,
        iso_at: None,
    }
}

fn ruling_flange_direction(ruling: Ruling) -> FlangeDirection {
    match ruling {
        Ruling::Normal => FlangeDirection::SurfaceNormal,
        Ruling::Tangent => FlangeDirection::SurfaceTangent,
        Ruling::Along(direction) => FlangeDirection::PullDirection(direction),
    }
}

fn ruled_from_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    keys: &[String],
    spec: &RuledSpec,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let edges = keys
        .iter()
        .map(|key| decode_wire_ref(key, "ruledSurface.edgeRefs"))
        .collect::<Result<_, _>>()?;
    let target_body = body_with_edges(doc, eval, keys)?;
    let recipe = build_ruled_surface_recipe(target_body, edges, spec);
    let def = RuledSurfaceDefinition::from_recipe(recipe)
        .map_err(|cause| wire_err(KIND_RULED_SURFACE, cause))?;
    Ok((
        "RuledSurface".to_owned(),
        PartFeatureDefinition::RuledSurface(Box::new(def)),
    ))
}

fn ruling_type_and_vector(ruling: Ruling) -> (RuledSurfaceType, Option<RuledSurfaceVector>) {
    match ruling {
        Ruling::Normal => (RuledSurfaceType::Normal, None),
        Ruling::Tangent => (RuledSurfaceType::Tangent, None),
        Ruling::Along(d) => (
            RuledSurfaceType::Sweep,
            Some(RuledSurfaceVector::Direction(d)),
        ),
    }
}

fn build_ruled_surface_recipe(
    target_body: Vec<u8>,
    edges: Vec<Vec<u8>>,
    spec: &RuledSpec,
) -> RuledSurfaceRecipe {
    let (ruled_type, vector) = ruling_type_and_vector(spec.ruling);
    RuledSurfaceRecipe {
        version: 1,
        target_body,
        edges,
        ruled_type,
        distance: spec.distance,
        angle_deg: spec.draft_deg,
        flip: spec.flip,
        automatic_edge_chain: spec.automatic_edge_chain,
        vector,
    }
}

fn body_owns_all_edges(
    body: &crate::kernel::NamedSolid,
    part: &crate::eval::EvaluatedPart,
    keys: &[String],
) -> Result<bool, DomainError> {
    let own = body
        .edge_reference_keys(part.scope(), part.document_guid())
        .map_err(|c| wire_err(KIND_RULED_SURFACE, c))?;
    let own_hex: Vec<String> = own.iter().map(|k| hex_key(k)).collect();
    Ok(keys
        .iter()
        .all(|k| own_hex.iter().any(|o| o.eq_ignore_ascii_case(k))))
}

fn body_with_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    keys: &[String],
) -> Result<Vec<u8>, DomainError> {
    let part = eval.evaluate(doc)?;
    for body in part.evaluation().ordered_bodies() {
        if body_owns_all_edges(body, &part, keys)? {
            return body
                .body_reference_key(part.scope(), part.document_guid())
                .map(<[u8]>::to_vec)
                .map_err(|c| wire_err(KIND_RULED_SURFACE, c));
        }
    }
    Err(wire_err(
        format!("ruledSurface.edgeRefs {keys:?}"),
        "existing edges of one body",
    ))
}

#[cfg(test)]
#[path = "wire_surfacing_ruled_iso_tests.rs"]
mod iso_tests;
