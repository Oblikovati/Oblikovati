// SPDX-License-Identifier: GPL-2.0-only
//! Wire argument parsing and validation for `Pattern.Mirror` (`features.add`).

use super::unit_normal;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        mirror::{MirrorMode, MirrorRecipe, MirrorSolidOperation, select_solid_or_surface_bodies},
    },
    features::wire_helpers::{
        decode_base64_body_key, dto::resolve_body_selector, json_length_cm, resolve_body_key,
        wire_err,
    },
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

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
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    (origin, normal): ([f64; 3], [f64; 3]),
) -> Result<MirrorRecipe, DomainError> {
    reject_feature_mode_body_options(v)?;
    let sources = resolve_mirror_source_features(doc, eval, v)?;
    let recipe = MirrorRecipe::v1_features(sources, origin, normal);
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

fn resolve_mirror_source_features(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<FeatureId>, DomainError> {
    let mut sources = parse_source_feature_list(doc, v, "sourceFeatures", true)?;
    sources.extend(parse_source_feature_list(
        doc,
        v,
        "sourceFeatureIds",
        false,
    )?);
    if let Some(raw) = v.get("sources").filter(|val| !val.is_null()) {
        for tag in parse_selector_list(raw, "sources")? {
            sources.push(resolve_feature_selector(doc, eval, tag)?);
        }
    }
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

pub(super) fn build_solid_mirror_from_wire(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    plane: ([f64; 3], [f64; 3]),
) -> Result<MirrorRecipe, DomainError> {
    let bodies = resolve_mirror_body_keys(doc, eval, v)?;
    let solid_operation = parse_solid_operation(v)?;
    let remove_original = parse_remove_original(v)?;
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
    if let Some(raw) = v.get("sources").filter(|x| !x.is_null()) {
        let tags = parse_selector_list(raw, "sources")?;
        let ev = eval.evaluate(doc)?;
        let keys: Vec<Vec<u8>> = tags
            .iter()
            .map(|t| resolve_body_selector(&ev, t, "sources"))
            .collect::<Result<_, _>>()?;
        return split_primary_key(keys, "sources", "at least one body selector");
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

pub(super) fn parse_mirror_plane(
    doc: &PartDocument,
    v: &Value,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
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
    let numeric = trimmed
        .strip_prefix("feature:")
        .or_else(|| trimmed.strip_prefix("body:"))
        .unwrap_or(trimmed);
    if let Ok(id) = numeric.parse::<u64>()
        && doc.features().get(FeatureId(id)).is_ok()
    {
        return Ok(FeatureId(id));
    }
    doc.features()
        .features()
        .iter()
        .find(|f| f.name() == trimmed)
        .map(|f| f.id())
        .ok_or_else(|| wire_err("sources", format!("got {raw:?}; expected feature selector")))
}

fn resolve_body_slot_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &str,
) -> Result<FeatureId, DomainError> {
    let expected = "body/<index>";
    let rest = raw
        .trim()
        .strip_prefix("body/")
        .ok_or_else(|| wire_err("sources", format!("got {raw:?}; expected {expected}")))?;
    let idx = rest
        .parse::<usize>()
        .map_err(|_| wire_err("sources", format!("got {raw:?}; expected {expected}")))?;
    let ev = eval.evaluate(doc)?;
    let slot = ev.evaluation().ordered_body_slots().nth(idx);
    slot.map(|((id, _), _)| id).ok_or_else(|| {
        wire_err(
            "sources",
            format!("got {raw:?}; expected existing body slot"),
        )
    })
}
