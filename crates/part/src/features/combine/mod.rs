// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Combine` (alias `"CMB"`) (#3918).

mod panel;

use crate::{
    feature::{
        combine::{CombineDefinition, CombineOperation, CombineRecipe},
        sketch_prism::collect_named_solid_body_refs,
    },
    features::spec::prelude::*,
};
pub(crate) use panel::panel_request;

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
    id: "input",
    title: "Input Geometry",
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
    panel_request,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let _args: featureargs::Combine = deserialize_dto(v, featureargs::KIND_COMBINE)?;
    let bodies = collect_combine_bodies(doc, eval)?;
    let recipe = CombineRecipe::from_wire_json(v, &bodies).map_err(|e| wire_err("combine", e))?;
    let def = CombineDefinition::from_recipe(recipe).map_err(|e| wire_err("combine", e))?;
    Ok((
        json_name(v, "Combine"),
        PartFeatureDefinition::Combine(Box::new(def)),
    ))
}

fn collect_combine_bodies(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<Vec<crate::feature::sketch_prism::NamedSolidBodyRef>, DomainError> {
    let ev = eval.evaluate(doc)?;
    collect_named_solid_body_refs(
        ev.evaluation(),
        Some(doc.body_names()),
        ev.scope(),
        ev.document_guid(),
    )
    .map_err(|e| wire_err("combine", e))
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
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
        ("base_body", body_values([&r.base_body])),
        ("tool_bodies", body_values(&r.tool_bodies)),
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
            recipe.operation =
                CombineOperation::parse(&patch.operation).map_err(|e| wire_err("combine", e))?;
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
