// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Fillet.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        fillet::FilletDefinition,
        fillet_options::{
            FilletAdvancedOptions, FilletContinuity, FilletEdgeSet, FilletMode, FilletOptions,
            FilletVariablePoint,
        },
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{contract_args, positive_length, require_choice, require_unused},
        selection::{BodySelection, EdgeSource, edge_selection, tangent_propagation},
        wire_helpers::{json_name, wire_err},
    },
};
use oblikovati_api::wire::featureargs::{self, Fillet};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The edges of a fillet, the first radius, and the radii that change along or between edges.
pub(super) struct FilletShape {
    pub(super) picked: BodySelection,
    pub(super) radius: DatumLength,
    pub(super) options: FilletOptions,
}

/// Make a Fillet from its contract arguments.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Fillet = contract_args(v, featureargs::KIND_FILLET)?;
    check_fillet_options(v)?;
    let shape = build_fillet_shape(doc, eval, v, &args)?;
    let BodySelection { body, keys } = shape.picked;
    let def = FilletDefinition::new_with_options(body, keys, shape.radius, shape.options)
        .map_err(|cause| wire_err("fillet", cause))?;
    Ok((
        json_name(v, "Fillet"),
        PartFeatureDefinition::Fillet(Box::new(def)),
    ))
}

fn build_fillet_shape(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &Fillet,
) -> Result<FilletShape, DomainError> {
    let (continuity, conic_rho) = cross_section(v)?;
    let mut shape = select_fillet_mode(doc, eval, v, args)?;
    shape.options.continuity = continuity;
    shape.options.conic_rho = conic_rho;
    apply_advanced_flags(v, &mut shape.options);
    super::face_fillet::apply_wire_setback(doc, v, shape.radius, &mut shape.options)?;
    Ok(shape)
}

fn apply_advanced_flags(v: &Value, options: &mut FilletOptions) {
    if let Some(smooth) = v.get("smoothRadiusTransition").and_then(Value::as_bool) {
        options.smooth_radius_transition = smooth;
    }
    if let Some(roll) = v.get("rollAlongSharpEdges").and_then(Value::as_bool) {
        options.advanced.roll_along_sharp_edges = roll;
    }
    if let Some(ball) = v.get("rollingBallWherePossible").and_then(Value::as_bool) {
        options.advanced.rolling_ball_where_possible = ball;
    }
    if let Some(preserve) = v.get("preserveAllFeatures").and_then(Value::as_bool) {
        options.advanced.preserve_all_features = preserve;
    }
}

fn select_fillet_mode(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &Fillet,
) -> Result<FilletShape, DomainError> {
    if super::face_fillet::has_face_fillet(args) {
        return super::face_fillet::face_fillet_shape(doc, eval, v, args);
    }
    require_unused(v, &["width"], "fillet without faceRefsA/faceRefsB:")?;
    match args.edge_sets.as_deref().unwrap_or_default() {
        [] => one_radius(doc, eval, v, args),
        sets => radius_per_set(doc, eval, v, sets.len()),
    }
}

fn check_fillet_options(v: &Value) -> Result<(), DomainError> {
    require_choice(v, "cornerType", "miter", "fillet")?;
    require_choice(v, "concaveStrategy", "outward", "fillet")
}

fn cross_section(v: &Value) -> Result<(FilletContinuity, Option<f64>), DomainError> {
    let raw = v["crossSection"].as_str().unwrap_or_default().trim();
    match raw {
        "" | "arc" => {
            require_unused(v, &["rho"], "fillet")?;
            Ok((FilletContinuity::Tangent, None))
        }
        "g2" => {
            require_unused(v, &["rho"], "fillet")?;
            Ok((FilletContinuity::SmoothG2, None))
        }
        "conic" => Ok((FilletContinuity::Tangent, Some(conic_rho(v)?))),
        other => Err(wire_err(
            format!("fillet crossSection {other:?}"),
            "arc, conic, or g2",
        )),
    }
}

fn conic_rho(v: &Value) -> Result<f64, DomainError> {
    let raw = &v["rho"];
    if raw.is_null() {
        return Ok(0.5);
    }
    let rho = raw
        .as_f64()
        .filter(|r| r.is_finite() && *r > 0.0 && *r < 1.0);
    rho.ok_or_else(|| wire_err(format!("fillet rho {raw}"), "a number between 0 and 1"))
}

fn one_radius(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &Fillet,
) -> Result<FilletShape, DomainError> {
    let radius = positive_length(doc, v, "radius", "fillet")?;
    let source = EdgeSource {
        refs: args.edge_refs.as_deref(),
        geometry: args.edges_geom.as_deref(),
        args: v,
    };
    let picked = edge_selection(&eval.evaluate(doc)?, &source, "fillet")?;
    Ok(FilletShape {
        picked,
        radius,
        options: chain_options(tangent_propagation(v, "fillet")?),
    })
}

/// The recipe has all edges of the chain; the flag tells what the user asked for.
pub(super) fn chain_options(automatic_edge_chain: bool) -> FilletOptions {
    let advanced = FilletAdvancedOptions {
        automatic_edge_chain,
        ..FilletAdvancedOptions::default()
    };
    FilletOptions {
        advanced,
        ..FilletOptions::default()
    }
}

