// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F06 surface trim (`trim`) and extend (`extend`) deserializing
//! `oblikovati_api::wire::featureargs::{Trim, Extend}` (#4253, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        hole::HoleOriginPlane,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfaceTrimTool, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_plane_ref::{ResolvedPlaneRef, resolve_origin_or_work_plane},
        wire_surfacing_refs::{
            ResolvedSurfaceInput, collect_refs, eval_length_expr, finalize_with_refs,
            parse_vec3_slice, resolve_canonical_surface, resolve_curve_input,
            resolve_sketch_curve_input, single_body_refs,
        },
        wire_surfacing_selected::resolve_latest_surface_input,
    },
    kernel::body_queries::hex_key,
    surfacing::{
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};
use oblikovati_api::wire::featureargs::{Extend, KIND_EXTEND, KIND_TRIM, SurfacingEntityRef, Trim};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `trim` using `featureargs::Trim`.
pub(crate) fn wire_add_trim(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Trim = serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_TRIM, e))?;
    let target = resolve_trim_target(doc, eval, &args)?;
    let (tool, curve_refs) = parse_trim_tool(doc, eval, &args)?;
    let op = SurfacingOperation::TrimSurface {
        base_surface: target.patch,
        base_body: target.body.map(Box::new),
        tool,
        keep: parse_trim_keep(&args)?,
    };
    let refs = trim_input_refs(target.geom_ref, curve_refs);
    finalize_with_refs(doc, KIND_TRIM, None, op, refs)
}

fn trim_input_refs(
    body_ref: Option<SurfacingGeometryRef>,
    sketch_curve_refs: Vec<SurfacingGeometryRef>,
) -> SurfacingInputRefs {
    SurfacingInputRefs {
        body_refs: collect_refs([body_ref]),
        sketch_curve_refs,
        ..Default::default()
    }
}

fn resolve_trim_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Trim,
) -> Result<ResolvedSurfaceInput, DomainError> {
    if args.target_face_key.trim().is_empty() && args.target_body_key.trim().is_empty() {
        return resolve_latest_surface_input(doc, eval, KIND_TRIM);
    }
    resolve_canonical_surface(
        doc,
        eval,
        0,
        &args.target_face_key,
        &args.target_body_key,
        KIND_TRIM,
    )
}

fn parse_trim_tool(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Trim,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    if let Some(plane) = parse_explicit_trim_plane(args)? {
        return Ok((plane, Vec::new()));
    }
    if !args.tool_ref.trim().is_empty() {
        return resolve_tool_ref(doc, eval, args);
    }
    if let Some(sk_idx) = args.tool_sketch_index.as_deref().copied() {
        return resolve_sketch_trim_tool(doc, sk_idx, args);
    }
    Err(wire_err(
        KIND_TRIM,
        "origin+normal, toolRef, or toolSketchIndex cutting tool",
    ))
}

fn resolve_sketch_trim_tool(
    doc: &PartDocument,
    sk_idx: i64,
    args: &Trim,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    let direction = parse_vec3_slice(
        args.projection_direction.as_deref(),
        "trim.projectionDirection",
    )?;
    let line = u64::try_from(args.tool_line_index.max(0)).unwrap_or(0);
    let curve = resolve_sketch_curve_input(doc, sk_idx, line, "trim.toolSketchIndex")?;
    Ok((
        SurfaceTrimTool::Curve3D {
            curve: curve.curve,
            direction,
        },
        collect_refs([curve.geom_ref]),
    ))
}

fn parse_explicit_trim_plane(args: &Trim) -> Result<Option<SurfaceTrimTool>, DomainError> {
    let orig = parse_vec3_slice(args.origin.as_deref(), "trim.origin")?;
    let norm = parse_vec3_slice(args.normal.as_deref(), "trim.normal")?;
    match (orig, norm) {
        (Some(origin), Some(normal)) => Ok(Some(SurfaceTrimTool::Plane { origin, normal })),
        (None, None) => Ok(None),
        _ => Err(wire_err(KIND_TRIM, "both origin and normal for plane trim")),
    }
}

