// SPDX-License-Identifier: GPL-2.0-only
//! Proportional and direct CV-sculpt wire argument parsing deserializing canonical
//! `oblikovati_api::wire::featureargs::CvSculpt`, resolving `(FeatureId, ReferenceKey)`,
//! and recording in-place supersession refs (#4249, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{
        CvSculptOffset, SurfacingInputRefs, SurfacingOperation, local_cv_uvn_frame,
    },
    features::{
        feature_args::refuse_unused,
        wire_helpers::wire_err,
        wire_surfacing_refs::{eval_length_expr, resolve_canonical_surface, single_body_refs},
    },
    surfacing::{cv_edit::ProportionalFalloff, primary_surfaces::NurbsSurfacePatch},
    vec3,
};
use oblikovati_api::wire::featureargs::{CvSculpt, CvSculptDelta, CvSculptFalloff, KIND_CV_SCULPT};
use oblikovati_foundation::DomainError;
use serde_json::Value;

fn refuse_unused_sculpt_args(args: &CvSculpt) -> Result<(), DomainError> {
    let deltas = args.deltas.as_deref().unwrap_or_default();
    let unused = [
        (
            "symmetryWorkPlaneRef",
            !args.symmetry_work_plane_ref.is_empty(),
        ),
        ("weight", deltas.iter().any(|moved| moved.weight.is_some())),
    ];
    refuse_unused(KIND_CV_SCULPT, &unused)
}

/// Parse `features.add` (`cvSculpt`) using canonical `featureargs::CvSculpt`.
pub(super) fn parse_cv_sculpt_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(SurfacingOperation, SurfacingInputRefs), DomainError> {
    let args: CvSculpt =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_CV_SCULPT, e))?;
    refuse_unused_sculpt_args(&args)?;
    let world_frame = parse_sculpt_frame(&args.frame)?;
    let (fid, fkey) = (args.target_feature_id, args.target_face_key.as_str());
    let resolved = resolve_canonical_surface(doc, eval, fid, fkey, "", KIND_CV_SCULPT)?;
    let offsets = collect_cv_offsets(doc, &args, &resolved.patch, world_frame)?;
    let op = SurfacingOperation::CvSculpt {
        base_surface: resolved.patch,
        offsets,
    };
    Ok((op, single_body_refs(resolved.geom_ref)))
}

fn parse_sculpt_frame(raw: &str) -> Result<bool, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "uvn" => Ok(false),
        "world" => Ok(true),
        other => Err(wire_err(
            "cvSculpt.frame",
            format!("uvn|world, got {other:?}"),
        )),
    }
}

fn collect_cv_offsets(
    doc: &PartDocument,
    args: &CvSculpt,
    patch: &NurbsSurfacePatch,
    world_frame: bool,
) -> Result<Vec<CvSculptOffset>, DomainError> {
    let deltas = args.deltas.as_deref().unwrap_or(&[]);
    let anchors: Vec<CvSculptOffset> = deltas
        .iter()
        .map(|d| delta_to_offset(doc, patch, d, world_frame))
        .collect::<Result<_, _>>()?;
    if anchors.is_empty() {
        return Err(wire_err(KIND_CV_SCULPT, "at least one CV delta in deltas"));
    }
    let Some(falloff) = args.falloff.as_deref() else {
        return Ok(anchors);
    };
    expand_falloff_offsets(doc, patch, &anchors, falloff)
}

fn delta_to_offset(
    doc: &PartDocument,
    patch: &NurbsSurfacePatch,
    delta: &CvSculptDelta,
    world_frame: bool,
) -> Result<CvSculptOffset, DomainError> {
    let u_index = parse_cv_index(delta.u, "cvSculpt.deltas.u")?;
    let v_index = parse_cv_index(delta.v, "cvSculpt.deltas.v")?;
    let raw = resolve_delta_vector(doc, delta)?;
    let delta_uvn = if world_frame {
        world_to_uvn(patch, u_index, v_index, raw)?
    } else {
        raw
    };
    Ok(CvSculptOffset {
        u_index,
        v_index,
        delta_uvn,
    })
}