/// The edge-set form replaces the flat form (#323).
fn radius_per_set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    count: usize,
) -> Result<FilletShape, DomainError> {
    let flat = ["edgeRefs", "edgesGeom", "radius", "faceRefs", "facesGeom"];
    require_unused(v, &flat, "fillet with edgeSets:")?;
    let sets = &v["edgeSets"];
    let is_variable = |set: &Value| set["radius"].as_str().is_none_or(str::is_empty);
    if count == 1 && is_variable(&sets[0]) {
        return variable_radius(doc, eval, &sets[0]);
    }
    let chain = tangent_propagation(v, "fillet")?;
    let mut read = Vec::with_capacity(count);
    for index in 0..count {
        read.push(constant_set(doc, eval, &sets[index], (index, chain))?);
    }
    joined_sets(read, chain)
}

fn constant_set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    set: &Value,
    (index, chain): (usize, bool),
) -> Result<(BodySelection, DatumLength), DomainError> {
    let subject = format!("fillet edgeSets[{index}]");
    let variable = ["startRadius", "endRadius", "radiusPoints"];
    require_unused(set, &variable, &subject)?;
    let radius = positive_length(doc, set, "radius", &subject)?;
    let picked = set_edges(doc, eval, set, &subject, chain)?;
    Ok((picked, radius))
}

fn set_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    set: &Value,
    subject: &str,
    tangent: bool,
) -> Result<BodySelection, DomainError> {
    let refs: Option<Vec<String>> = serde_json::from_value(set["edgeRefs"].clone())
        .map_err(|cause| wire_err(format!("{subject} edgeRefs"), cause))?;
    let source = EdgeSource {
        refs: refs.as_deref(),
        geometry: None,
        args: &json!({ "tangentPropagation": tangent }),
    };
    edge_selection(&eval.evaluate(doc)?, &source, subject)
}

fn joined_sets(
    sets: Vec<(BodySelection, DatumLength)>,
    chain: bool,
) -> Result<FilletShape, DomainError> {
    let mut picked = BodySelection {
        body: sets[0].0.body.clone(),
        keys: Vec::new(),
    };
    let mut edge_sets = Vec::with_capacity(sets.len());
    for (set, r) in sets {
        append_edge_set(&mut picked, &mut edge_sets, set, r)?;
    }
    let mut options = chain_options(chain);
    options.edge_sets = edge_sets;
    Ok(FilletShape {
        picked,
        radius: options.edge_sets[0].radius,
        options,
    })
}

fn append_edge_set(
    picked: &mut BodySelection,
    edge_sets: &mut Vec<FilletEdgeSet>,
    set: BodySelection,
    radius: DatumLength,
) -> Result<(), DomainError> {
    let repeated = set.keys.iter().any(|key| picked.keys.contains(key));
    if set.body != picked.body || repeated {
        return Err(wire_err(
            "fillet edgeSets",
            "different edges of one body in each set",
        ));
    }
    picked.keys.extend(set.keys.iter().cloned());
    edge_sets.push(FilletEdgeSet {
        edges: set.keys,
        radius,
    });
    Ok(())
}

/// A radius that changes along one edge, with optional values between the ends (#695).
fn variable_radius(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    set: &Value,
) -> Result<FilletShape, DomainError> {
    let subject = "fillet edgeSets[0]";
    let picked = set_edges(doc, eval, set, subject, false)?;
    if picked.keys.len() != 1 {
        let msg = format!("{subject} with {} edges", picked.keys.len());
        return Err(wire_err(msg, "exactly one edge for a radius that changes"));
    }
    let pts = variable_radius_points(doc, set, subject)?;
    Ok(build_variable_fillet_shape(picked, pts))
}

fn build_variable_fillet_shape(
    picked: BodySelection,
    variable_points: Vec<FilletVariablePoint>,
) -> FilletShape {
    let radius = variable_points[0].radius;
    let options = FilletOptions {
        mode: FilletMode::Variable,
        variable_points,
        ..Default::default()
    };
    FilletShape {
        picked,
        radius,
        options,
    }
}

fn variable_radius_points(
    doc: &PartDocument,
    set: &Value,
    subject: &str,
) -> Result<Vec<FilletVariablePoint>, DomainError> {
    let mut points = vec![(0.0, positive_length(doc, set, "startRadius", subject)?)];
    points.extend(middle_radii(doc, set)?);
    points.push((1.0, positive_length(doc, set, "endRadius", subject)?));
    Ok(points
        .into_iter()
        .map(|(position, radius)| FilletVariablePoint { position, radius })
        .collect())
}

fn middle_radii(doc: &PartDocument, set: &Value) -> Result<Vec<(f64, DatumLength)>, DomainError> {
    let mut before = 0.0;
    let mut radii = Vec::new();
    let points = set["radiusPoints"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    for (index, point) in points.iter().enumerate() {
        let subject = format!("fillet radiusPoints[{index}]");
        let t = point["t"].as_f64().unwrap_or(f64::NAN);
        if !(t > before && t < 1.0) {
            let expected = format!("a number between {before} and 1");
            return Err(wire_err(format!("{subject} t {}", point["t"]), expected));
        }
        radii.push((t, positive_length(doc, point, "radius", &subject)?));
        before = t;
    }
    Ok(radii)
}
