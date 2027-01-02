// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Chamfer.
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        chamfer::ChamferDefinition,
        chamfer_options::{
            ChamferDrivenDimension, ChamferMode, ChamferOptions, ChamferPartialSpec,
        },
        part::PartFeatureDefinition,
    },
    features::{
        feature_args::{contract_args, positive_length, require_choice, require_unused},
        selection::{
            BodySelection, EdgeSource, edge_selection, face_at, find_body_by_key,
            tangent_propagation,
        },
        wire_helpers::{
            dto::decode_wire_ref, json_name, json_opt_angle_rad, json_opt_length_cm, wire_err,
        },
    },
    tolerances::PLANARITY_SEW_TOL,
    vec3::{norm, sub},
};
use oblikovati_api::wire::featureargs::{self, Chamfer, GeomFaceSel};
use oblikovati_foundation::{DomainError, LENGTH_TOLERANCE_CM};
use serde_json::Value;

/// A corner has a setback when this number of chamfers meets there.
const CORNER_EDGES: usize = 3;

/// Make a Chamfer from its contract arguments.
///
/// `referenceFaceGeom` selects the reference face by its geometry (#4237).
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Chamfer = contract_args(v, featureargs::KIND_CHAMFER)?;
    require_choice(v, "concaveStrategy", "outward", "chamfer")?;
    let distance = positive_length(doc, v, "distance", "chamfer")?;
    let part = eval.evaluate(doc)?;
    let picked = chamfer_edges(&part, &args, v)?;
    let options = chamfer_options(doc, &part, v, &args, &picked)?;
    let def = ChamferDefinition::with_options(picked.body, picked.keys, distance, options)
        .map_err(|cause| wire_err("chamfer", cause))?;
    Ok((
        json_name(v, "Chamfer"),
        PartFeatureDefinition::Chamfer(Box::new(def)),
    ))
}

fn chamfer_edges(
    part: &EvaluatedPart,
    args: &Chamfer,
    v: &Value,
) -> Result<BodySelection, DomainError> {
    let mut own = v.clone();
    if is_on(v, "edgeChainSecond") {
        own["tangentPropagation"] = false.into();
    }
    let source = EdgeSource {
        refs: args.edge_refs.as_deref(),
        geometry: args.edges_geom.as_deref(),
        args: &own,
    };
    edge_selection(part, &source, "chamfer")
}

fn is_on(v: &Value, key: &str) -> bool {
    v[key].as_bool().unwrap_or(false)
}

/// The kernel closes a corner of three chamfers with a flat face, which is the setback. Without
/// such a corner the two choices make the same body (#4432).
fn refuse_sharp_corner(part: &EvaluatedPart, edges: &[Vec<u8>]) -> Result<(), DomainError> {
    let mut ends: Vec<[f64; 3]> = Vec::new();
    for edge in edges {
        let (_, path) = part.edge_path(edge)?;
        ends.extend(path.first().into_iter().chain(path.last()));
    }
    let meets = |at: &[f64; 3]| {
        let near = ends
            .iter()
            .filter(|end| norm(sub(**end, *at)) <= PLANARITY_SEW_TOL);
        near.count() >= CORNER_EDGES
    };
    match ends.iter().find(|end| meets(end)) {
        None => Ok(()),
        Some(at) => Err(wire_err(
            format!("chamfer setbackSecond true at the corner {at:?}"),
            "Setback; a corner of three chamfers without a setback is not available",
        )),
    }
}

fn chamfer_options(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    args: &Chamfer,
    picked: &BodySelection,
) -> Result<ChamferOptions, DomainError> {
    let mut options = mode_options(doc, part, v, args)?;
    options.automatic_edge_chain = tangent_propagation(v, "chamfer")?;
    options.edge_chain_second = is_on(v, "edgeChainSecond");
    options.setback_second = is_on(v, "setbackSecond");
    if options.setback_second {
        refuse_sharp_corner(part, &picked.keys)?;
    }
    options.partial = partial_span(doc, part, v, picked)?;
    Ok(options)
}

fn mode_options(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    args: &Chamfer,
) -> Result<ChamferOptions, DomainError> {
    let mode = chamfer_mode(&args.chamfer_type)?;
    let mut options = ChamferOptions {
        mode,
        ..Default::default()
    };
    let ctx = format!("chamfer {:?}:", args.chamfer_type);
    require_unused(v, unused_mode_keys(mode), &ctx)?;
    if mode == ChamferMode::EqualDistance {
        return Ok(options);
    }
    fill_asymmetric_mode(doc, v, mode, &mut options)?;
    options.reference_face = reference_face(part, v, args)?;
    Ok(options)
}

fn fill_asymmetric_mode(
    doc: &PartDocument,
    v: &Value,
    mode: ChamferMode,
    options: &mut ChamferOptions,
) -> Result<(), DomainError> {
    match mode {
        ChamferMode::TwoDistances => {
            options.distance2 = Some(positive_length(doc, v, "distance2", "chamfer")?);
        }
        ChamferMode::DistanceAndAngle => options.angle_deg = chamfer_angle(doc, v)?,
        ChamferMode::EqualDistance => {}
    }
    Ok(())
}

