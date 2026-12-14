// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Combine` (alias `"CMB"`) (#3918).

use crate::{
    feature::combine::{CombineDefinition, CombineOperation, CombineRecipe},
    features::spec::prelude::*,
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "base_body",
        label: "Base",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "tool_bodies",
        label: "Toolbody",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Operation",
        options: &["Join", "Cut", "Intersect"],
        default_selected: "Join",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "keep_toolbodies",
        label: "Keep Toolbody",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "combine",
    title: "Combine",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Combine",
    label: "Combine",
    alias: "CMB",
    primary_word: "COMBINE",
    aliases: &["BOOL"],
    syntax: "COMBINE (base) (tools) [Join|Cut|Intersect]",
    prompt: "Select base body and tool bodies to combine",
    options: &["Join", "Cut", "Intersect"],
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
    let args: featureargs::Combine = deserialize_dto(v, featureargs::KIND_COMBINE)?;
    let evaluated = eval.evaluate(doc)?;
    let recipe = build_combine_recipe(&evaluated, &args, v)?;
    let def = CombineDefinition::from_recipe(recipe).map_err(|e| wire_err("combine", e))?;
    Ok((
        json_name(v, "Combine"),
        PartFeatureDefinition::Combine(Box::new(def)),
    ))
}

fn build_combine_recipe(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::Combine,
    raw: &Value,
) -> Result<CombineRecipe, DomainError> {
    let base_body = resolve_base_body(evaluated, args, raw)?;
    let tool_bodies = resolve_tool_bodies(evaluated, args, raw)?;
    Ok(CombineRecipe {
        version: 1,
        base_body,
        tool_bodies,
        operation: parse_operation(&args.operation)?,
        keep_toolbodies: args.keep_tool_bodies,
    })
}

fn resolve_base_body(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::Combine,
    raw: &Value,
) -> Result<Vec<u8>, DomainError> {
    let named = raw
        .get("baseBody")
        .or_else(|| raw.get("targetBody"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(selector) = named {
        return resolve_named_body_in_evaluated(evaluated, selector, "combine baseBody");
    }
    body_key_in_evaluated(evaluated, args.target_index, "targetIndex")
}

fn resolve_tool_bodies(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::Combine,
    raw: &Value,
) -> Result<Vec<Vec<u8>>, DomainError> {
    if let Some(entries) = raw.get("toolBodies").and_then(Value::as_array)
        && !entries.is_empty()
    {
        return entries
            .iter()
            .map(|entry| resolve_tool_entry(evaluated, entry))
            .collect();
    }
    let indices = match args.tool_indices.as_deref() {
        Some(list) if !list.is_empty() => list.to_vec(),
        _ => vec![args.tool_index],
    };
    indices
        .into_iter()
        .map(|idx| body_key_in_evaluated(evaluated, idx, "toolIndices"))
        .collect()
}

fn resolve_tool_entry(
    evaluated: &crate::eval::EvaluatedPart,
    entry: &Value,
) -> Result<Vec<u8>, DomainError> {
    if let Some(idx) = entry.as_i64() {
        return body_key_in_evaluated(evaluated, idx, "toolBodies");
    }
    if let Some(selector) = entry.as_str() {
        return resolve_named_body_in_evaluated(evaluated, selector.trim(), "combine toolBodies");
    }
    Err(wire_err(
        format!("combine toolBodies entry {entry}"),
        "body index, name, or reference key",
    ))
}

fn resolve_named_body_in_evaluated(
    evaluated: &crate::eval::EvaluatedPart,
    selector: &str,
    context: &str,
) -> Result<Vec<u8>, DomainError> {
    let mut keys = Vec::new();
    let mut labels = Vec::new();
    for (index, (_, solid)) in evaluated.evaluation().ordered_body_slots().enumerate() {
        let key = solid
            .body_reference_key(evaluated.scope(), evaluated.document_guid())
            .map(<[u8]>::to_vec)
            .map_err(|e| wire_err(context, e))?;
        let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
        labels.push((format!("Solid{}", index + 1), hex));
        keys.push(key);
    }
    let idx = crate::feature::sketch_prism::resolve_body_selector_index(selector, &labels, context)
        .map_err(|e| wire_err(context, e))?;
    Ok(keys[idx].clone())
}

fn parse_operation(raw: &str) -> Result<CombineOperation, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "join" => Ok(CombineOperation::Join),
        "cut" => Ok(CombineOperation::Cut),
        "intersect" => Ok(CombineOperation::Intersect),
        other => Err(wire_err(
            format!("combine operation {other:?}"),
            "join, cut, or intersect",
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Combine(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let op = match r.operation {
        CombineOperation::Join => "Join",
        CombineOperation::Cut => "Cut",
        CombineOperation::Intersect => "Intersect",
    };
    panel_map([
        ("base_body", sel_val(vec!["body:base".into()])),
        (
            "tool_bodies",
            sel_val(vec![format!("{} body(ies)", r.tool_bodies.len())]),
        ),
        ("operation", PanelValue::Choice(op.into())),
        ("keep_toolbodies", PanelValue::Toggle(r.keep_toolbodies)),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Combine(d) = def else {
        return Vec::new();
    };
    vec![scalar_int(
        0,
        "Keep Toolbody",
        f64::from(u8::from(d.recipe().keep_toolbodies)),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Combine(d) = def else {
        return Err(wire_err("edit combine", "Combine definition"));
    };
    let mut recipe = d.recipe().clone();
    apply_combine_patch(&mut recipe, req)?;
    let updated =
        CombineDefinition::from_recipe(recipe).map_err(|e| wire_err("edit combine", e))?;
    Ok(PartFeatureDefinition::Combine(Box::new(updated)))
}

fn apply_combine_patch(
    recipe: &mut CombineRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    if let Some(raw) = req.args.0.as_ref() {
        let patch: featureargs::Combine = deserialize_dto(raw, featureargs::KIND_COMBINE)?;
        if !patch.operation.trim().is_empty() {
            recipe.operation = parse_operation(&patch.operation)?;
        }
        if raw.get("keepToolBodies").is_some() {
            recipe.keep_toolbodies = patch.keep_tool_bodies;
        }
    }
    if let Some(flag) = scalar_f64_at(req, 0) {
        recipe.keep_toolbodies = flag != 0.0;
    }
    Ok(())
}
