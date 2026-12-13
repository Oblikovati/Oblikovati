// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Extrude` (alias `"E"`, shortcut `"Shift+E"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{
            PrismBoolean, SketchPrismDefinition, SketchPrismDirection, SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            dto::{deserialize_dto, eval_angle_expr_rad, eval_length_expr_cm},
            first_scalar_f64, json_name, resolve_body_key, scalar, scalar_f64_at, wire_err,
        },
    },
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET, featureargs,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add an Extrude feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit an Extrude feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect an Extrude feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "profiles",
        label: "Profiles",
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Toggle {
        id: "multi_profile",
        label: "Multi-Profile Solid",
        default_checked: false,
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "extent",
        label: "Extent",
        options: &["Distance", "ThroughAll", "ToNext", "ToFace", "Symmetric"],
        default_selected: "Distance",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper Angle",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["Join", "Cut", "Intersect", "NewBody"],
        default_selected: "Join",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "apply_next",
        label: "Apply & Continue",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "input",
        title: "Input Geometry",
        collapsed: false,
        fields: INPUT_FIELDS,
    },
    SectionBlueprint {
        id: "behavior",
        title: "Behavior",
        collapsed: false,
        fields: BEHAVIOR_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Extrude",
        label: "Extrude",
        tab: "3D Model",
        category: "Create",
        alias: "E",
        primary_word: "EXTRUDE",
        aliases: &["EXT"],
        syntax: "EXTRUDE (profile) <distance> [Join|Cut|Intersect|NewBody]",
        prompt: "Select profile and enter extrusion distance",
        options: &["Join", "Cut", "Intersect", "NewBody", "Symmetric"],
        default_chord: Some("Shift+E"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args = decode_extrude_dto(v)?;
    let (sk, sel) = resolve_extrude_profile(doc, &args)?;
    let taper = eval_angle_expr_rad(doc, &args.taper, "taper", 0.0)?;
    let dist = extrude_datum_length(doc, &args.distance)?;
    let prism = build_base_prism(sk, sel, dist, taper)?;
    let configured = configure_prism(doc, eval, sk, prism, &args, v)?;
    Ok((
        json_name(v, "Extrusion"),
        PartFeatureDefinition::SketchPrism(Box::new(configured)),
    ))
}

fn decode_extrude_dto(v: &Value) -> Result<featureargs::Extrude, DomainError> {
    let mut normalized = v.clone();
    if let Some(obj) = normalized.as_object_mut() {
        apply_extrude_compat_aliases(obj);
    }
    deserialize_dto(&normalized, featureargs::KIND_EXTRUDE)
}

fn apply_extrude_compat_aliases(obj: &mut serde_json::Map<String, Value>) {
    if !obj.contains_key("sketchIndex")
        && let Some(sk) = obj.get("sketch").cloned()
    {
        obj.insert("sketchIndex".into(), sk);
    }
    if let Some(n) = obj.get("distance").and_then(Value::as_f64) {
        obj.insert("distance".into(), Value::String(format!("{n} cm")));
    }
    if !obj.contains_key("taper")
        && let Some(raw) = obj.get("taperDeg").cloned()
    {
        let mapped = raw
            .as_f64()
            .map_or(raw, |deg| Value::String(format!("{deg} deg")));
        obj.insert("taper".into(), mapped);
    }
}

fn resolve_extrude_profile(
    doc: &PartDocument,
    args: &featureargs::Extrude,
) -> Result<(DocumentSketchId, SketchPrismSelection), DomainError> {
    let raw_sk = u64::try_from(args.sketch_index)
        .ok()
        .filter(|&id| id > 0)
        .ok_or_else(|| wire_err("sketchIndex", "positive sketch id"))?;
    let idx = usize::try_from(args.profile_index)
        .map_err(|_| wire_err("profileIndex", "non-negative profile index"))?;
    let sk = DocumentSketchId(raw_sk);
    let regions = doc.discover_sketch_profiles(sk, crate::eval::default_part_policy())?;
    let region = regions
        .get(idx)
        .ok_or_else(|| wire_err("profileIndex", "valid discovered sketch profile"))?;
    Ok((sk, region.selection()))
}

fn extrude_datum_length(doc: &PartDocument, raw: &str) -> Result<DatumLength, DomainError> {
    let trimmed = raw.trim();
    if !trimmed.is_empty()
        && let Some(pid) = doc.parameters().find(trimmed)
    {
        return Ok(DatumLength::Parameter(pid));
    }
    let cm = eval_length_expr_cm(doc, trimmed, "distance", 1.0)?;
    Ok(DatumLength::Constant(cm))
}

fn configure_prism(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sk: DocumentSketchId,
    prism: SketchPrismDefinition,
    args: &featureargs::Extrude,
    raw: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    let is_wrapped = doc
        .sketches()
        .get(sk)
        .is_ok_and(|placed| placed.is_wrapped_cylinder());
    if is_wrapped {
        return configure_wrapped_prism(prism, args);
    }
    configure_planar_prism(doc, eval, prism, args, raw)
}

fn build_base_prism(
    sk: DocumentSketchId,
    sel: SketchPrismSelection,
    dist: DatumLength,
    taper: f64,
) -> Result<SketchPrismDefinition, DomainError> {
    let mut prism = SketchPrismDefinition::new(
        sk,
        sel,
        [DatumLength::Constant(0.0), DatumLength::Constant(0.0), dist],
    )
    .map_err(|e| wire_err("extrude", e))?;
    if taper != 0.0 {
        let angle = DatumAngle::constant(taper).map_err(|e| wire_err("extrude taper", e))?;
        prism = prism
            .with_taper(Some(angle))
            .map_err(|e| wire_err("extrude taper", e))?;
    }
    Ok(prism)
}

fn configure_wrapped_prism(
    mut prism: SketchPrismDefinition,
    args: &featureargs::Extrude,
) -> Result<SketchPrismDefinition, DomainError> {
    if parse_wrapped_flipped(args)? {
        prism = prism
            .with_direction(SketchPrismDirection::Negative)
            .map_err(|e| wire_err("wrapped extrude direction", e))?;
    }
    Ok(prism)
}

fn parse_wrapped_flipped(args: &featureargs::Extrude) -> Result<bool, DomainError> {
    let dir = args.direction.trim().to_ascii_lowercase();
    let op = args.operation.trim().to_ascii_lowercase();
    match (dir.as_str(), op.as_str()) {
        ("" | "positive", "" | "new" | "join" | "newbody" | "new_body" | "boss") => Ok(false),
        ("negative" | "flipped", "" | "cut" | "pocket") | ("", "cut" | "pocket") => Ok(true),
        _ => Err(wire_err(
            format!("wrapped cylinder direction {dir:?} operation {op:?}"),
            "positive/join for boss or negative/flipped/cut for pocket",
        )),
    }
}

fn configure_planar_prism(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    mut prism: SketchPrismDefinition,
    args: &featureargs::Extrude,
    raw: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    if let Some(dir) = parse_planar_direction(args)? {
        prism = prism
            .with_direction(dir)
            .map_err(|e| wire_err("extrude direction", e))?;
    }
    apply_planar_boolean(doc, eval, prism, args, raw)
}

fn apply_planar_boolean(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    prism: SketchPrismDefinition,
    args: &featureargs::Extrude,
    raw: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    let Some((op, key)) = resolve_planar_boolean_target(doc, eval, args, raw)? else {
        return Ok(prism);
    };
    prism
        .with_boolean_target(op, key)
        .map_err(|e| wire_err("extrude boolean", e))
}

fn resolve_planar_boolean_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &featureargs::Extrude,
    raw: &Value,
) -> Result<Option<(PrismBoolean, Vec<u8>)>, DomainError> {
    if let Some(op) = parse_planar_boolean(args)? {
        return resolve_explicit_body_key(doc, eval, raw).map(|key| Some((op, key)));
    }
    let Some(op) = parse_panel_boolean_choice(raw)? else {
        return Ok(None);
    };
    Ok(resolve_panel_boolean_target(doc, eval, raw, op)?.map(|key| (op, key)))
}