fn unused_mode_keys(mode: ChamferMode) -> &'static [&'static str] {
    match mode {
        ChamferMode::EqualDistance => &["distance2", "angle", "referenceFace", "referenceFaceGeom"],
        ChamferMode::TwoDistances => &["angle"],
        ChamferMode::DistanceAndAngle => &["distance2"],
    }
}

/// The spellings with a hyphen are older than the contract (#4237).
fn chamfer_mode(text: &str) -> Result<ChamferMode, DomainError> {
    match text.trim() {
        "" | "distance" | "equal-distance" => Ok(ChamferMode::EqualDistance),
        "distanceAndAngle" | "distance-angle" => Ok(ChamferMode::DistanceAndAngle),
        "twoDistances" | "two-distance" => Ok(ChamferMode::TwoDistances),
        other => Err(wire_err(
            format!("chamfer chamferType {other:?}"),
            "distance, distanceAndAngle, or twoDistances",
        )),
    }
}

fn chamfer_angle(doc: &PartDocument, v: &Value) -> Result<f64, DomainError> {
    let radians = json_opt_angle_rad(doc, v, "angle")?;
    let degrees = radians.map(f64::to_degrees);
    let usable = degrees.filter(|angle| *angle > 0.0 && *angle < 90.0);
    usable.ok_or_else(|| {
        let subject = format!("chamfer angle {}", v["angle"]);
        wire_err(subject, "more than 0 deg and less than 90 deg")
    })
}

fn reference_face(
    part: &EvaluatedPart,
    v: &Value,
    args: &Chamfer,
) -> Result<Option<Vec<u8>>, DomainError> {
    if !args.reference_face.trim().is_empty() {
        return decode_wire_ref(&args.reference_face, "referenceFace").map(Some);
    }
    let key = "referenceFaceGeom";
    let Some(raw) = v.get(key).filter(|raw| !raw.is_null()) else {
        return Ok(None);
    };
    let selector: GeomFaceSel = contract_args(raw, key)?;
    face_at(part, &selector, "chamfer referenceFaceGeom").map(Some)
}

/// Read the part of the edge that gets the bevel; no `partialLength` means all of it.
fn partial_span(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    picked: &BodySelection,
) -> Result<Option<ChamferPartialSpec>, DomainError> {
    let start = json_opt_length_cm(doc, v, "partialStart")?.unwrap_or(0.0);
    if json_opt_length_cm(doc, v, "partialLength")?.is_none() {
        let unused = ["partialStart", "partialDriven"];
        require_unused(v, &unused, "chamfer without partialLength:")?;
        return Ok(None);
    }
    let length = positive_length(doc, v, "partialLength", "chamfer")?
        .resolve(doc.parameters())
        .map_err(|cause| wire_err("chamfer partialLength", cause))?;
    let edge = sole_edge_length(part, picked)?;
    build_partial_spec(edge, start, length, partial_driven(v)?).map(Some)
}

fn partial_driven(v: &Value) -> Result<ChamferDrivenDimension, DomainError> {
    match v["partialDriven"].as_str().unwrap_or_default().trim() {
        "" | "toEnd" => Ok(ChamferDrivenDimension::ToEnd),
        "toStart" => Ok(ChamferDrivenDimension::ToStart),
        "chamfer" => Ok(ChamferDrivenDimension::Chamfer),
        other => Err(wire_err(
            format!("chamfer partialDriven {other:?}"),
            "toStart, chamfer, or toEnd",
        )),
    }
}

fn build_partial_spec(
    edge: f64,
    start: f64,
    length: f64,
    driven: ChamferDrivenDimension,
) -> Result<ChamferPartialSpec, DomainError> {
    let rest = without_rounding(edge - start - length);
    let start = without_rounding(start);
    if start < 0.0 || rest < 0.0 {
        let subject = format!("chamfer partialStart {start} cm and partialLength {length} cm");
        return Err(wire_err(subject, format!("a span of the {edge} cm edge")));
    }
    Ok(ChamferPartialSpec {
        edge_length_cm: edge,
        to_start_cm: start,
        chamfer_length_cm: length,
        to_end_cm: rest,
        driven,
    })
}

/// A span that ends at the end of the edge has a rest of zero, not of a rounding error.
fn without_rounding(rest: f64) -> f64 {
    match rest.abs() <= LENGTH_TOLERANCE_CM {
        true => 0.0,
        false => rest,
    }
}

fn sole_edge_length(part: &EvaluatedPart, picked: &BodySelection) -> Result<f64, DomainError> {
    let [edge] = picked.keys.as_slice() else {
        let subject = format!("chamfer partialLength with {} edges", picked.keys.len());
        return Err(wire_err(subject, "one edge"));
    };
    let body = find_body_by_key(part, &picked.body, "chamfer")?;
    let length = body.edge_length(part.scope(), part.document_guid(), edge);
    length.map_err(|cause| wire_err("chamfer partialLength", cause))
}
