// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Draft` (alias `"DR"`) (#3918).

use crate::{
    feature::draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftPartingTool, DraftRecipe},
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
        id: "angle",
        label: "Draft Angle",
        dimension: Dimension::Angle,
        default_expr: "5 deg",
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Draft Type",
        options: &["FixedEdge", "FixedPlane", "PartingTool"],
        default_selected: "FixedEdge",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "flip",
        label: "Flip Pull Direction",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "draft",
    title: "Draft",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(
    "Modify.Draft",
    "Draft",
    "DR",
    "DRAFT",
    &["TAPER"],
    "DRAFT (faces) <angle> [FixedEdge|FixedPlane|PartingTool]",
    "Select faces to draft and enter draft angle",
    &["FixedEdge", "FixedPlane", "PartingTool"],
    LARGE_ICON_BUTTON,
    SECTIONS,
    Some("angle"),
    false,
    hydrate_edit,
    scalars,
    apply_edit,
);

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let faces = decode_ref_keys(v, "faceKeys", "faceRefs")?;
    let pull_direction = decode_opt_key(v, "pullFaceKey", "pullFaceRef")?.unwrap_or_default();
    let parting_tool = parse_parting_tool(v)?;
    let mode = parse_draft_mode(v, pull_direction.is_empty() && parting_tool.is_some())?;
    let angle_deg = json_angle_rad(doc, v, "angleDeg", 5.0)?.to_degrees();
    let recipe = DraftRecipe {
        version: 1,
        body,
        mode,
        pull_direction,
        parting_tool,
        faces,
        angle_deg,
        angle_mode: DraftAngleMode::Absolute,
        direction_flipped: json_bool(v, "directionFlipped").unwrap_or(false),
        automatic_blending: json_bool(v, "automaticBlending").unwrap_or(false),
        tangent_propagation: json_bool(v, "tangentPropagation").unwrap_or(true),
    };
    let def = DraftDefinition::from_recipe(recipe).map_err(|e| wire_err("draft", e))?;
    Ok((
        json_name(v, "Draft"),
        PartFeatureDefinition::Draft(Box::new(def)),
    ))
}

fn parse_draft_mode(v: &Value, fixed_neutral: bool) -> Result<DraftMode, DomainError> {
    let Some(raw) = v.get("mode").and_then(Value::as_str) else {
        return Ok(if fixed_neutral {
            DraftMode::FixedPlane
        } else {
            DraftMode::FixedEdge
        });
    };
    match raw.trim().to_ascii_lowercase().as_str() {
        "fixededge" | "fixed_edge" => Ok(DraftMode::FixedEdge),
        "fixedplane" | "fixed_plane" => Ok(DraftMode::FixedPlane),
        "partingtool" | "parting_tool" => Ok(DraftMode::PartingTool),
        other => Err(wire_err(
            format!("draft mode {other:?}"),
            "fixedEdge, fixedPlane, or partingTool",
        )),
    }
}

fn parse_parting_tool(v: &Value) -> Result<Option<DraftPartingTool>, DomainError> {
    if let Some(face) = decode_opt_key(v, "partingFaceKey", "partingFaceRef")? {
        return Ok(Some(DraftPartingTool::Face(face)));
    }
    let Some(raw) = v.get("partingPlane").and_then(Value::as_str) else {
        return Ok(None);
    };
    Ok(Some(DraftPartingTool::OriginPlane(
        parse_hole_origin_plane(raw, "partingPlane")?,
    )))
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Draft(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mode = match r.mode {
        DraftMode::FixedEdge => "FixedEdge",
        DraftMode::FixedPlane => "FixedPlane",
        DraftMode::PartingTool => "PartingTool",
    };
    panel_map([
        ("faces", sel_val(vec![format!("{} face(s)", r.faces.len())])),
        ("angle", expr_val(r.angle_deg, "deg")),
        ("mode", PanelValue::Choice(mode.into())),
        ("flip", PanelValue::Toggle(r.direction_flipped)),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Draft(d) = def else {
        return Vec::new();
    };
    vec![scalar(0, "Draft Angle", "deg", d.recipe().angle_deg)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Draft(d) = def else {
        return Err(wire_err("edit draft", "Draft definition"));
    };
    let mut recipe = d.recipe().clone();
    recipe.angle_deg = first_scalar_f64(req)?;
    let updated = DraftDefinition::from_recipe(recipe).map_err(|e| wire_err("edit draft", e))?;
    Ok(PartFeatureDefinition::Draft(Box::new(updated)))
}
