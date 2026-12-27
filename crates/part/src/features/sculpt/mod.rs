// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Sculpt` (alias `"SCL"`) (#3918).

use crate::{
    feature::sculpt::{
        SculptDefinition, SculptOperation, SculptRecipe, SculptSurfaceSelection, SculptSurfaceSide,
    },
    features::{
        feature_args::{contract_args, require_unused},
        field::NEW_SOLID,
        spec::prelude::*,
        wire_helpers::dto::{
            evaluate_before_feature, resolve_body_selector, solid_body_key_in_evaluated,
            unique_body_source_index,
        },
    },
};

mod panel;
pub(crate) use panel::panel_request;

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "surfaces",
        label: "Surfaces",
        kind: SelectorKind::Body,
        min_count: 0,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "flipped",
        label: "Surfaces, Opposite Side",
        kind: SelectorKind::Body,
        min_count: 0,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "solid",
        label: "Target Solid",
        kind: SelectorKind::Body,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Operation",
        options: &["Fill", "Remove", NEW_SOLID],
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
    panel_request,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let args: featureargs::Sculpt = contract_args(v, featureargs::KIND_SCULPT)?;
    require_unused(v, &["tolerance"], "sculpt")?;
    if !parse_operation(&args.operation)?.requires_solid() {
        require_unused(v, &["affectedBodyIndex"], "sculpt newSolid:")?;
    }
    let recipe = build_sculpt_recipe(&evaluated, &args)?;
    let def = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("sculpt", e))?;
    Ok((
        json_name(v, "Sculpt"),
        PartFeatureDefinition::Sculpt(Box::new(def)),
    ))
}

fn build_sculpt_recipe(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::Sculpt,
) -> Result<SculptRecipe, DomainError> {
    let operation = parse_operation(&args.operation)?;
    let surfaces = resolve_sculpt_surfaces(evaluated, args)?;
    let target_solid = resolve_sculpt_target(
        evaluated,
        operation,
        args.affected_body_index.as_deref().copied(),
    )?;
    Ok(SculptRecipe {
        version: 1,
        operation,
        surfaces,
        target_solid,
    })
}

fn resolve_sculpt_target(
    evaluated: &crate::eval::EvaluatedPart,
    operation: SculptOperation,
    affected_body_index: Option<i64>,
) -> Result<Option<Vec<u8>>, DomainError> {
    if !operation.requires_solid() {
        return Ok(None);
    }
    if let Some(idx) = affected_body_index {
        return solid_body_key_in_evaluated(evaluated, idx, "affectedBodyIndex").map(Some);
    }
    last_solid_body_key(evaluated, "sculpt target").map(Some)
}

fn parse_operation(raw: &str) -> Result<SculptOperation, DomainError> {
    match raw.trim().to_ascii_lowercase().replace(' ', "").as_str() {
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
    evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|body| body.is_surface())
        .map(|body| surface_selection_for_body(evaluated, body))
        .collect()
}

fn surface_selection_for_body(
    evaluated: &crate::eval::EvaluatedPart,
    body: &crate::kernel::NamedSolid,
) -> Result<SculptSurfaceSelection, DomainError> {
    let key = body
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err("sculpt surfaces", e))?;
    Ok(SculptSurfaceSelection {
        body: key,
        side: SculptSurfaceSide::Direction1,
    })
}

fn sculpt_side_values(
    surfaces: &[crate::feature::sculpt::SculptSurfaceSelection],
    side: SculptSurfaceSide,
) -> PanelValue {
    body_values(surfaces.iter().filter(|s| s.side == side).map(|s| &s.body))
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let operation = match r.operation {
        SculptOperation::Fill => "Fill",
        SculptOperation::Remove => "Remove",
        SculptOperation::NewSolid => NEW_SOLID,
    };
    panel_map([
        (
            "surfaces",
            sculpt_side_values(&r.surfaces, SculptSurfaceSide::Direction1),
        ),
        (
            "flipped",
            sculpt_side_values(&r.surfaces, SculptSurfaceSide::Direction2),
        ),
        ("solid", body_values(&r.target_solid)),
        ("operation", choice_value(operation)),
    ])
}

