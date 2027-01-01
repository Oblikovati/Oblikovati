// SPDX-License-Identifier: GPL-2.0-only
//! Proportional and direct CV-sculpt wire argument parsing deserializing canonical
//! `oblikovati_api::wire::featureargs::CvSculpt`, resolving `(FeatureId, ReferenceKey)`,
//! and recording in-place supersession refs (#4249, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{
        CvSculptOffset, CvSculptReach, SurfacingGeometryRef, SurfacingInputRefs,
        SurfacingOperation, local_cv_uvn_frame, resolve_work_plane_ref,
    },
    features::{
        wire_helpers::wire_err,
        wire_plane_ref::resolve_origin_or_work_plane,
        wire_surfacing_refs::{eval_length_expr, resolve_canonical_surface, single_body_refs},
        wire_surfacing_trim::plane_reference,
    },
    surfacing::{SymmetryPlane, cv_edit::ProportionalFalloff, primary_surfaces::NurbsSurfacePatch},
    vec3,
};
use oblikovati_api::wire::featureargs::{CvSculpt, CvSculptDelta, CvSculptFalloff, KIND_CV_SCULPT};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` (`cvSculpt`) using canonical `featureargs::CvSculpt`.
pub(super) fn parse_cv_sculpt_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(SurfacingOperation, SurfacingInputRefs), DomainError> {
    let args = serde_json::from_value::<CvSculpt>(p.clone());
    let args = args.map_err(|cause| wire_err(KIND_CV_SCULPT, cause))?;
    let (made_by, key) = (args.target_feature_id, args.target_face_key.as_str());
    let resolved = resolve_canonical_surface(doc, eval, made_by, key, "", KIND_CV_SCULPT)?;
    let offsets = collect_cv_offsets(doc, &args, &resolved.patch)?;
    let falloff = args.falloff.as_deref().map(|it| sculpt_reach(doc, it));
    let (symmetry, plane) = parse_symmetry(doc, &args.symmetry_work_plane_ref)?.unzip();
    let op = SurfacingOperation::CvSculpt {
        base_surface: resolved.patch,
        offsets,
        falloff: falloff.transpose()?,
        symmetry,
    };
    Ok((op, sculpt_refs(resolved.geom_ref, plane)))
}

fn sculpt_refs(
    surface: Option<SurfacingGeometryRef>,
    plane: Option<SurfacingGeometryRef>,
) -> SurfacingInputRefs {
    let mut refs = single_body_refs(surface);
    refs.face_refs.extend(plane);
    refs
}

/// The plane whose other side gets the same moves, and the reference that lets it follow a change.
fn parse_symmetry(
    doc: &PartDocument,
    raw: &str,
) -> Result<Option<(SymmetryPlane, SurfacingGeometryRef)>, DomainError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    let label = "cvSculpt.symmetryWorkPlaneRef";
    let reference = plane_reference(doc, resolve_origin_or_work_plane(doc, raw, label)?)?;
    let frame = resolve_work_plane_ref(&doc.to_eval_snapshot(), &reference);
    let plane = frame.and_then(|(origin, normal)| SymmetryPlane::new(origin, normal));
    let plane = plane.map_err(|cause| wire_err(label, cause))?;
    Ok(Some((plane, reference)))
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
) -> Result<Vec<CvSculptOffset>, DomainError> {
    let world_frame = parse_sculpt_frame(&args.frame)?;
    let deltas = args.deltas.as_deref().unwrap_or(&[]);
    let anchors: Vec<CvSculptOffset> = deltas
        .iter()
        .map(|d| delta_to_offset(doc, patch, d, world_frame))
        .collect::<Result<_, _>>()?;
    if anchors.is_empty() {
        return Err(wire_err(KIND_CV_SCULPT, "at least one CV delta in deltas"));
    }
    for moved in &anchors {
        resolve_anchor_cv(patch, moved.u_index, moved.v_index)?;
    }
    Ok(anchors)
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
    let delta_uvn = match world_frame {
        true => world_to_uvn(patch, u_index, v_index, raw)?,
        false => raw,
    };
    Ok(CvSculptOffset {
        u_index,
        v_index,
        delta_uvn,
        weight: delta.weight.as_deref().copied(),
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
    Ok(along_skew_axes(world, [u_tan, v_tan, normal]))
}

/// The parts of `world` along U, V and the normal. U and V are not always at a right angle, and
/// then the projections alone do not give the vector again.
fn along_skew_axes(world: [f64; 3], [u_tan, v_tan, normal]: [[f64; 3]; 3]) -> [f64; 3] {
    let shared = vec3::dot(u_tan, v_tan);
    let [on_u, on_v] = [u_tan, v_tan].map(|axis| vec3::dot(world, axis));
    let free = 1.0 - shared * shared;
    [
        (on_u - shared * on_v) / free,
        (on_v - shared * on_u) / free,
        vec3::dot(world, normal),
    ]
}

fn sculpt_reach(
    doc: &PartDocument,
    falloff: &CvSculptFalloff,
) -> Result<CvSculptReach, DomainError> {
    let radius = eval_length_expr(doc, &falloff.radius, "cvSculpt.falloff.radius")?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(wire_err(
            "cvSculpt.falloff.radius",
            format!("positive finite radius, got {radius:?}"),
        ));
    }
    let shape = parse_falloff_shape(&falloff.shape)?;
    Ok(CvSculptReach { radius, shape })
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

#[cfg(test)]
#[path = "wire_surfacing_cv_tests.rs"]
mod tests;