fn parse_panel_boolean_choice(raw: &Value) -> Result<Option<PrismBoolean>, DomainError> {
    let Some(choice) = raw.get("boolean").and_then(Value::as_str) else {
        return Ok(None);
    };
    parse_boolean_name(choice)
}

fn resolve_panel_boolean_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &Value,
    op: PrismBoolean,
) -> Result<Option<Vec<u8>>, DomainError> {
    if has_explicit_body_target(raw) || op != PrismBoolean::Join {
        return resolve_explicit_body_key(doc, eval, raw).map(Some);
    }
    let evaluated = eval.evaluate(doc)?;
    let bodies = evaluated.evaluation().ordered_bodies();
    let Some(solid) = bodies.filter(|body| !body.is_surface()).last() else {
        return Ok(None);
    };
    solid
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(|key| Some(key.to_vec()))
        .map_err(|err| wire_err("extrude boolean", err))
}

fn has_explicit_body_target(raw: &Value) -> bool {
    raw.get("bodyKey").is_some_and(|v| !v.is_null())
        || raw.get("bodyFeature").is_some_and(|v| !v.is_null())
}

fn resolve_explicit_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &Value,
) -> Result<Vec<u8>, DomainError> {
    validate_explicit_body_fields(raw)?;
    resolve_body_key(doc, eval, raw)
}

