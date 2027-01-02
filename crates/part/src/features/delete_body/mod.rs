// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.DeleteBody` (alias `"DB"`).

mod panel;

use crate::features::panel_values::body_values;
use crate::features::panel_values::choice_value;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::part::{DeleteBodyDefinition, PartFeatureDefinition},
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map,
        },
        wire_helpers::{
            dto::{json_selector_str, reject_unsupported_choice, resolve_body_selector},
            json_u64, resolve_body_key, scalar_int, wire_err,
        },
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_BODY_DELETE, METHOD_FEATURES_ADD,
        METHOD_FEATURES_EDIT, METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::panel_request;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_BODY_DELETE, "Delete a solid body"),
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Delete Body feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Delete Body feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Delete Body feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "bodies",
        label: "Body",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "scope",
        label: "Scope",
        options: &["SingleBody", "KeepConsumed"],
        default_selected: "SingleBody",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "delete_body",
    title: "Delete Body",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.DeleteBody",
        label: "Delete Body",
        tab: "3D Model",
        category: "Modify",
        alias: "DB",
        primary_word: "DELETEBODY",
        aliases: &["DELBODY"],
        syntax: "DELETEBODY (body) [SingleBody|KeepConsumed]",
        prompt: "Select solid body to delete",
        options: &["SingleBody", "KeepConsumed"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
    selects_result: false,
};

pub(crate) fn wire_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_index: i64,
) -> Result<PartFeatureDefinition, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let mut keys = evaluated.live_body_keys()?;
    let known = 0..keys.len();
    let index = usize::try_from(body_index)
        .ok()
        .filter(|index| known.contains(index));
    let index = index.ok_or_else(|| {
        let expected = format!("the index of a body in {known:?}, got {body_index}");
        wire_err("delete body index", expected)
    })?;
    let key = keys.swap_remove(index);
    let def = DeleteBodyDefinition::new(key).map_err(|e| wire_err("delete body", e))?;
    Ok(PartFeatureDefinition::DeleteBody(def))
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::DeleteBody(d) = def else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("bodies", body_values([d.key()])),
        ("scope", choice_value("SingleBody")),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::DeleteBody(d) = def else {
        return Vec::new();
    };
    vec![scalar_int(0, "Target Feature", d.source().0 as f64)]
}

fn missing_delete_body_args(req: &EditFeatureArgs) -> DomainError {
    let msg = format!(
        "args object (bodyIndex, bodies, or bodyKey), got {:?}",
        req.args.0
    );
    wire_err("edit deleteBody", msg)
}

fn delete_body_args(req: &EditFeatureArgs) -> Result<&serde_json::Value, DomainError> {
    let args = req
        .args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| missing_delete_body_args(req))?;
    reject_unsupported_choice(
        args,
        "edit deleteBody",
        "scope",
        "SingleBody",
        "bodyIndex, bodies, or bodyKey",
    )?;
    Ok(args)
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = delete_body_args(req)?;
    if let Some(idx) = json_u64(args, "bodyIndex") {
        return wire_delete(doc, eval, idx as i64);
    }
    let key = resolve_delete_body_key(doc, eval, def, args)?;
    DeleteBodyDefinition::new(key)
        .map(PartFeatureDefinition::DeleteBody)
        .map_err(|e| wire_err("edit deleteBody", e))
}

fn resolve_delete_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    args: &serde_json::Value,
) -> Result<Vec<u8>, DomainError> {
    let Some(sel) = json_selector_str(args, "bodies")? else {
        return resolve_body_key(doc, eval, args);
    };
    if let PartFeatureDefinition::DeleteBody(d) = def
        && sel.trim() == format!("body:{}", d.source().0)
    {
        return Ok(d.key().to_vec());
    }
    let evaluated = eval.evaluate(doc)?;
    resolve_body_selector(&evaluated, sel, "bodies")
}