fn scalars(_def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    Vec::new()
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Sculpt(d) = def else {
        let msg = format!("Sculpt definition, got {:?}", def.kind());
        return Err(wire_err("edit sculpt", msg));
    };
    let mut recipe = d.recipe().clone();
    let id = crate::feature::FeatureId(req.id);
    let from_dto = apply_edit_dto_patch(doc, eval, id, d, &mut recipe, req.args.0.as_ref())?;
    let from_scalar = apply_edit_scalar_side(&mut recipe, req)?;
    if !from_dto && !from_scalar {
        return Err(wire_err("edit sculpt", "Sculpt patch or side code 0..=2"));
    }
    let updated = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sculpt", e))?;
    Ok(PartFeatureDefinition::Sculpt(Box::new(updated)))
}

fn apply_edit_dto_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    edited_id: crate::feature::FeatureId,
    current: &SculptDefinition,
    recipe: &mut SculptRecipe,
    raw: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(val) = raw.filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    let mutated = if let Some(arr) = surface_selector_array(val) {
        apply_sculpt_panel_patch(doc, eval, edited_id, current, recipe, val, arr)?
    } else {
        apply_sculpt_wire_dto(doc, eval, edited_id, recipe, val)?
    };
    sync_sculpt_target_solid(doc, eval, edited_id, recipe)?;
    Ok(mutated)
}

fn surface_selector_array(val: &Value) -> Option<&[Value]> {
    val.get("surfaces")
        .and_then(Value::as_array)
        .filter(|arr| !arr.is_empty() && arr.iter().all(Value::is_string))
        .map(Vec::as_slice)
}

fn apply_sculpt_panel_patch(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    edited_id: crate::feature::FeatureId,
    current: &SculptDefinition,
    recipe: &mut SculptRecipe,
    val: &Value,
    arr: &[Value],
) -> Result<bool, DomainError> {
    apply_surface_selector_patch(doc, eval, edited_id, current, recipe, arr)?;
    if let Some(op) = parse_opt_operation_value(val)? {
        recipe.operation = op;
    }
    Ok(true)
}

fn parse_opt_operation_value(val: &Value) -> Result<Option<SculptOperation>, DomainError> {
    let Some(raw) = val.get("operation").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let text = raw.as_str().ok_or_else(|| {
        wire_err(
            "sculpt operation",
            format!("string (Fill|Remove|NewSolid), got {raw}"),
        )
    })?;
    parse_operation(text).map(Some)
}

fn sync_sculpt_target_solid(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    edited_id: crate::feature::FeatureId,
    recipe: &mut SculptRecipe,
) -> Result<(), DomainError> {
    if !recipe.operation.requires_solid() {
        recipe.target_solid = None;
        return Ok(());
    }
    if recipe.target_solid.is_none() {
        recipe.target_solid = Some(prior_solid_body_key(doc, eval, edited_id)?);
    }
    Ok(())
}

fn prior_solid_body_key(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    before: crate::feature::FeatureId,
) -> Result<Vec<u8>, DomainError> {
    let evaluated = evaluate_before_feature(doc, eval, before, "sculpt edit")?;
    let (_, body) = evaluated
        .evaluation()
        .ordered_body_slots()
        .filter(|(_, b)| !b.is_surface())
        .last()
        .ok_or_else(|| {
            let msg = format!("solid body created before feature {}, got none", before.0);
            wire_err("sculpt target", msg)
        })?;
    body.body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err("sculpt target", e))
}