fn resolve_tool_ref(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Trim,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    let raw = args.tool_ref.trim();
    if let Ok(plane_ref) = resolve_origin_or_work_plane(doc, raw, "trim.toolRef") {
        let (origin, normal) = plane_frame(doc, eval, plane_ref)?;
        return Ok((SurfaceTrimTool::Plane { origin, normal }, Vec::new()));
    }
    resolve_curve_tool_ref(doc, eval, args, raw)
}

fn resolve_curve_tool_ref(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Trim,
    raw: &str,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    let proj = args.projection_direction.as_deref();
    let direction = parse_vec3_slice(proj, "trim.projectionDirection")?;
    let sel = SurfacingEntityRef {
        reference_key: raw.to_owned(),
        ..Default::default()
    };
    let c = resolve_curve_input(doc, eval, &sel, "trim.toolRef")?;
    let tool = SurfaceTrimTool::Curve3D {
        curve: c.curve,
        direction,
    };
    Ok((tool, collect_refs([c.geom_ref])))
}

fn plane_frame(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    plane_ref: ResolvedPlaneRef,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    match plane_ref {
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xy) => Ok(([0.0; 3], [0.0, 0.0, 1.0])),
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xz) => Ok(([0.0; 3], [0.0, 1.0, 0.0])),
        ResolvedPlaneRef::Origin(HoleOriginPlane::Yz) => Ok(([0.0; 3], [1.0, 0.0, 0.0])),
        ResolvedPlaneRef::WorkPlane(id) => {
            let evaluated = eval.evaluate(doc)?;
            let datum = evaluated
                .datum_plane(id)
                .map_err(|e| wire_err("trim.toolRef", e))?;
            Ok((datum.recipe().origin, datum.normal()))
        }
    }
}

fn parse_trim_keep(args: &Trim) -> Result<TrimKeepRegion, DomainError> {
    match args.trim_mode.trim().to_ascii_lowercase().as_str() {
        "" => Ok(if args.keep_positive {
            TrimKeepRegion::KeepInside
        } else {
            TrimKeepRegion::KeepOutside
        }),
        "keepinside" | "inside" => Ok(TrimKeepRegion::KeepInside),
        "keepoutside" | "outside" => Ok(TrimKeepRegion::KeepOutside),
        "divide" | "both" => Ok(TrimKeepRegion::Divide),
        other => Err(wire_err(
            "trim.trimMode",
            format!("keepInside|keepOutside|divide, got {other:?}"),
        )),
    }
}

/// Parse `features.add` for canonical `extend` using `featureargs::Extend`.
pub(crate) fn wire_add_extend(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Extend = serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_EXTEND, e))?;
    let distance = parse_extend_distance(doc, &args.distance)?;
    let mode = parse_extend_mode(&args.extend_mode, &args.extension_type)?;
    let (target, edge) = resolve_extend_target(doc, eval, &args)?;
    let op = extend_op(target.patch, edge, distance, mode, args.merge);
    let refs = single_body_refs(target.geom_ref);
    finalize_with_refs(doc, KIND_EXTEND, None, op, refs)
}

fn extend_op(
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    distance: f64,
    mode: ExtendMode,
    merge: bool,
) -> SurfacingOperation {
    SurfacingOperation::ExtendSurface {
        base_surface,
        edge,
        distance: Some(distance),
        percent: None,
        mode,
        merge,
    }
}

fn parse_extend_distance(doc: &PartDocument, raw: &str) -> Result<f64, DomainError> {
    let dist = eval_length_expr(doc, raw, "extend.distance")?;
    if !dist.is_finite() || dist <= 0.0 {
        return Err(wire_err(
            "extend.distance",
            format!("positive finite length, got {dist}"),
        ));
    }
    Ok(dist)
}

