// SPDX-License-Identifier: GPL-2.0-only
//! Wire argument parsing and validation for `Pattern.Mirror` (`features.add`).

use super::{panel::MirrorOptions, unit_normal};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        mirror::{MirrorMode, MirrorRecipe, MirrorSolidOperation, select_solid_or_surface_bodies},
    },
    features::feature_args::{source_features, vector_arg},
    features::pattern_args::host_options,
    features::wire_helpers::{
        decode_base64_body_key, dto::decode_wire_ref, resolve_body_key, wire_err,
    },
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

const EXPECTED_MODE: &str = "\"features\", \"body\", \"solid\", or \"\"";
const EXPECTED_BODY_KEYS: &str = "non-empty array of base64 body reference keys";
const BODY_ONLY_MSG: &str = "valid only in \"body\" mode";

pub(super) fn parse_mirror_mode(v: &Value) -> Result<MirrorMode, DomainError> {
    let Some(raw) = v.get("mode").filter(|val| !val.is_null()) else {
        return Ok(MirrorMode::Features);
    };
    let Some(text) = raw.as_str() else {
        return Err(wire_err(
            "mode",
            format!("got {raw}; expected {EXPECTED_MODE}"),
        ));
    };
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "features" => Ok(MirrorMode::Features),
        "body" | "solid" => Ok(MirrorMode::Solid),
        _ => Err(wire_err(
            "mode",
            format!("got {raw}; expected {EXPECTED_MODE}"),
        )),
    }
}

pub(super) fn build_feature_mirror_recipe(
    doc: &PartDocument,
    v: &Value,
    (origin, normal): ([f64; 3], [f64; 3]),
) -> Result<MirrorRecipe, DomainError> {
    reject_feature_mode_body_options(v)?;
    let sources = mirrored_features(doc, v)?;
    let mut recipe = MirrorRecipe::v1_features(sources, origin, normal);
    recipe.compute_method = host_options::<MirrorOptions>(v)?.compute_method;
    Ok(recipe)
}

fn reject_feature_mode_body_options(v: &Value) -> Result<(), DomainError> {
    reject_body_only_bool(v, "removeOriginal")?;
    reject_body_only_bool(v, "includeSurfaces")?;
    reject_body_only_operation(v)?;
    reject_body_only_surface_keys(v)?;
    for key in ["bodyKey", "bodyKeys", "bodyFeature"] {
        if let Some(raw) = v.get(key).filter(|val| !val.is_null()) {
            return Err(wire_err(key, format!("got {raw}; {BODY_ONLY_MSG}")));
        }
    }
    Ok(())
}

fn reject_body_only_bool(v: &Value, key: &str) -> Result<(), DomainError> {
    let Some(raw) = v.get(key).filter(|val| !val.is_null()) else {
        return Ok(());
    };
    if raw.as_bool() == Some(false) {
        return Ok(());
    }
    Err(wire_err(key, format!("got {raw}; {BODY_ONLY_MSG}")))
}

fn reject_body_only_operation(v: &Value) -> Result<(), DomainError> {
    let Some(raw) = v.get("operation").filter(|val| !val.is_null()) else {
        return Ok(());
    };
    if raw
        .as_str()
        .is_some_and(|s| matches!(s.trim(), "" | "newBody" | "NewSolid"))
    {
        return Ok(());
    }
    Err(wire_err("operation", format!("got {raw}; {BODY_ONLY_MSG}")))
}

fn reject_body_only_surface_keys(v: &Value) -> Result<(), DomainError> {
    let Some(raw) = v.get("includedSurfaceKeys").filter(|val| !val.is_null()) else {
        return Ok(());
    };
    if raw.as_array().is_some_and(Vec::is_empty) {
        return Ok(());
    }
    Err(wire_err(
        "includedSurfaceKeys",
        format!("got {raw}; {BODY_ONLY_MSG}"),
    ))
}

/// The identifiers of the contract have priority over the names, which can change.
fn mirrored_features(doc: &PartDocument, v: &Value) -> Result<Vec<FeatureId>, DomainError> {
    let ids = v.get("sourceFeatureIds").and_then(Value::as_array);
    match ids.filter(|ids| !ids.is_empty()) {
        Some(ids) => source_features(doc, &json!({ "sourceFeatures": ids })),
        None => source_features(doc, v),
    }
}

