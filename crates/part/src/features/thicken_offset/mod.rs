// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.ThickenOffset` (alias `"TH"`) (#3918).

mod panel;

use crate::{
    feature::thicken_offset::{
        ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean, ThickenDirection,
        ThickenOffsetDefinition, ThickenOffsetRecipe, ThickenOutputMode,
    },
    features::{field::NEW_SOLID, spec::prelude::*},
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
    FieldBlueprint::Choice {
        id: OUTPUT,
        label: "Output",
        options: &["Join", "Cut", "Intersect", NEW_SOLID, SURFACE],
        default_selected: "Join",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "automatic_face_chain",
        label: "Automatic Face Chain",
        default_checked: false,
    },
    FieldBlueprint::Toggle {
        id: "automatic_blending",
        label: "Automatic Blending",
        default_checked: false,
    },
];

pub(crate) const COMMAND: &str = "Modify.ThickenOffset";
/// The field that tells what becomes of the new material.
pub(crate) const OUTPUT: &str = "output";
/// The output that has no thickness, thus it can lie on its source face.
pub(crate) const SURFACE: &str = "Surface";

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "thicken_offset",
    title: "Thicken / Offset",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: COMMAND,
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
    panel_request,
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
        json_name(v, default_name(&def)),
        PartFeatureDefinition::ThickenOffset(Box::new(def)),
    ))
}

fn default_name(def: &ThickenOffsetDefinition) -> &'static str {
    match def.recipe().output {
        ThickenOutputMode::Solid => "Thicken",
        ThickenOutputMode::Surface => "OffsetSrf",
    }
}

fn build_thicken_recipe(
    doc: &PartDocument,
    target_body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    args: &featureargs::Thicken,
) -> Result<ThickenOffsetRecipe, DomainError> {
    let (output, boolean) = parse_operation(&args.operation)?;
    let distance = eval_length_expr_cm(doc, &args.thickness, "thickness", 0.2)?;
    let direction = parse_direction(&args.direction)?;
    let mut recipe =
        base_thicken_recipe((target_body, faces), (output, distance, direction, boolean));
    recipe.automatic_face_chain = args.automatic_face_chain;
    recipe.automatic_blending = args.automatic_blending;
    Ok(recipe)
}

type ThickenParams = (ThickenOutputMode, f64, ThickenDirection, ThickenBoolean);

fn base_thicken_recipe(
    (target_body, faces): (Vec<u8>, Vec<Vec<u8>>),
    (output, distance, direction, boolean): ThickenParams,
) -> ThickenOffsetRecipe {
    ThickenOffsetRecipe {
        version: 1,
        target_body,
        faces,
        output,
        distance,
        direction,
        boolean,
        automatic_face_chain: false,
        automatic_blending: false,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    }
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

fn thicken_dir_label(dir: ThickenDirection) -> &'static str {
    match dir {
        ThickenDirection::Positive => "Positive",
        ThickenDirection::Negative => "Negative",
        ThickenDirection::Symmetric => "Symmetric",
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::ThickenOffset(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let chain = PanelValue::Toggle(r.automatic_face_chain);
    let blend = PanelValue::Toggle(r.automatic_blending);
    panel_map([
        ("faces", face_values(&r.faces)),
        ("distance", expr_val(r.distance, "cm")),
        (
            "direction",
            PanelValue::Choice(thicken_dir_label(r.direction).into()),
        ),
        (OUTPUT, choice_value(output_name(r.output, r.boolean))),
        ("automatic_face_chain", chain),
        ("automatic_blending", blend),
    ])
}

fn output_name(output: ThickenOutputMode, boolean: ThickenBoolean) -> &'static str {
    match (output, boolean) {
        (ThickenOutputMode::Surface, _) => SURFACE,
        (_, ThickenBoolean::Join) => "Join",
        (_, ThickenBoolean::Cut) => "Cut",
        (_, ThickenBoolean::Intersect) => "Intersect",
        (_, ThickenBoolean::NewSolid) => NEW_SOLID,
    }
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
