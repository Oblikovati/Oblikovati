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
            resolve_work_plane_ref,
        },
    },
    features::{
        feature_args::refuse_unused,
        surfacing_slices::surface_curve::report::visual_curve_refusal,
        wire_helpers::wire_err,
        wire_plane_ref::{ResolvedPlaneRef, resolve_origin_or_work_plane},
        wire_surfacing_refs::{
            ResolvedCurveInput, ResolvedSurfaceInput, collect_refs, eval_length_expr,
            eval_scalar_expr, finalize_with_refs, parse_vec3_slice, resolve_canonical_surface,
            resolve_curve_input, resolve_sketch_curve_input, resolve_sketch_item,
        },
        wire_surfacing_selected::resolve_latest_surface_input,
        wire_surfacing_side::resolve_extend_target,
        wire_trim_regions::trim_regions,
    },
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
    refuse_trim_unused(&args)?;
    let target = resolve_trim_target(doc, eval, &args)?;
    let (tool, tool_refs) = parse_trim_tool(doc, eval, &args)?;
    let (regions, stage_refs) = trim_regions((doc, eval), &args, &tool)?;
    let op = SurfacingOperation::TrimSurface {
        base_surface: target.patch,
        base_body: target.body.map(Box::new),
        tool,
        keep: parse_trim_keep(&args)?,
        regions,
    };
    let refs = trim_input_refs(target.geom_ref, [tool_refs, stage_refs].concat());
    finalize_with_refs(doc, KIND_TRIM, op, refs)
}

fn refuse_trim_unused(args: &Trim) -> Result<(), DomainError> {
    let unused = [
        ("toolBodyIndex", args.tool_body_index.is_some()),
        ("extend", args.extend),
    ];
    refuse_unused(KIND_TRIM, &unused)
}

/// The reference of a cutting plane keeps the trim on that plane when the plane moves.
fn trim_input_refs(
    body_ref: Option<SurfacingGeometryRef>,
    tool_refs: Vec<SurfacingGeometryRef>,
) -> SurfacingInputRefs {
    let is_plane =
        |tool: &SurfacingGeometryRef| matches!(tool, SurfacingGeometryRef::WorkPlane { .. });
    let (face_refs, sketch_curve_refs) = tool_refs.into_iter().partition(is_plane);
    SurfacingInputRefs {
        body_refs: collect_refs([body_ref]),
        face_refs,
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
        let tool = (args.tool_ref.as_str(), projection_direction(args)?);
        return resolve_tool_ref(doc, eval, tool, "trim.toolRef");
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
    let direction = projection_direction(args)?;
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

/// The direction in which the curves of all stages go to the surface.
pub(super) fn projection_direction(args: &Trim) -> Result<Option<[f64; 3]>, DomainError> {
    let direction = args.projection_direction.as_deref();
    parse_vec3_slice(direction, "trim.projectionDirection")
}

/// The cutting tool of a reference: a plane, an edge, or `sketch:<id>/entity/<n>`. A curve goes to
/// the surface along the direction.
pub(super) fn resolve_tool_ref(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (raw, direction): (&str, Option<[f64; 3]>),
    label: &str,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    let raw = raw.trim();
    if let Ok(plane) = resolve_origin_or_work_plane(doc, raw, label) {
        return plane_tool(doc, plane, label);
    }
    let found = match resolve_sketch_item(doc, raw, label) {
        Some(curve) => curve?,
        None => resolve_curve_tool(doc, eval, raw, label)?,
    };
    let curve = found.curve;
    let tool = SurfaceTrimTool::Curve3D { curve, direction };
    Ok((tool, collect_refs([found.geom_ref])))
}

fn plane_tool(
    doc: &PartDocument,
    plane: ResolvedPlaneRef,
    label: &str,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    let reference = plane_reference(doc, plane)?;
    let frame = resolve_work_plane_ref(&doc.to_eval_snapshot(), &reference);
    let (origin, normal) = frame.map_err(|cause| wire_err(label, cause))?;
    Ok((SurfaceTrimTool::Plane { origin, normal }, vec![reference]))
}

fn resolve_curve_tool(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &str,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let sel = SurfacingEntityRef {
        reference_key: raw.to_owned(),
        ..Default::default()
    };
    let found = resolve_curve_input(doc, eval, &sel, label)?;
    refuse_visual_tool(doc, found.geom_ref.as_ref(), label)?;
    Ok(found)
}

fn refuse_visual_tool(
    doc: &PartDocument,
    tool: Option<&SurfacingGeometryRef>,
    label: &str,
) -> Result<(), DomainError> {
    let Some(SurfacingGeometryRef::ModelEdge { feature_id, .. }) = tool else {
        return Ok(());
    };
    let refusal = feature_id.and_then(|id| visual_curve_refusal(doc, id));
    refusal.map_or(Ok(()), |cause| Err(wire_err(label, cause)))
}

pub(super) fn plane_reference(
    doc: &PartDocument,
    plane: ResolvedPlaneRef,
) -> Result<SurfacingGeometryRef, DomainError> {
    let (plane, feature_id) = match plane {
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xy) => ("XY".to_owned(), None),
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xz) => ("XZ".to_owned(), None),
        ResolvedPlaneRef::Origin(HoleOriginPlane::Yz) => ("YZ".to_owned(), None),
        ResolvedPlaneRef::WorkPlane(id) => {
            let feature = doc.features().get(id);
            let feature = feature.map_err(|cause| wire_err("trim.toolRef", cause))?;
            (feature.name().to_owned(), Some(id))
        }
    };
    Ok(SurfacingGeometryRef::WorkPlane { plane, feature_id })
}

