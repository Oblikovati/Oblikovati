// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Mirror` (alias `"MIR"`).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        mirror::{MirrorDefinition, MirrorMode, MirrorRecipe, MirrorSolidOperation},
        part::PartFeatureDefinition,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
        },
        wire_helpers::{
            first_scalar_f64, json_bool, json_length_cm, json_name, resolve_body_key, scalar,
            wire_err,
        },
    },
    kernel::NamedSolid,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Mirror feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Mirror feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Mirror feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "mirror_plane",
        label: "Mirror Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Mirror Mode",
        options: &["Features", "Solid"],
        default_selected: "Solid",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Solid Output",
        options: &["NewSolid", "Join"],
        default_selected: "NewSolid",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "mirror",
    title: "Mirror",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Mirror",
        label: "Mirror",
        tab: "3D Model",
        category: "Pattern",
        alias: "MIR",
        primary_word: "MIRRORBODY",
        aliases: &["MIRROR"],
        syntax: "MIRRORBODY (body) (plane) [Features|Solid] [NewSolid|Join]",
        prompt: "Select solid or features and mirror plane",
        options: &["Features", "Solid", "NewSolid", "Join"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let bodies = resolve_mirror_body_keys(doc, eval, v)?;
    let plane = parse_mirror_plane(doc, v)?;
    let solid_operation = parse_solid_operation(v)?;
    let remove_original = json_bool(v, "removeOriginal").unwrap_or(false);
    let recipe = build_solid_mirror_recipe(bodies, plane, solid_operation, remove_original);
    let def = MirrorDefinition::new(recipe).map_err(|e| wire_err("mirror", e))?;
    Ok((
        json_name(v, "Mirror"),
        PartFeatureDefinition::Mirror(Box::new(def)),
    ))
}

fn build_solid_mirror_recipe(
    (primary, additional): (Vec<u8>, Vec<Vec<u8>>),
    (origin, normal): ([f64; 3], [f64; 3]),
    solid_operation: MirrorSolidOperation,
    remove_original: bool,
) -> MirrorRecipe {
    MirrorRecipe {
        version: 2,
        mode: MirrorMode::Solid,
        target_body: Some(primary),
        additional_target_bodies: additional,
        remove_original,
        solid_operation,
        ..MirrorRecipe::v1_features(Vec::new(), origin, normal)
    }
}

fn resolve_mirror_body_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    if let Some(arr) = v.get("bodyKeys").and_then(Value::as_array) {
        return decode_body_key_array(arr);
    }
    if v.get("bodyKey").is_some() || v.get("bodyFeature").is_some() {
        return Ok((resolve_body_key(doc, eval, v)?, Vec::new()));
    }
    collect_all_evaluated_body_keys(doc, eval)
}

fn decode_body_key_array(arr: &[Value]) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    let keys: Vec<Vec<u8>> = arr
        .iter()
        .map(|item| {
            let raw = item
                .as_str()
                .ok_or_else(|| wire_err("bodyKeys", "base64 body reference key"))?;
            STANDARD.decode(raw).map_err(|e| wire_err("bodyKeys", e))
        })
        .collect::<Result<_, _>>()?;
    split_primary_key(keys, "bodyKeys", "at least one body reference key")
}

fn collect_all_evaluated_body_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let keys = select_mirror_bodies(&evaluated)
        .into_iter()
        .map(|body| {
            body.body_reference_key(evaluated.scope(), evaluated.document_guid())
                .map(<[u8]>::to_vec)
                .map_err(|e| wire_err("mirror", e))
        })
        .collect::<Result<Vec<_>, _>>()?;
    split_primary_key(keys, "mirror", "at least one active body to mirror")
}

fn select_mirror_bodies(evaluated: &EvaluatedPart) -> Vec<&NamedSolid> {
    let solids: Vec<_> = evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .collect();
    if solids.is_empty() {
        return evaluated.evaluation().ordered_bodies().collect();
    }
    solids
}

fn split_primary_key(
    mut keys: Vec<Vec<u8>>,
    field: &str,
    expected: &str,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    if keys.is_empty() {
        return Err(wire_err(field, expected));
    }
    let primary = keys.remove(0);
    Ok((primary, keys))
}

