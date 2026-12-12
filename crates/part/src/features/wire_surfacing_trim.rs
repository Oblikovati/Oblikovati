// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F06 surface trimming, untrimming, and linear/natural extension (#4253, #4261).
//! Target surfaces resolve via canonical `(FeatureId, ReferenceKey)` selectors, record `reads()`,
//! and supersede the consumed target body in place.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        non_parametric_base::BrepBodyModel,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfaceTrimTool, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, finalize_with_refs, opt_bool, opt_f64, opt_name, opt_serde, opt_usize,
            resolve_curve_value, resolve_surface_field, resolve_target_surface, single_body_refs,
        },
    },
    surfacing::{
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type ParsedSurfacing = (Option<String>, SurfacingOperation, SurfacingInputRefs);

/// Parse `features.add` for F06 trim/untrim/extend surfacing kinds
/// (`trimSurface`, `untrimSurface`, `extendSurface`).
pub(crate) fn wire_add_surfacing_trim(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs) = match kind {
        "trimSurface" => parse_trim_surface(doc, eval, p)?,
        "untrimSurface" => parse_untrim_surface(doc, eval, p)?,
        "extendSurface" => parse_extend_surface(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "surfacing trim/extend kind",
                format!("trimSurface|untrimSurface|extendSurface, got {other:?}"),
            ));
        }
    };
    finalize_with_refs(doc, kind, requested, op, refs)
}

fn parse_trim_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let resolved = resolve_target_surface(doc, eval, p, "trimSurface")?;
    let (tool, curve_refs) = parse_trim_tool(doc, eval, p)?;
    let op = SurfacingOperation::TrimSurface {
        base_surface: resolved.patch,
        base_body: resolved.body.map(Box::new),
        tool,
        keep: parse_keep_region(p)?,
    };
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([resolved.geom_ref]),
        sketch_curve_refs: curve_refs,
        ..Default::default()
    };
    Ok((opt_name(p), op, refs))
}

fn parse_keep_region(p: &Value) -> Result<TrimKeepRegion, DomainError> {
    Ok(p.get("keep")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .map_err(|e| wire_err("trimSurface.keep", e))?
        .unwrap_or(TrimKeepRegion::KeepInside))
}

fn parse_trim_tool(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(SurfaceTrimTool, Vec<SurfacingGeometryRef>), DomainError> {
    let tool_val = p
        .get("tool")
        .ok_or_else(|| wire_err("trimSurface.tool", "uvLoop|curve3D|plane tool"))?;
    if let Some(resolved) = try_parse_curve3d_trim_tool(doc, eval, tool_val)? {
        return Ok(resolved);
    }
    let tool: SurfaceTrimTool =
        serde_json::from_value(tool_val.clone()).map_err(|e| wire_err("trimSurface.tool", e))?;
    Ok((tool, Vec::new()))
}

fn try_parse_curve3d_trim_tool(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    tool_val: &Value,
) -> Result<Option<(SurfaceTrimTool, Vec<SurfacingGeometryRef>)>, DomainError> {
    if tool_val.get("kind").and_then(Value::as_str) != Some("curve3D") {
        return Ok(None);
    }
    let Some(params) = tool_val.get("params") else {
        return Ok(None);
    };
    let Some(cref) = params
        .get("curveRef")
        .or_else(|| params.get("curve"))
        .filter(|c| c.get("controlPoints").is_none())
    else {
        return Ok(None);
    };
    let resolved = resolve_curve_value(doc, eval, cref, "trimSurface.tool.curve")?;
    let tool = SurfaceTrimTool::Curve3D {
        curve: resolved.curve,
        direction: opt_serde(params, "direction"),
    };
    Ok(Some((tool, collect_refs([resolved.geom_ref]))))
}

const UNTRIM_REF_FIELDS: &[&str] = &["baseRef", "targetRef", "body"];
const UNTRIM_KEY_FIELDS: &[&str] = &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"];

fn parse_untrim_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let face_index = opt_usize(p, "faceIndex").unwrap_or(0);
    let (body, refs) = resolve_untrim_body(doc, eval, p)?;
    let op = SurfacingOperation::UntrimSurface {
        body: Box::new(body),
        face_index,
    };
    Ok((opt_name(p), op, refs))
}

fn resolve_untrim_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(BrepBodyModel, SurfacingInputRefs), DomainError> {
    if let Some(body) = parse_inline_untrim_body(p)? {
        return Ok((body, SurfacingInputRefs::default()));
    }
    let resolved = resolve_surface_field(
        doc,
        eval,
        p,
        UNTRIM_REF_FIELDS,
        "targetFeatureId",
        UNTRIM_KEY_FIELDS,
        "untrimSurface",
    )?;
    let body = resolved
        .body
        .unwrap_or_else(|| resolved.patch.to_brep_body_model());
    Ok((body, single_body_refs(resolved.geom_ref)))
}

fn parse_inline_untrim_body(p: &Value) -> Result<Option<BrepBodyModel>, DomainError> {
    let Some(body_val) = p.get("body").filter(|v| v.get("lumps").is_some()) else {
        return Ok(None);
    };
    serde_json::from_value(body_val.clone())
        .map(Some)
        .map_err(|e| wire_err("untrimSurface.body", e))
}

fn parse_extend_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let (distance, percent) = parse_extend_amounts(p)?;
    let resolved = resolve_target_surface(doc, eval, p, "extendSurface")?;
    let op = SurfacingOperation::ExtendSurface {
        base_surface: resolved.patch,
        edge: opt_serde(p, "edge").unwrap_or(SurfaceBoundaryEdge::UMax),
        distance,
        percent,
        mode: opt_serde(p, "mode").unwrap_or(ExtendMode::Linear),
        merge: opt_bool(p, "merge").unwrap_or(false),
    };
    Ok((opt_name(p), op, single_body_refs(resolved.geom_ref)))
}

fn parse_extend_amounts(p: &Value) -> Result<(Option<f64>, Option<f64>), DomainError> {
    let distance = opt_f64(p, "distance");
    let percent = opt_f64(p, "percent");
    if distance.is_none() && percent.is_none() {
        return Err(wire_err(
            "extendSurface",
            "positive distance or percent value",
        ));
    }
    if let Some(d) = distance
        && (!d.is_finite() || d <= 0.0)
    {
        return Err(wire_err("extendSurface.distance", "positive finite length"));
    }
    Ok((distance, percent))
}
