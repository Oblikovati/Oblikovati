// SPDX-License-Identifier: GPL-2.0-only
//! Proportional and direct CV-sculpt wire argument parsing for `#4249` (`F02`).

use crate::{
    feature::surfacing_feature::{CvSculptOffset, SurfacingOperation},
    features::wire_helpers::wire_err,
    surfacing::{cv_edit::ProportionalFalloff, primary_surfaces::NurbsSurfacePatch},
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProportionalCvWireArgs {
    u_index: usize,
    v_index: usize,
    delta_uvn: [f64; 3],
    radius: f64,
    #[serde(default)]
    falloff: ProportionalFalloff,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CvSculptWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    #[serde(default)]
    offsets: Vec<CvSculptOffset>,
    #[serde(default)]
    proportional: Option<ProportionalCvWireArgs>,
}

/// Parse `features.add` (`cvSculpt`) supporting both explicit UVN CV offsets and proportional falloff.
pub(super) fn parse_cv_sculpt_args(
    p: &Value,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: CvSculptWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("cvSculpt", e))?;
    let mut offsets = args.offsets;
    if let Some(prop) = args.proportional {
        let expanded = expand_proportional_offsets(&args.base_surface, &prop)?;
        offsets.extend(expanded);
    }
    if offsets.is_empty() {
        return Err(wire_err(
            "cvSculpt",
            "at least one CV offset or proportional sculpt anchor",
        ));
    }
    Ok((
        args.name,
        SurfacingOperation::CvSculpt {
            base_surface: args.base_surface,
            offsets,
        },
    ))
}

fn expand_proportional_offsets(
    patch: &NurbsSurfacePatch,
    prop: &ProportionalCvWireArgs,
) -> Result<Vec<CvSculptOffset>, DomainError> {
    if !prop.radius.is_finite() || prop.radius <= 0.0 {
        return Err(wire_err(
            "cvSculpt.proportional.radius",
            format!("positive finite radius, got {:?}", prop.radius),
        ));
    }
    let anchor = patch
        .cv_grid
        .get(prop.u_index)
        .and_then(|row| row.get(prop.v_index))
        .copied()
        .ok_or_else(|| {
            wire_err(
                "cvSculpt.proportional.anchor",
                format!("in-range CV ({}, {})", prop.u_index, prop.v_index),
            )
        })?;
    let mut out = Vec::new();
    for (u_index, row) in patch.cv_grid.iter().enumerate() {
        for (v_index, cv) in row.iter().enumerate() {
            let dist = euclidean_distance(*cv, anchor);
            let w = prop.falloff.weight(dist, prop.radius);
            if w > 0.0 {
                out.push(CvSculptOffset {
                    u_index,
                    v_index,
                    delta_uvn: [
                        prop.delta_uvn[0] * w,
                        prop.delta_uvn[1] * w,
                        prop.delta_uvn[2] * w,
                    ],
                });
            }
        }
    }
    Ok(out)
}

fn euclidean_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}
