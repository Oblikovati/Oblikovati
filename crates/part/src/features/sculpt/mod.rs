// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Sculpt` (alias `"SCL"`) (#3918).

use crate::{
    feature::sculpt::{
        SculptDefinition, SculptOperation, SculptRecipe, SculptSurfaceSelection, SculptSurfaceSide,
    },
    features::spec::prelude::*,
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "surfaces",
        label: "Surfaces",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Operation",
        options: &["Fill", "Remove", "NewSolid"],
        default_selected: "Fill",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "sculpt",
    title: "Sculpt",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Sculpt",
    label: "Sculpt",
    alias: "SCL",
    primary_word: "SCULPT",
    aliases: &[],
    syntax: "SCULPT (surfaces) [Fill|Remove|NewSolid]",
    prompt: "Select bounding surfaces for sculpt operation",
    options: &["Fill", "Remove", "NewSolid"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: featureargs::Sculpt = deserialize_dto(v, featureargs::KIND_SCULPT)?;
    let operation = parse_operation(&args.operation)?;
    let evaluated = eval.evaluate(doc)?;
    let surfaces = resolve_sculpt_surfaces(&evaluated, &args)?;
    let target_solid = resolve_sculpt_target(&evaluated, operation, &args)?;
    let recipe = SculptRecipe {
        version: 1,
        operation,
        surfaces,
        target_solid,
    };
    let def = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("sculpt", e))?;
    Ok((
        json_name(v, "Sculpt"),
        PartFeatureDefinition::Sculpt(Box::new(def)),
    ))
}

fn resolve_sculpt_target(
    evaluated: &crate::eval::EvaluatedPart,
    operation: SculptOperation,
    args: &featureargs::Sculpt,
) -> Result<Option<Vec<u8>>, DomainError> {
    if !operation.requires_solid() {
        return Ok(None);
    }
    if let Some(idx) = args.affected_body_index.as_deref() {
        return body_key_in_evaluated(evaluated, *idx, "affectedBodyIndex").map(Some);
    }
    last_solid_body_key(evaluated, "sculpt target").map(Some)
}

fn parse_operation(raw: &str) -> Result<SculptOperation, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "fill" => Ok(SculptOperation::Fill),
        "remove" => Ok(SculptOperation::Remove),
        "newsolid" | "new_solid" | "newbody" => Ok(SculptOperation::NewSolid),
        other => Err(wire_err(
            format!("sculpt operation {other:?}"),
            "fill, remove, or newSolid",
        )),
    }
}

fn parse_side(raw: &str) -> Result<SculptSurfaceSide, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "positive" | "direction1" | "dir1" => Ok(SculptSurfaceSide::Direction1),
        "negative" | "direction2" | "dir2" => Ok(SculptSurfaceSide::Direction2),
        "both" => Ok(SculptSurfaceSide::Both),
        other => Err(wire_err(
            format!("sculpt direction {other:?}"),
            "positive, negative, direction1, direction2, or both",
        )),
    }
}

fn resolve_sculpt_surfaces(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::Sculpt,
) -> Result<Vec<SculptSurfaceSelection>, DomainError> {
    if let Some(entries) = args.surfaces.as_deref().filter(|s| !s.is_empty()) {
        return entries
            .iter()
            .map(|entry| {
                let body =
                    body_key_in_evaluated(evaluated, entry.body_index, "surfaces.bodyIndex")?;
                let side = parse_side(&entry.direction)?;
                Ok(SculptSurfaceSelection { body, side })
            })
            .collect();
    }
    collect_all_surface_bodies(evaluated)
}

fn collect_all_surface_bodies(
    evaluated: &crate::eval::EvaluatedPart,
) -> Result<Vec<SculptSurfaceSelection>, DomainError> {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|body| body.is_surface())
        .map(|body| {
            let key = body
                .body_reference_key(scope, guid)
                .map(<[u8]>::to_vec)
                .map_err(|e| wire_err("sculpt surfaces", e))?;
            Ok(SculptSurfaceSelection {
                body: key,
                side: SculptSurfaceSide::Direction1,
            })
        })
        .collect()
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let op = match r.operation {
        SculptOperation::Fill => "Fill",
        SculptOperation::Remove => "Remove",
        SculptOperation::NewSolid => "NewSolid",
    };
    panel_map([
        (
            "surfaces",
            sel_val(vec![format!("{} surface(s)", r.surfaces.len())]),
        ),
        ("operation", PanelValue::Choice(op.into())),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return Vec::new();
    };
    let code = d.recipe().surfaces.first().map_or(0.0, |s| match s.side {
        SculptSurfaceSide::Direction1 => 0.0,
        SculptSurfaceSide::Direction2 => 1.0,
        SculptSurfaceSide::Both => 2.0,
    });
    vec![scalar_int(0, "Surface Side", code)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return Err(wire_err("edit sculpt", "Sculpt definition"));
    };
    let mut recipe = d.recipe().clone();
    if let Some(side) = parse_edit_side(req)?
        && let Some(first) = recipe.surfaces.first_mut()
    {
        first.side = side;
    }
    let updated = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sculpt", e))?;
    Ok(PartFeatureDefinition::Sculpt(Box::new(updated)))
}

fn parse_edit_side(req: &EditFeatureArgs) -> Result<Option<SculptSurfaceSide>, DomainError> {
    if let Some(raw) = req
        .args
        .0
        .as_ref()
        .and_then(|v| v.get("direction").or_else(|| v.get("side")))
        .and_then(Value::as_str)
    {
        return parse_side(raw).map(Some);
    }
    Ok(scalar_f64_at(req, 0).map(|code| match code.round() as i64 {
        1 => SculptSurfaceSide::Direction2,
        2 => SculptSurfaceSide::Both,
        _ => SculptSurfaceSide::Direction1,
    }))
}
