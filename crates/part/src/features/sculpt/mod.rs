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
    let evaluated = eval.evaluate(doc)?;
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
    let target_solid = resolve_sculpt_target(evaluated, operation, args)?;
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

fn scalars(_def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    Vec::new()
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
    if !apply_sculpt_edit(&mut recipe, req)? {
        return Err(wire_err("edit sculpt", "Sculpt patch or side code 0..=2"));
    }
    let updated = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sculpt", e))?;
    Ok(PartFeatureDefinition::Sculpt(Box::new(updated)))
}

fn apply_sculpt_edit(
    recipe: &mut SculptRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    let from_dto = apply_edit_dto_patch(recipe, req.args.0.as_ref())?;
    let from_scalar = apply_edit_scalar_side(recipe, req)?;
    Ok(from_dto || from_scalar)
}

fn apply_edit_dto_patch(
    recipe: &mut SculptRecipe,
    raw: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(val) = raw.filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    let patch: featureargs::Sculpt = deserialize_dto(val, featureargs::KIND_SCULPT)?;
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
    let rounded = code.round();
    if (code - rounded).abs() > crate::tolerances::DIRECTION_TOL {
        return Err(wire_err(
            format!("sculpt side code {code}"),
            "integer code 0 (direction1), 1 (direction2), or 2 (both)",
        ));
    }
    match rounded as i64 {
        0 => Ok(SculptSurfaceSide::Direction1),
        1 => Ok(SculptSurfaceSide::Direction2),
        2 => Ok(SculptSurfaceSide::Both),
        other => Err(wire_err(
            format!("sculpt side code {other}"),
            "0 (direction1), 1 (direction2), or 2 (both)",
        )),
    }
}