/// The plane of the mirror: a plane of the part, or a point and a normal.
pub(super) fn mirror_plane_args(v: &Value) -> Result<MirrorPlaneArgs, DomainError> {
    let vector = |key: &str| {
        let raw: Option<Vec<f64>> = serde_json::from_value(v.get(key).cloned().unwrap_or_default())
            .map_err(|_| wire_err(format!("mirror {key} {}", v[key]), "three finite numbers"))?;
        vector_arg(raw.filter(|raw| !raw.is_empty()), key)
    };
    let plane = v.get("workPlaneRef").and_then(Value::as_str);
    let plane = plane.map(str::trim).filter(|plane| !plane.is_empty());
    match (plane, vector("origin")?, vector("normal")?) {
        (Some(plane), _, _) => Ok(MirrorPlaneArgs::Reference(plane.to_owned())),
        (None, origin, Some(normal)) => {
            Ok(MirrorPlaneArgs::Frame(origin.unwrap_or_default(), normal))
        }
        (None, _, None) => Err(wire_err("mirror plane", "a workPlaneRef or a normal")),
    }
}

pub(super) enum MirrorPlaneArgs {
    Reference(String),
    Frame([f64; 3], [f64; 3]),
}

fn included_surfaces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<FeatureId>, DomainError> {
    let Some(raw) = v.get("includedSurfaceKeys").filter(|raw| !raw.is_null()) else {
        return Ok(Vec::new());
    };
    let keys: Vec<String> = serde_json::from_value(raw.clone())
        .map_err(|_| wire_err(format!("includedSurfaceKeys {raw}"), "surface body keys"))?;
    let part = eval.evaluate(doc)?;
    keys.iter()
        .map(|key| find_surface_feature_by_key(&part, key))
        .collect()
}

fn find_surface_feature_by_key(
    part: &crate::eval::EvaluatedPart,
    key: &str,
) -> Result<FeatureId, DomainError> {
    let bytes = decode_wire_ref(key, "includedSurfaceKeys")?;
    let (scope, guid) = (part.scope(), part.document_guid());
    part.evaluation()
        .ordered_body_slots()
        .find(|(_, b)| {
            b.is_surface() && b.body_reference_key(scope, guid).ok() == Some(bytes.as_slice())
        })
        .map(|((feature, _), _)| feature)
        .ok_or_else(|| wire_err(format!("includedSurfaceKeys {key:?}"), "surface body keys"))
}

pub(super) fn build_solid_mirror_from_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    plane: ([f64; 3], [f64; 3]),
) -> Result<MirrorRecipe, DomainError> {
    let bodies = resolve_mirror_body_keys(doc, eval, v)?;
    let solid_operation = parse_solid_operation(v)?;
    let remove_original = parse_remove_original(v)?;
    let included_surfaces = included_surfaces(doc, eval, v)?;
    let recipe = build_solid_mirror_recipe(bodies, plane, solid_operation, remove_original);
    Ok(MirrorRecipe {
        included_surfaces,
        ..recipe
    })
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
        .map(|item| decode_base64_body_key(item, "bodyKeys"))
        .collect::<Result<_, _>>()?;
    split_primary_key(keys, "bodyKeys", &err)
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

fn parse_remove_original(v: &Value) -> Result<bool, DomainError> {
    let Some(raw) = v.get("removeOriginal").filter(|x| !x.is_null()) else {
        return Ok(false);
    };
    raw.as_bool()
        .ok_or_else(|| wire_err("removeOriginal", format!("got {raw}; expected boolean")))
}

pub(super) fn format_custom_mirror_plane(origin: [f64; 3], normal: [f64; 3]) -> String {
    let n = unit_normal(normal);
    if crate::vec3::norm(origin) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        let align = 1.0 - crate::tolerances::DIRECTION_TOL;
        if n[2].abs() >= align {
            return "origin/plane/xy".into();
        }
        if n[1].abs() >= align {
            return "origin/plane/xz".into();
        }
        if n[0].abs() >= align {
            return "origin/plane/yz".into();
        }
    }
    format!(
        "custom:{},{},{}:{},{},{}",
        origin[0], origin[1], origin[2], n[0], n[1], n[2]
    )
}

