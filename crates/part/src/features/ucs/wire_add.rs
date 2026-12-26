// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a UCS.
use super::KIND_UCS;
use crate::{
    feature::ucs::UcsDefinition,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
    },
};

pub(crate) const ARGS: ArgTable = ArgTable {
    list: &["origin", "xDirection", "yDirection"],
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
