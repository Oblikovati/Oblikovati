// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Mirror` (alias `"MIR"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        mirror::{
            MirrorDefinition, MirrorMode, MirrorRecipe, MirrorSolidOperation,
            select_solid_or_surface_bodies,
        },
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
    let plane = parse_mirror_plane(doc, v)?;
    let recipe = match parse_mirror_mode(v)? {
        MirrorMode::Features => build_feature_mirror_recipe(doc, v, plane)?,
        MirrorMode::Solid => build_solid_mirror_from_wire(doc, eval, v, plane)?,
    };
    let def = MirrorDefinition::new(recipe).map_err(|e| wire_err("mirror", e))?;
    Ok((
        json_name(v, "Mirror"),
        PartFeatureDefinition::Mirror(Box::new(def)),
    ))
}

const EXPECTED_MODE: &str = "\"features\" or \"body\"";
const EXPECTED_BODY_KEYS: &str = "non-empty array of base64 body reference keys";

fn parse_mirror_mode(v: &Value) -> Result<MirrorMode, DomainError> {
    let Some(raw) = v.get("mode").filter(|val| !val.is_null()) else {
        return Ok(MirrorMode::Solid);
    };
    let Some(text) = raw.as_str() else {
        return Err(wire_err(
            "mode",
            format!("got {raw}; expected {EXPECTED_MODE}"),
        ));
    };
    match text.trim().to_ascii_lowercase().as_str() {
        "body" | "solid" => Ok(MirrorMode::Solid),
        "features" => Ok(MirrorMode::Features),
        _ => Err(wire_err(
            "mode",
            format!("got {raw}; expected {EXPECTED_MODE}"),
        )),
    }
}

fn build_feature_mirror_recipe(
    doc: &PartDocument,
    v: &Value,
    (origin, normal): ([f64; 3], [f64; 3]),
) -> Result<MirrorRecipe, DomainError> {
    let sources = resolve_mirror_source_features(doc, v)?;
    Ok(MirrorRecipe::v1_features(sources, origin, normal))
}

fn resolve_mirror_source_features(
    doc: &PartDocument,
    v: &Value,
) -> Result<Vec<FeatureId>, DomainError> {
    let mut sources = parse_source_feature_list(doc, v, "sourceFeatures", true)?;
    sources.extend(parse_source_feature_list(
        doc,
        v,
        "sourceFeatureIds",
        false,
    )?);
    if sources.is_empty() {
        return Err(wire_err(
            "sourceFeatures",
            "got []; expected at least one existing feature name or numeric id",
        ));
    }
    Ok(sources)
}

fn parse_source_feature_list(
    doc: &PartDocument,
    v: &Value,
    key: &str,
    allow_names: bool,
) -> Result<Vec<FeatureId>, DomainError> {
    let Some(raw) = v.get(key).filter(|val| !val.is_null()) else {
        return Ok(Vec::new());
    };
    let arr = raw.as_array().ok_or_else(|| {
        wire_err(
            key,
            format!("got {raw}; expected array of feature names or numeric IDs"),
        )
    })?;
    arr.iter()
        .map(|item| resolve_one_source_feature(doc, key, item, allow_names))
        .collect()
}

fn resolve_one_source_feature(
    doc: &PartDocument,
    key: &str,
    item: &Value,
    allow_names: bool,
) -> Result<FeatureId, DomainError> {
    if let Some(id) = item.as_u64() {
        return find_feature_by_id(doc, key, FeatureId(id));
    }
    if allow_names && let Some(name) = item.as_str() {
        return find_feature_by_name(doc, key, name);
    }
    Err(wire_err(
        key,
        format!("got {item}; expected existing feature name or numeric feature id"),
    ))
}

fn find_feature_by_id(
    doc: &PartDocument,
    key: &str,
    id: FeatureId,
) -> Result<FeatureId, DomainError> {
    doc.features()
        .features()
        .iter()
        .find(|f| f.id() == id)
        .map(|f| f.id())
        .ok_or_else(|| {
            wire_err(
                key,
                format!("got {}; expected an existing feature id", id.0),
            )
        })
}

fn find_feature_by_name(
    doc: &PartDocument,
    key: &str,
    name: &str,
) -> Result<FeatureId, DomainError> {
    doc.features()
        .features()
        .iter()
        .find(|f| f.name() == name)
        .map(|f| f.id())
        .ok_or_else(|| {
            wire_err(
                key,
                format!("got {name:?}; expected an existing feature name"),
            )
        })
}