pub(super) type PlaneFrame = ([f64; 3], [f64; 3]);

pub(super) fn parse_custom_mirror_plane(raw: &str) -> Result<Option<PlaneFrame>, DomainError> {
    let Some(rest) = raw.trim().strip_prefix("custom:") else {
        return Ok(None);
    };
    let (o_raw, n_raw) = rest
        .split_once(':')
        .ok_or_else(|| wire_err(format!("mirror_plane {raw:?}"), "custom:ox,oy,oz:nx,ny,nz"))?;
    let origin = parse_csv_vec3(o_raw, raw)?;
    let normal = parse_csv_vec3(n_raw, raw)?;
    if crate::vec3::norm(normal) <= crate::tolerances::DIRECTION_TOL {
        return Err(wire_err(
            format!("mirror_plane {raw:?}"),
            "non-zero plane normal",
        ));
    }
    Ok(Some((origin, normal)))
}

fn parse_csv_f64(tok: &str, raw: &str) -> Result<f64, DomainError> {
    tok.trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| wire_err(format!("mirror_plane {raw:?}"), "custom:ox,oy,oz:nx,ny,nz"))
}

fn parse_csv_vec3(part: &str, raw: &str) -> Result<[f64; 3], DomainError> {
    let vals: Vec<f64> = part
        .split(',')
        .map(|tok| parse_csv_f64(tok, raw))
        .collect::<Result<_, _>>()?;
    <[f64; 3]>::try_from(vals)
        .map_err(|_| wire_err(format!("mirror_plane {raw:?}"), "custom:ox,oy,oz:nx,ny,nz"))
}

pub(super) fn parse_selector_list<'a>(
    val: &'a Value,
    field: &str,
) -> Result<Vec<&'a str>, DomainError> {
    if let Some(s) = val.as_str() {
        return Ok(vec![s]);
    }
    let bad = |v: &Value| wire_err(field, format!("got {v}; expected selector string(s)"));
    let arr = val.as_array().ok_or_else(|| bad(val))?;
    let tags: Vec<&str> = arr
        .iter()
        .map(|i| i.as_str().ok_or_else(|| bad(i)))
        .collect::<Result<_, _>>()?;
    if tags.is_empty() {
        return Err(wire_err(field, "got []; expected at least one selector"));
    }
    Ok(tags)
}

pub(super) fn resolve_feature_selector(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &str,
) -> Result<FeatureId, DomainError> {
    let trimmed = raw.trim();
    if trimmed.starts_with("body/") {
        return resolve_body_slot_feature(doc, eval, trimmed);
    }
    if let Some(id) = parse_feature_id_selector(doc, trimmed) {
        return Ok(id);
    }
    doc.features()
        .features()
        .iter()
        .find(|f| f.name() == trimmed)
        .map(|f| f.id())
        .ok_or_else(|| wire_err("sources", format!("got {raw:?}; expected feature selector")))
}

fn parse_feature_id_selector(doc: &PartDocument, trimmed: &str) -> Option<FeatureId> {
    let numeric = trimmed
        .strip_prefix("feature:")
        .or_else(|| trimmed.strip_prefix("body:"))
        .unwrap_or(trimmed);
    let id = numeric.parse::<u64>().ok().map(FeatureId)?;
    doc.features().get(id).ok().map(|_| id)
}

fn resolve_body_slot_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &str,
) -> Result<FeatureId, DomainError> {
    let err = |exp| wire_err("sources", format!("got {raw:?}; expected {exp}"));
    let idx: usize = raw
        .trim()
        .strip_prefix("body/")
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| err("body/<index>"))?;
    eval.evaluate(doc)?
        .evaluation()
        .ordered_body_slots()
        .nth(idx)
        .map(|((id, _), _)| id)
        .ok_or_else(|| err("existing body slot"))
}