fn parse_cv_index(raw: i64, label: &str) -> Result<usize, DomainError> {
    usize::try_from(raw).map_err(|_| wire_err(label, format!("non-negative index, got {raw}")))
}

fn resolve_delta_vector(
    doc: &PartDocument,
    delta: &CvSculptDelta,
) -> Result<[f64; 3], DomainError> {
    let mut out = delta.delta;
    for (k, expr) in delta.delta_expr.iter().enumerate() {
        if !expr.trim().is_empty() {
            out[k] = eval_length_expr(doc, expr, "cvSculpt.deltas.deltaExpr")?;
        }
    }
    if out.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            "cvSculpt.deltas.delta",
            format!("finite vector, got {out:?}"),
        ));
    }
    Ok(out)
}

fn world_to_uvn(
    patch: &NurbsSurfacePatch,
    u_index: usize,
    v_index: usize,
    world: [f64; 3],
) -> Result<[f64; 3], DomainError> {
    let _ = resolve_anchor_cv(patch, u_index, v_index)?;
    let (u_tan, v_tan, normal) = local_cv_uvn_frame(patch, u_index, v_index);
    Ok([
        vec3::dot(world, u_tan),
        vec3::dot(world, v_tan),
        vec3::dot(world, normal),
    ])
}

fn expand_falloff_offsets(
    doc: &PartDocument,
    patch: &NurbsSurfacePatch,
    anchors: &[CvSculptOffset],
    falloff: &CvSculptFalloff,
) -> Result<Vec<CvSculptOffset>, DomainError> {
    let radius = eval_length_expr(doc, &falloff.radius, "cvSculpt.falloff.radius")?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(wire_err(
            "cvSculpt.falloff.radius",
            format!("positive finite radius, got {radius:?}"),
        ));
    }
    let shape = parse_falloff_shape(&falloff.shape)?;
    let mut out = Vec::new();
    for anchor in anchors {
        expand_single_anchor(patch, anchor, radius, shape, &mut out)?;
    }
    Ok(out)
}

fn parse_falloff_shape(raw: &str) -> Result<ProportionalFalloff, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "linear" => Ok(ProportionalFalloff::Linear),
        "smooth" => Ok(ProportionalFalloff::Smooth),
        "gaussian" | "bell" => Ok(ProportionalFalloff::Bell),
        other => Err(wire_err(
            "cvSculpt.falloff.shape",
            format!("linear|smooth|gaussian|bell, got {other:?}"),
        )),
    }
}

fn expand_single_anchor(
    patch: &NurbsSurfacePatch,
    anchor: &CvSculptOffset,
    radius: f64,
    shape: ProportionalFalloff,
    out: &mut Vec<CvSculptOffset>,
) -> Result<(), DomainError> {
    let origin = resolve_anchor_cv(patch, anchor.u_index, anchor.v_index)?;
    for (u_index, row) in patch.cv_grid.iter().enumerate() {
        append_row_falloff(u_index, row, origin, anchor.delta_uvn, radius, shape, out);
    }
    Ok(())
}

fn resolve_anchor_cv(
    patch: &NurbsSurfacePatch,
    u_index: usize,
    v_index: usize,
) -> Result<[f64; 3], DomainError> {
    patch
        .cv_grid
        .get(u_index)
        .and_then(|row| row.get(v_index))
        .copied()
        .ok_or_else(|| {
            wire_err(
                "cvSculpt.falloff.anchor",
                format!("in-range CV ({u_index}, {v_index})"),
            )
        })
}

fn append_row_falloff(
    u_index: usize,
    row: &[[f64; 3]],
    origin: [f64; 3],
    delta_uvn: [f64; 3],
    radius: f64,
    shape: ProportionalFalloff,
    out: &mut Vec<CvSculptOffset>,
) {
    for (v_index, cv) in row.iter().enumerate() {
        let w = shape.weight(vec3::dist(*cv, origin), radius);
        if w > 0.0 {
            out.push(CvSculptOffset {
                u_index,
                v_index,
                delta_uvn: vec3::scale(delta_uvn, w),
            });
        }
    }
}
