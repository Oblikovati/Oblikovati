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
    let base_body = match decode_opt_key(v, "baseBodyKey", "baseBodyRef")? {
        Some(key) => key,
        None => resolve_body_key(doc, eval, v)?,
    };
    let tool_bodies = decode_ref_keys(v, "toolBodyKeys", "toolBodyRefs")?;
    let recipe = CombineRecipe {
        version: 1,
        base_body,
        tool_bodies,
        operation: parse_operation(v.get("operation").and_then(Value::as_str))?,
        keep_toolbodies: json_bool(v, "keepToolbodies").unwrap_or(false),
    };
    let def = CombineDefinition::from_recipe(recipe).map_err(|e| wire_err("combine", e))?;
    Ok((
        json_name(v, "Combine"),
        PartFeatureDefinition::Combine(Box::new(def)),
    ))
}

fn parse_operation(raw: Option<&str>) -> Result<CombineOperation, DomainError> {
    match raw.unwrap_or("join").trim().to_ascii_lowercase().as_str() {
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
    if let Some(args) = req.args.0.as_ref() {
        if let Some(op) = args.get("operation").and_then(Value::as_str) {
            recipe.operation = parse_operation(Some(op))?;
        }
        if let Some(keep) = json_bool(args, "keepToolbodies") {
            recipe.keep_toolbodies = keep;
        }
    }
    if let Some(flag) = scalar_f64_at(req, 0) {
        recipe.keep_toolbodies = flag != 0.0;
    }
    let updated =
        CombineDefinition::from_recipe(recipe).map_err(|e| wire_err("edit combine", e))?;
    Ok(PartFeatureDefinition::Combine(Box::new(updated)))
}
