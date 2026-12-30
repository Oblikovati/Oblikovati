// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a UCS.
use super::KIND_UCS;
use crate::{
    feature::ucs::{UcsDefinition, UcsPoint, UcsPoints},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        datum_refs::vertex_link,
        panel_input::point_of_text,
        spec::prelude::*,
    },
    vec3,
};

pub(crate) const ARGS: ArgTable = ArgTable {
    list: &["origin", "xDirection", "yDirection"],
    text: &["originPoint", "xPoint", "yPoint"],
    ..NO_ARGS
};

/// Add a coordinate system. The Y direction only tells the side of the X axis where Y is.
pub(crate) fn wire_add(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let origin = vector(v, "origin", [0.0; 3])?;
    let x = vector(v, "xDirection", [1.0, 0.0, 0.0])?;
    let y = vector(v, "yDirection", [0.0, 1.0, 0.0])?;
    let ucs = UcsDefinition::new(origin, x, y, None, true);
    let ucs = ucs.map_err(|cause| wire_err(KIND_UCS, cause))?;
    let ucs = match followed_points(v, origin)? {
        Some(points) => UcsDefinition::following(points, ucs.resolved()),
        None => ucs,
    };
    let definition = PartFeatureDefinition::Ucs(Box::new(ucs));
    Ok((json_name(v, "UCS"), definition))
}

fn vector(v: &Value, key: &str, default: [f64; 3]) -> Result<[f64; 3], DomainError> {
    let Some(raw) = v.get(key).filter(|raw| !raw.is_null()) else {
        return Ok(default);
    };
    let vector = serde_json::from_value(raw.clone());
    vector.map_err(|_| wire_err(format!("{KIND_UCS} {key} {raw}"), "three numbers"))
}

/// The three points, when the system must follow one of them or more.
fn followed_points(v: &Value, origin: [f64; 3]) -> Result<Option<UcsPoints>, DomainError> {
    let toward = |key: &str| -> Result<Option<UcsPoint>, DomainError> {
        let end = |step: [f64; 3]| UcsPoint::At(vec3::add(origin, step));
        match v[key].is_array() {
            true => vector(v, key, [0.0; 3]).map(|step| Some(end(step))),
            false => Ok(None),
        }
    };
    let points = UcsPoints {
        origin: followed(v, "originPoint")?.or(Some(UcsPoint::At(origin))),
        on_x: followed(v, "xPoint")?.or(toward("xDirection")?),
        on_y_side: followed(v, "yPoint")?.or(toward("yDirection")?),
    };
    let all = [&points.origin, &points.on_x, &points.on_y_side];
    let moves = all
        .iter()
        .any(|point| matches!(point, Some(UcsPoint::On(_))));
    Ok(moves.then_some(points))
}

fn followed(v: &Value, key: &str) -> Result<Option<UcsPoint>, DomainError> {
    let Some(text) = v[key].as_str().map(str::trim).filter(|it| !it.is_empty()) else {
        return Ok(None);
    };
    let link = || vertex_link(text).map(UcsPoint::On);
    let point = point_of_text(text).map_or_else(link, |at| Ok(UcsPoint::At(at)));
    point.map(Some)
}