fn validate_explicit_body_fields(raw: &Value) -> Result<(), DomainError> {
    if let Some(val) = raw
        .get("bodyKey")
        .filter(|v| !v.is_null() && !v.is_string())
    {
        let msg = format!("got {val}; expected base64 string");
        return Err(wire_err("bodyKey", msg));
    }
    if let Some(val) = raw
        .get("bodyFeature")
        .filter(|v| !v.is_null() && v.as_u64().is_none())
    {
        let msg = format!("got {val}; expected non-negative integer feature id");
        return Err(wire_err("bodyFeature", msg));
    }
    Ok(())
}

fn parse_planar_direction(
    args: &featureargs::Extrude,
) -> Result<Option<SketchPrismDirection>, DomainError> {
    match args.direction.trim().to_ascii_lowercase().as_str() {
        "" => Ok(None),
        "positive" => Ok(Some(SketchPrismDirection::Positive)),
        "negative" | "flipped" => Ok(Some(SketchPrismDirection::Negative)),
        "symmetric" => Ok(Some(SketchPrismDirection::Symmetric)),
        other => Err(wire_err(
            format!("extrude direction {other:?}"),
            "positive, negative, flipped, or symmetric",
        )),
    }
}

fn parse_planar_boolean(args: &featureargs::Extrude) -> Result<Option<PrismBoolean>, DomainError> {
    parse_boolean_name(&args.operation)
}

fn parse_boolean_name(raw: &str) -> Result<Option<PrismBoolean>, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "new" | "newbody" | "new_body" | "newsolid" => Ok(None),
        "join" => Ok(Some(PrismBoolean::Join)),
        "cut" => Ok(Some(PrismBoolean::Cut)),
        "intersect" => Ok(Some(PrismBoolean::Intersect)),
        other => Err(wire_err(
            format!("extrude operation {other:?}"),
            "new, newBody, join, cut, or intersect",
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return InitialPanelValues::new();
    };
    let depth = resolved_depth(d, params);
    let taper = resolved_taper_deg(d, params);
    let profile = format!("sketch:{}", d.sketch().0);
    panel_map([
        ("profiles", sel_val(vec![profile])),
        (
            "multi_profile",
            PanelValue::Toggle(!d.additional_outputs().is_empty()),
        ),
        ("distance", expr_val(depth, "cm")),
        ("taper", expr_val(taper, "deg")),
    ])
}

fn resolved_taper_deg(d: &SketchPrismDefinition, params: &ParameterSheet) -> f64 {
    d.taper()
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees()
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return Vec::new();
    };
    let mut out = vec![scalar(0, "Distance", "cm", resolved_depth(d, params))];
    if let Some(taper) = d.taper().and_then(|a| a.resolve(params).ok()) {
        out.push(scalar(1, "Taper", "deg", taper.to_degrees()));
    }
    out
}

fn apply_edit(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return Err(wire_err("edit extrude", "SketchPrism definition"));
    };
    let mut recipe = d.recipe();
    let val = first_scalar_f64(req)?;
    let unit = unit_displacement(d, doc.parameters());
    recipe.displacement = unit.map(|c| DatumLength::Constant(c * val));
    let base =
        SketchPrismDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit extrude", e))?;
    let updated = apply_optional_taper(base, scalar_f64_at(req, 1))?;
    Ok(PartFeatureDefinition::SketchPrism(Box::new(updated)))
}

fn apply_optional_taper(
    base: SketchPrismDefinition,
    taper_deg: Option<f64>,
) -> Result<SketchPrismDefinition, DomainError> {
    let Some(deg) = taper_deg else {
        return Ok(base);
    };
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit taper", e))?;
    base.with_taper(Some(angle))
        .map_err(|e| wire_err("edit taper", e))
}

fn resolved_depth(d: &SketchPrismDefinition, params: &ParameterSheet) -> f64 {
    let vec = d.displacement().map(|l| l.resolve(params).unwrap_or(0.0));
    crate::vec3::norm(vec)
}

fn unit_displacement(d: &SketchPrismDefinition, params: &ParameterSheet) -> [f64; 3] {
    let vec = d.displacement().map(|l| l.resolve(params).unwrap_or(0.0));
    let len = crate::vec3::norm(vec);
    if len > crate::tolerances::DIRECTION_TOL {
        return [vec[0] / len, vec[1] / len, vec[2] / len];
    }
    [0.0, 0.0, 1.0]
}

#[cfg(test)]
mod tests;
