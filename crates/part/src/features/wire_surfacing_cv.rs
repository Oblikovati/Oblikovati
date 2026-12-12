// SPDX-License-Identifier: GPL-2.0-only
//! Proportional and direct CV-sculpt wire argument parsing resolving `(FeatureId, ReferenceKey)`
//! and recording in-place supersession refs for `#4249` (`F02`) and `#4261`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{CvSculptOffset, SurfacingInputRefs, SurfacingOperation},
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{collect_refs, opt_name, resolve_surface_field},
    },
    surfacing::{cv_edit::ProportionalFalloff, primary_surfaces::NurbsSurfacePatch},
};
use oblikovati_api::wire::featureargs::{CvSculptDelta, KIND_CV_SCULPT};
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

/// Parse `features.add` (`cvSculpt`) resolving target surface via `(FeatureId, ReferenceKey)`.
pub(super) fn parse_cv_sculpt_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(Option<String>, SurfacingOperation, SurfacingInputRefs), DomainError> {
    let resolved = resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
        KIND_CV_SCULPT,
    )?;
    let offsets = collect_cv_offsets(p, &resolved.patch)?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([resolved.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::CvSculpt {
            base_surface: resolved.patch,
            offsets,
        },
        refs,
    ))
}

fn collect_cv_offsets(
    p: &Value,
    patch: &NurbsSurfacePatch,
) -> Result<Vec<CvSculptOffset>, DomainError> {
    let mut offsets = parse_explicit_offsets(p)?;
    if let Some(prop_val) = p.get("proportional").filter(|v| !v.is_null()) {
        let prop: ProportionalCvWireArgs = serde_json::from_value(prop_val.clone())
            .map_err(|e| wire_err("cvSculpt.proportional", e))?;
        offsets.extend(expand_proportional_offsets(patch, &prop)?);
    }
    if offsets.is_empty() {
        return Err(wire_err(
            KIND_CV_SCULPT,
            "at least one CV offset, delta, or proportional sculpt anchor",
        ));
    }
    Ok(offsets)
}

fn parse_explicit_offsets(p: &Value) -> Result<Vec<CvSculptOffset>, DomainError> {
    if let Some(arr) = p.get("offsets").filter(|v| !v.is_null()) {
        return serde_json::from_value(arr.clone()).map_err(|e| wire_err("cvSculpt.offsets", e));
    }
    let Some(arr) = p.get("deltas").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let deltas: Vec<CvSculptDelta> =
        serde_json::from_value(arr.clone()).map_err(|e| wire_err("cvSculpt.deltas", e))?;
    deltas.into_iter().map(delta_to_offset).collect()
}

fn delta_to_offset(delta: CvSculptDelta) -> Result<CvSculptOffset, DomainError> {
    let u_index = usize::try_from(delta.u).map_err(|_| {
        wire_err(
            "cvSculpt.deltas.u",
            format!("non-negative u, got {}", delta.u),
        )
    })?;
    let v_index = usize::try_from(delta.v).map_err(|_| {
        wire_err(
            "cvSculpt.deltas.v",
            format!("non-negative v, got {}", delta.v),
        )
    })?;
    Ok(CvSculptOffset {
        u_index,
        v_index,
        delta_uvn: delta.delta,
    })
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
    let anchor = resolve_anchor_cv(patch, prop)?;
    let mut out = Vec::new();
    for (u_index, row) in patch.cv_grid.iter().enumerate() {
        append_row_proportional_offsets(u_index, row, anchor, prop, &mut out);
    }
    Ok(out)
}

fn resolve_anchor_cv(
    patch: &NurbsSurfacePatch,
    prop: &ProportionalCvWireArgs,
) -> Result<[f64; 3], DomainError> {
    patch
        .cv_grid
        .get(prop.u_index)
        .and_then(|row| row.get(prop.v_index))
        .copied()
        .ok_or_else(|| {
            wire_err(
                "cvSculpt.proportional.anchor",
                format!("in-range CV ({}, {})", prop.u_index, prop.v_index),
            )
        })
}

fn append_row_proportional_offsets(
    u_index: usize,
    row: &[[f64; 3]],
    anchor: [f64; 3],
    prop: &ProportionalCvWireArgs,
    out: &mut Vec<CvSculptOffset>,
) {
    for (v_index, cv) in row.iter().enumerate() {
        let w = prop
            .falloff
            .weight(euclidean_distance(*cv, anchor), prop.radius);
        if w <= 0.0 {
            continue;
        }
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

fn euclidean_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}