fn apply_sculpt_wire_dto(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    edited_id: crate::feature::FeatureId,
    recipe: &mut SculptRecipe,
    val: &Value,
) -> Result<bool, DomainError> {
    let _ = parse_opt_operation_value(val)?;
    let patch: featureargs::Sculpt = deserialize_dto(val, featureargs::KIND_SCULPT)?;
    let mut mutated = apply_sculpt_dto_op_and_surfaces(recipe, &patch)?;
    if let Some(&idx) = patch.affected_body_index.as_deref() {
        let evaluated = evaluate_before_feature(doc, eval, edited_id, "sculpt edit")?;
        recipe.target_solid = Some(solid_body_key_in_evaluated(
            &evaluated,
            idx,
            "affectedBodyIndex",
        )?);
        mutated = true;
    }
    Ok(mutated)
}

fn apply_sculpt_dto_op_and_surfaces(
    recipe: &mut SculptRecipe,
    patch: &featureargs::Sculpt,
) -> Result<bool, DomainError> {
    let mut mutated = false;
    if !patch.operation.trim().is_empty() {
        recipe.operation = parse_operation(&patch.operation)?;
        mutated = true;
    }
    if let Some(entries) = patch.surfaces.as_deref().filter(|s| !s.is_empty()) {
        apply_surface_side_patch(&mut recipe.surfaces, entries)?;
        mutated = true;
    }
    Ok(mutated)
}

fn apply_surface_selector_patch(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    edited_id: crate::feature::FeatureId,
    current: &SculptDefinition,
    recipe: &mut SculptRecipe,
    arr: &[Value],
) -> Result<(), DomainError> {
    let evaluated = evaluate_before_feature(doc, eval, edited_id, "sculpt edit")?;
    recipe.surfaces = arr
        .iter()
        .map(|item| resolve_sculpt_selector(&evaluated, current, item.as_str().unwrap_or_default()))
        .collect::<Result<Vec<_>, DomainError>>()?;
    Ok(())
}

fn resolve_sculpt_selector(
    evaluated: &crate::eval::EvaluatedPart,
    current: &SculptDefinition,
    raw: &str,
) -> Result<SculptSurfaceSelection, DomainError> {
    if let Some(idx) = unique_body_source_index(current.surface_sources(), raw)
        && let Some(prev) = current.surfaces().get(idx)
    {
        return Ok(prev.clone());
    }
    let body = resolve_body_selector(evaluated, raw, "surfaces")?;
    let side = current
        .surfaces()
        .iter()
        .find(|s| s.body == body)
        .map_or(SculptSurfaceSide::Direction1, |s| s.side);
    Ok(SculptSurfaceSelection { body, side })
}

fn apply_surface_side_patch(
    surfaces: &mut [SculptSurfaceSelection],
    entries: &[featureargs::SculptSurface],
) -> Result<(), DomainError> {
    let count = surfaces.len();
    for (idx, entry) in entries.iter().enumerate() {
        let target = surfaces.get_mut(idx).ok_or_else(|| {
            wire_err(
                format!("sculpt surfaces[{idx}]"),
                format!("index in 0..{count}"),
            )
        })?;
        target.side = parse_side(&entry.direction)?;
    }
    Ok(())
}

fn apply_edit_scalar_side(
    recipe: &mut SculptRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    let Some(code) = scalar_f64_at(req, 0) else {
        return Ok(false);
    };
    let side = parse_strict_side_code(code)?;
    let first = recipe
        .surfaces
        .first_mut()
        .ok_or_else(|| wire_err("edit sculpt", "at least one sculpt surface"))?;
    first.side = side;
    Ok(true)
}

fn parse_strict_side_code(code: f64) -> Result<SculptSurfaceSide, DomainError> {
    match crate::tolerances::checked_bounded_int(code, 0, 2)
        .map_err(|msg| wire_err("sculpt side code", msg))?
    {
        0 => Ok(SculptSurfaceSide::Direction1),
        1 => Ok(SculptSurfaceSide::Direction2),
        _ => Ok(SculptSurfaceSide::Both),
    }
}
