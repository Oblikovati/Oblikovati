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
            collect_refs, eval_length_expr, finalize_with_refs, next_feature_name,
            parse_vec3_slice, single_body_refs,
        },
        wire_surfacing_ruled_sketch::ruled_from_sketch,
        wire_surfacing_side::{is_on_single_face, resolve_side},
    },
    kernel::body_queries::hex_key,
    surfacing::fillets_blends::{FlangeDirection, FlangeSpec},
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
    let spec = ruled_spec(doc, &args)?;
    match args.edge_refs.as_deref().unwrap_or_default() {
        [] => ruled_from_sketch(doc, (p, &args), &spec),
        [only] => ruled_from_edge(doc, eval, only, &spec),
        many => ruled_from_edges(doc, eval, many, &spec),
    }
}

fn ruled_spec(doc: &PartDocument, args: &RuledSurface) -> Result<RuledSpec, DomainError> {
    let distance = eval_length_expr(doc, &args.distance, "ruledSurface.distance")?;
    if distance <= 0.0 {
        let subject = format!("ruledSurface.distance {:?}", args.distance);
        return Err(wire_err(subject, "positive finite distance"));
    }
    Ok(RuledSpec {
        ruling: ruling(args)?,
        distance,
        draft_deg: draft_degrees(doc, &args.draft_angle)?,
        flip: args.flip,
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
    let kind = args.type_.trim().to_ascii_lowercase();
    let mode = args.flange_mode.trim().to_ascii_lowercase();
    if !["", "none", "draft", "normal", "tangent"].contains(&mode.as_str()) {
        let subject = format!("ruledSurface.flangeMode {:?}", args.flange_mode);
        return Err(wire_err(subject, "none, draft, normal, or tangent"));
    }
    match (kind.as_str(), pull.or(along)) {
        ("" | "sweep", Some(direction)) => Ok(Ruling::Along(direction)),
        ("sweep", None) => Err(wire_err(
            "ruledSurface.direction",
            "a direction for the type sweep",
        )),
        ("" | "normal" | "tangent", None) if mode == "tangent" => Ok(Ruling::Tangent),
        ("tangent", None) => Ok(Ruling::Tangent),
        ("" | "normal", None) => Ok(Ruling::Normal),
        ("normal" | "tangent", Some(direction)) => {
            let subject = format!("ruledSurface.direction {direction:?} with the type {kind}");
            Err(wire_err(subject, "no direction, or the type sweep"))
        }
        _ => {
            let subject = format!("ruledSurface.type {:?}", args.type_);
            Err(wire_err(subject, "normal, tangent, or sweep"))
        }
    }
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
        spec: Box::new(FlangeSpec {
            base_surface: base.patch,
            edge: to_edge_side(side),
            direction: match spec.ruling {
                Ruling::Normal => FlangeDirection::SurfaceNormal,
                Ruling::Tangent => FlangeDirection::SurfaceTangent,
                Ruling::Along(direction) => FlangeDirection::PullDirection(direction),
            },
            draft_angle_deg: spec.draft_deg,
            length: spec.distance,
            crown: 0.0,
            flip: spec.flip,
        }),
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([edge]),
        ..single_body_refs(base.geom_ref)
    };
    finalize_with_refs(doc, KIND_RULED_SURFACE, None, op, refs)
}

fn ruled_from_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    keys: &[String],
    spec: &RuledSpec,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let edges = keys
        .iter()
        .map(|key| decode_wire_ref(key, "ruledSurface.edgeRefs"));
    let recipe = RuledSurfaceRecipe {
        version: 1,
        target_body: body_with_edges(doc, eval, keys)?,
        edges: edges.collect::<Result<_, _>>()?,
        ruled_type: match spec.ruling {
            Ruling::Normal => RuledSurfaceType::Normal,
            Ruling::Tangent => RuledSurfaceType::Tangent,
            Ruling::Along(_) => RuledSurfaceType::Sweep,
        },
        distance: spec.distance,
        angle_deg: spec.draft_deg,
        flip: spec.flip,
        automatic_edge_chain: false,
        vector: match spec.ruling {
            Ruling::Along(direction) => Some(RuledSurfaceVector::Direction(direction)),
            _ => None,
        },
    };
    let def = RuledSurfaceDefinition::from_recipe(recipe);
    let def = def.map_err(|cause| wire_err(KIND_RULED_SURFACE, cause))?;
    let name = next_feature_name(doc, "RuledSurface", None);
    Ok((name, PartFeatureDefinition::RuledSurface(Box::new(def))))
}

fn body_with_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    keys: &[String],
) -> Result<Vec<u8>, DomainError> {
    let part = eval.evaluate(doc)?;
    let (scope, guid) = (part.scope(), part.document_guid());
    for body in part.evaluation().ordered_bodies() {
        let own = body.edge_reference_keys(scope, guid);
        let own = own.map_err(|cause| wire_err(KIND_RULED_SURFACE, cause))?;
        let own: Vec<String> = own.iter().map(|key| hex_key(key)).collect();
        let has = |key: &String| own.iter().any(|own| own.eq_ignore_ascii_case(key));
        if keys.iter().all(has) {
            let key = body.body_reference_key(scope, guid);
            return key
                .map(|key| key.to_vec())
                .map_err(|cause| wire_err(KIND_RULED_SURFACE, cause));
        }
    }
    Err(wire_err(
        format!("ruledSurface.edgeRefs {keys:?}"),
        "existing edges of one body",
    ))
}