fn parse_trim_keep(args: &Trim) -> Result<TrimKeepRegion, DomainError> {
    match args.trim_mode.trim().to_ascii_lowercase().as_str() {
        // The positive side is the one that the normal of the cut points to; "inside" is behind it.
        "" => Ok(if args.keep_positive {
            TrimKeepRegion::KeepOutside
        } else {
            TrimKeepRegion::KeepInside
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
    refuse_unused(KIND_EXTEND, &[("targetRef", !args.target_ref.is_empty())])?;
    let length = parse_extend_length(doc, &args)?;
    let mode = parse_extend_mode(&args.extend_mode, &args.extension_type)?;
    let (target, edge, edge_ref) = resolve_extend_target(doc, eval, &args)?;
    let op = extend_op(target.patch, edge, length, mode, args.merge);
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([target.geom_ref]),
        sketch_curve_refs: collect_refs([edge_ref]),
        ..Default::default()
    };
    finalize_with_refs(doc, KIND_EXTEND, op, refs)
}

fn extend_op(
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    (distance, percent): ExtendLength,
    mode: ExtendMode,
    merge: bool,
) -> SurfacingOperation {
    SurfacingOperation::ExtendSurface {
        base_surface,
        edge,
        distance,
        percent,
        mode,
        merge,
    }
}

/// A distance in cm, or a percentage of the mean length of the surface across the edge.
type ExtendLength = (Option<f64>, Option<f64>);

fn parse_extend_length(doc: &PartDocument, args: &Extend) -> Result<ExtendLength, DomainError> {
    let (distance, percent) = (args.distance.trim(), args.percent.trim());
    if !distance.is_empty() && !percent.is_empty() {
        let got = format!("a distance or a percentage, got {distance:?} and {percent:?}");
        return Err(wire_err("extend.percent", got));
    }
    if percent.is_empty() {
        let length = eval_length_expr(doc, distance, "extend.distance")?;
        return Ok((Some(positive_extension(length, "extend.distance")?), None));
    }
    let part = eval_scalar_expr(doc, percent, "extend.percent")?;
    Ok((None, Some(positive_extension(part, "extend.percent")?)))
}

fn positive_extension(value: f64, field: &str) -> Result<f64, DomainError> {
    if value.is_finite() && value > 0.0 {
        return Ok(value);
    }
    Err(wire_err(
        field,
        format!("a finite value of more than zero, got {value}"),
    ))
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