fn build_solid_mirror_from_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    plane: ([f64; 3], [f64; 3]),
) -> Result<MirrorRecipe, DomainError> {
    let bodies = resolve_mirror_body_keys(doc, eval, v)?;
    let solid_operation = parse_solid_operation(v)?;
    let remove_original = json_bool(v, "removeOriginal").unwrap_or(false);
    Ok(build_solid_mirror_recipe(
        bodies,
        plane,
        solid_operation,
        remove_original,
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
    if let Some(raw) = v.get("bodyKeys").filter(|x| !x.is_null()) {
        return decode_body_key_array(raw);
    }
    let has_single = v.get("bodyKey").is_some_and(|x| !x.is_null())
        || v.get("bodyFeature").is_some_and(|x| !x.is_null());
    if has_single {
        return Ok((resolve_body_key(doc, eval, v)?, Vec::new()));
    }
    collect_all_evaluated_body_keys(doc, eval)
}

fn decode_body_key_array(raw: &Value) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    let err = format!("got {raw}; expected {EXPECTED_BODY_KEYS}");
    let arr = raw.as_array().ok_or_else(|| wire_err("bodyKeys", &err))?;
    let keys: Vec<Vec<u8>> = arr
        .iter()
        .map(decode_one_body_key)
        .collect::<Result<_, _>>()?;
    split_primary_key(keys, "bodyKeys", &err)
}

fn decode_one_body_key(item: &Value) -> Result<Vec<u8>, DomainError> {
    let text = item.as_str().ok_or_else(|| {
        wire_err(
            "bodyKeys",
            format!("got {item}; expected {EXPECTED_BODY_KEYS}"),
        )
    })?;
    STANDARD.decode(text).map_err(|e| {
        wire_err(
            "bodyKeys",
            format!("got {item} ({e}); expected {EXPECTED_BODY_KEYS}"),
        )
    })
}

fn collect_all_evaluated_body_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let ordered: Vec<_> = evaluated.evaluation().ordered_bodies().collect();
    let keys = select_solid_or_surface_bodies(&ordered, |b| b.is_surface())
        .into_iter()
        .map(|body| {
            body.body_reference_key(evaluated.scope(), evaluated.document_guid())
                .map(<[u8]>::to_vec)
                .map_err(|e| wire_err("mirror", e))
        })
        .collect::<Result<Vec<_>, _>>()?;
    split_primary_key(
        keys,
        "mirror",
        "got 0 bodies; expected at least one active body to mirror",
    )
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
    let has_normal = v.get("normal").is_some_and(|val| !val.is_null());
    let origin = match json_opt_vec3(v, "origin")? {
        Some(o) => o,
        None if has_normal => [0.0, 0.0, 0.0],
        None => [json_length_cm(doc, v, "planeX", 6.0)?, 0.0, 0.0],
    };
    Ok((origin, normal))
}

fn json_opt_vec3(v: &Value, key: &str) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(raw) = v.get(key).filter(|val| !val.is_null()) else {
        return Ok(None);
    };
    let arr = raw.as_array().ok_or_else(|| {
        wire_err(
            key,
            format!("got {raw}; expected array of 3 finite numbers"),
        )
    })?;
    let vals = parse_finite_coords(arr, key)?;
    let len = vals.len();
    let vec3 = <[f64; 3]>::try_from(vals).map_err(|_| {
        wire_err(
            key,
            format!("got {len} coordinates ({raw}); expected 3 finite coordinates"),
        )
    })?;
    Ok(Some(vec3))
}

fn parse_finite_coords(arr: &[Value], key: &str) -> Result<Vec<f64>, DomainError> {
    arr.iter()
        .map(|item| {
            item.as_f64()
                .filter(|n| n.is_finite())
                .ok_or_else(|| wire_err(key, format!("got {item}; expected finite coordinate")))
        })
        .collect()
}

fn parse_solid_operation(v: &Value) -> Result<MirrorSolidOperation, DomainError> {
    let Some(raw) = v.get("operation").filter(|x| !x.is_null()) else {
        return Ok(MirrorSolidOperation::NewSolid);
    };
    let text = raw.as_str().ok_or_else(|| {
        wire_err(
            "operation",
            format!("got {raw}; expected \"newBody\", \"newSolid\", \"new\", or \"join\""),
        )
    })?;
    MirrorSolidOperation::from_wire(text).map_err(|e| wire_err("operation", e))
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
