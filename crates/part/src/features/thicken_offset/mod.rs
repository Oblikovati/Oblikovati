// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.ThickenOffset` (alias `"TH"`) (#3918).

use crate::{
    feature::thicken_offset::{
        ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean, ThickenDirection,
        ThickenOffsetDefinition, ThickenOffsetRecipe, ThickenOutputMode,
    },
    features::spec::prelude::*,
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "faces",
        label: "Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Positive", "Negative", "Symmetric"],
        default_selected: "Positive",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "thicken_offset",
    title: "Thicken / Offset",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.ThickenOffset",
    label: "Thicken / Offset",
    alias: "TH",
    primary_word: "THICKEN",
    aliases: &["OFFSETFACE"],
    syntax: "THICKEN (faces) <distance> [Positive|Negative|Symmetric]",
    prompt: "Select faces and enter thicken/offset distance",
    options: &["Positive", "Negative", "Symmetric"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let target_body = resolve_body_key(doc, eval, v)?;
    let recipe = build_thicken_recipe(doc, target_body, v)?;
    let def = ThickenOffsetDefinition::from_recipe(recipe).map_err(|e| wire_err("thicken", e))?;
    Ok((
        json_name(v, "Thicken"),
        PartFeatureDefinition::ThickenOffset(Box::new(def)),
    ))
}

fn build_thicken_recipe(
    doc: &PartDocument,
    target_body: Vec<u8>,
    v: &Value,
) -> Result<ThickenOffsetRecipe, DomainError> {
    Ok(ThickenOffsetRecipe {
        version: 1,
        target_body,
        faces: decode_ref_keys(v, "faceKeys", "faceRefs")?,
        output: parse_output(v)?,
        distance: json_length_cm(doc, v, "distance", 0.2)?,
        direction: parse_direction(v)?,
        boolean: parse_boolean(v)?,
        automatic_face_chain: json_bool(v, "automaticFaceChain").unwrap_or(false),
        automatic_blending: json_bool(v, "automaticBlending").unwrap_or(false),
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    })
}

fn parse_output(v: &Value) -> Result<ThickenOutputMode, DomainError> {
    match v
        .get("output")
        .and_then(Value::as_str)
        .unwrap_or("solid")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "" | "solid" => Ok(ThickenOutputMode::Solid),
        "surface" => Ok(ThickenOutputMode::Surface),
        other => Err(wire_err(
            format!("thicken output {other:?}"),
            "solid or surface",
        )),
    }
}

fn parse_direction(v: &Value) -> Result<ThickenDirection, DomainError> {
    match v
        .get("direction")
        .and_then(Value::as_str)
        .unwrap_or("positive")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "" | "positive" => Ok(ThickenDirection::Positive),
        "negative" => Ok(ThickenDirection::Negative),
        "symmetric" => Ok(ThickenDirection::Symmetric),
        other => Err(wire_err(
            format!("thicken direction {other:?}"),
            "positive, negative, or symmetric",
        )),
    }
}

fn parse_boolean(v: &Value) -> Result<ThickenBoolean, DomainError> {
    match v
        .get("operation")
        .and_then(Value::as_str)
        .unwrap_or("join")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "" | "join" => Ok(ThickenBoolean::Join),
        "cut" => Ok(ThickenBoolean::Cut),
        "intersect" => Ok(ThickenBoolean::Intersect),
        "newsolid" | "newbody" | "new_solid" => Ok(ThickenBoolean::NewSolid),
        other => Err(wire_err(
            format!("thicken operation {other:?}"),
            "join, cut, intersect, or newSolid",
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::ThickenOffset(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let dir = match r.direction {
        ThickenDirection::Positive => "Positive",
        ThickenDirection::Negative => "Negative",
        ThickenDirection::Symmetric => "Symmetric",
    };
    panel_map([
        ("faces", sel_val(vec![format!("{} face(s)", r.faces.len())])),
        ("distance", expr_val(r.distance, "cm")),
        ("direction", PanelValue::Choice(dir.into())),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::ThickenOffset(d) = def else {
        return Vec::new();
    };
    vec![scalar(0, "Distance", "cm", d.recipe().distance)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::ThickenOffset(d) = def else {
        return Err(wire_err("edit thicken", "ThickenOffset definition"));
    };
    let mut recipe = d.recipe().clone();
    recipe.distance = first_scalar_f64(req)?;
    let updated =
        ThickenOffsetDefinition::from_recipe(recipe).map_err(|e| wire_err("edit thicken", e))?;
    Ok(PartFeatureDefinition::ThickenOffset(Box::new(updated)))
}