fn parse_extend_mode(extend_mode: &str, ext_type: &str) -> Result<ExtendMode, DomainError> {
    let primary = extend_mode.trim().to_ascii_lowercase();
    if !primary.is_empty() {
        return parse_primary_extend_mode(&primary);
    }
    match ext_type.trim().to_ascii_lowercase().as_str() {
        "" | "stretched" => Ok(ExtendMode::Linear),
        "natural" => Ok(ExtendMode::Extrapolate),
        other => Err(wire_err(
            "extend.extensionType",
            format!("natural|stretched, got {other:?}"),
        )),
    }
}

fn parse_primary_extend_mode(mode: &str) -> Result<ExtendMode, DomainError> {
    match mode {
        "linear" => Ok(ExtendMode::Linear),
        "extrapolate" | "natural" => Ok(ExtendMode::Extrapolate),
        "circular" => Ok(ExtendMode::Circular),
        "alongedge" => Ok(ExtendMode::AlongEdge),
        "merge" => Ok(ExtendMode::Merge),
        other => Err(wire_err(
            "extend.extendMode",
            format!("linear|extrapolate|circular|alongEdge, got {other:?}"),
        )),
    }
}

fn resolve_extend_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Extend,
) -> Result<(ResolvedSurfaceInput, SurfaceBoundaryEdge), DomainError> {
    let key = first_edge_token(args);
    if let Some(side) = parse_boundary_side(key) {
        let surf = resolve_latest_surface_input(doc, eval, KIND_EXTEND)?;
        return Ok((surf, side));
    }
    if key.is_empty() {
        let surf = resolve_latest_surface_input(doc, eval, KIND_EXTEND)?;
        return Ok((surf, SurfaceBoundaryEdge::UMax));
    }
    resolve_extend_by_key(doc, eval, key)
}

fn first_edge_token(args: &Extend) -> &str {
    args.edge_refs
        .as_deref()
        .and_then(|list| {
            list.iter()
                .map(String::as_str)
                .find(|s| !s.trim().is_empty())
        })
        .unwrap_or(args.edge_ref.as_str())
        .trim()
}

fn parse_boundary_side(token: &str) -> Option<SurfaceBoundaryEdge> {
    match token.to_ascii_lowercase().as_str() {
        "umin" => Some(SurfaceBoundaryEdge::UMin),
        "umax" => Some(SurfaceBoundaryEdge::UMax),
        "vmin" => Some(SurfaceBoundaryEdge::VMin),
        "vmax" => Some(SurfaceBoundaryEdge::VMax),
        _ => None,
    }
}

fn resolve_extend_by_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
) -> Result<(ResolvedSurfaceInput, SurfaceBoundaryEdge), DomainError> {
    if let Ok(surf) = resolve_canonical_surface(doc, eval, 0, key, "", KIND_EXTEND) {
        return Ok((surf, SurfaceBoundaryEdge::UMax));
    }
    let (fid, idx) = find_edge_owner(doc, eval, key)?;
    let surf = resolve_canonical_surface(doc, eval, fid.0, "", "", KIND_EXTEND)?;
    Ok((surf, edge_index_to_side(idx)))
}

fn find_edge_owner(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
) -> Result<(crate::feature::FeatureId, usize), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    for ((fid, _), solid) in evaluated.evaluation().ordered_body_slots() {
        if let Some(i) = edge_key_index(solid, scope, guid, key) {
            return Ok((fid, i));
        }
    }
    Err(wire_err(
        "extend.edgeRef",
        format!("existing surface or edge key {key:?}"),
    ))
}

fn edge_key_index(
    solid: &crate::kernel::NamedSolid,
    scope: &oblikovati_foundation::EvaluationScope,
    guid: oblikovati_foundation::DocumentGuid,
    key: &str,
) -> Option<usize> {
    solid
        .edge_reference_keys(scope, guid)
        .ok()?
        .iter()
        .position(|k| hex_key(k).eq_ignore_ascii_case(key))
}

fn edge_index_to_side(idx: usize) -> SurfaceBoundaryEdge {
    match idx % 4 {
        0 => SurfaceBoundaryEdge::UMin,
        1 => SurfaceBoundaryEdge::UMax,
        2 => SurfaceBoundaryEdge::VMin,
        _ => SurfaceBoundaryEdge::VMax,
    }
}