fn parse_mirror_plane(doc: &PartDocument, v: &Value) -> Result<([f64; 3], [f64; 3]), DomainError> {
    let normal = json_opt_vec3(v, "normal")?.unwrap_or([1.0, 0.0, 0.0]);
    let origin = match json_opt_vec3(v, "origin")? {
        Some(o) => o,
        None if v.get("normal").is_some() => [0.0, 0.0, 0.0],
        None => [json_length_cm(doc, v, "planeX", 6.0)?, 0.0, 0.0],
    };
    Ok((origin, normal))
}

fn json_opt_vec3(v: &Value, key: &str) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(raw) = v.get(key).filter(|val| !val.is_null()) else {
        return Ok(None);
    };
    let arr = raw
        .as_array()
        .ok_or_else(|| wire_err(key, "array of 3 finite numbers"))?;
    let vals = parse_finite_coords(arr, key)?;
    let vec3 = <[f64; 3]>::try_from(vals).map_err(|_| wire_err(key, "3 finite coordinates"))?;
    Ok(Some(vec3))
}

fn parse_finite_coords(arr: &[Value], key: &str) -> Result<Vec<f64>, DomainError> {
    arr.iter()
        .map(|item| {
            item.as_f64()
                .filter(|n| n.is_finite())
                .ok_or_else(|| wire_err(key, "finite coordinate"))
        })
        .collect()
}

fn parse_solid_operation(v: &Value) -> Result<MirrorSolidOperation, DomainError> {
    match v
        .get("operation")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
    {
        "" | "newBody" | "newSolid" | "NewSolid" => Ok(MirrorSolidOperation::NewSolid),
        "join" | "Join" => Ok(MirrorSolidOperation::Join),
        other => Err(wire_err(
            "operation",
            format!("newBody or join, got {other:?}"),
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Mirror(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let plane = r
        .plane_ref
        .as_ref()
        .map_or_else(|| format!("plane:{:?}", r.origin), |p| format!("{p:?}"));
    let (mode, op) = mirror_labels(r.mode, r.solid_operation);
    panel_map([
        ("sources", sel_val(mirror_source_tags(d))),
        ("mirror_plane", sel_val(vec![plane])),
        ("mode", PanelValue::Choice(mode.into())),
        ("operation", PanelValue::Choice(op.into())),
    ])
}

fn mirror_labels(mode: MirrorMode, op: MirrorSolidOperation) -> (&'static str, &'static str) {
    let m = if mode == MirrorMode::Features {
        "Features"
    } else {
        "Solid"
    };
    let o = if op == MirrorSolidOperation::Join {
        "Join"
    } else {
        "NewSolid"
    };
    (m, o)
}

fn mirror_source_tags(d: &MirrorDefinition) -> Vec<String> {
    let r = d.recipe();
    if r.sources.is_empty() {
        let sources = d.solid_body_sources();
        if sources.is_empty() {
            return vec!["body:0".into()];
        }
        return sources.iter().map(|id| format!("body:{}", id.0)).collect();
    }
    r.sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect()
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Mirror(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    let offset = crate::vec3::dot(r.origin, unit_normal(r.normal));
    vec![scalar(0, "Plane Offset", "cm", offset)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Mirror(d) = def else {
        return Err(wire_err("edit mirror", "Mirror definition"));
    };
    let offset = first_scalar_f64(req)?;
    let mut recipe = d.recipe().clone();
    let n = unit_normal(recipe.normal);
    recipe.origin = [n[0] * offset, n[1] * offset, n[2] * offset];
    let updated = MirrorDefinition::new(recipe).map_err(|e| wire_err("edit mirror", e))?;
    Ok(PartFeatureDefinition::Mirror(Box::new(updated)))
}

fn unit_normal(normal: [f64; 3]) -> [f64; 3] {
    let len = crate::vec3::norm(normal);
    if len > crate::tolerances::DIRECTION_TOL {
        return [normal[0] / len, normal[1] / len, normal[2] / len];
    }
    [1.0, 0.0, 0.0]
}
