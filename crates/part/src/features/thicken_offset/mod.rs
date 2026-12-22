// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.ThickenOffset` (alias `"TH"`) (#3918).

mod panel;

use crate::{
    feature::thicken_offset::{
        ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean, ThickenDirection,
        ThickenOffsetDefinition, ThickenOffsetRecipe, ThickenOutputMode,
    },
    features::spec::prelude::*,
};
pub(crate) use panel::panel_request;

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
    let args: featureargs::Thicken = deserialize_dto(v, featureargs::KIND_THICKEN)?;
    let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let evaluated = eval.evaluate(doc)?;
    let target_body = match faces.first() {
        Some(first) => owner_body_for_face(&evaluated, first, "faceRefs")?,
        None => last_solid_body_key(&evaluated, "thicken target")?,
    };
    let recipe = build_thicken_recipe(doc, target_body, faces, &args)?;
    let def = ThickenOffsetDefinition::from_recipe(recipe).map_err(|e| wire_err("thicken", e))?;
    Ok((
        json_name(v, "Thicken"),
        PartFeatureDefinition::ThickenOffset(Box::new(def)),
    ))
}

fn build_thicken_recipe(
    doc: &PartDocument,
    target_body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    args: &featureargs::Thicken,
) -> Result<ThickenOffsetRecipe, DomainError> {
    let (output, boolean) = parse_operation(&args.operation)?;
    Ok(ThickenOffsetRecipe {
        version: 1,
        target_body,
        faces,
        output,
        distance: eval_length_expr_cm(doc, &args.thickness, "thickness", 0.2)?,
        direction: parse_direction(&args.direction)?,
        boolean,
        automatic_face_chain: args.automatic_face_chain,
        automatic_blending: args.automatic_blending,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    })
}

fn parse_direction(raw: &str) -> Result<ThickenDirection, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "positive" => Ok(ThickenDirection::Positive),
        "negative" => Ok(ThickenDirection::Negative),
        "symmetric" => Ok(ThickenDirection::Symmetric),
        other => Err(wire_err(
            format!("thicken direction {other:?}"),
            "positive, negative, or symmetric",
        )),
    }
}

fn parse_operation(raw: &str) -> Result<(ThickenOutputMode, ThickenBoolean), DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "join" => Ok((ThickenOutputMode::Solid, ThickenBoolean::Join)),
        "cut" => Ok((ThickenOutputMode::Solid, ThickenBoolean::Cut)),
        "intersect" => Ok((ThickenOutputMode::Solid, ThickenBoolean::Intersect)),
        "newsolid" | "newbody" | "new_solid" => {
            Ok((ThickenOutputMode::Solid, ThickenBoolean::NewSolid))
        }
        "surface" => Ok((ThickenOutputMode::Surface, ThickenBoolean::Join)),
        other => Err(wire_err(
            format!("thicken operation {other:?}"),
            "join, cut, intersect, newSolid, or surface",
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
