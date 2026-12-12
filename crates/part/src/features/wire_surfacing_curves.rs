// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F03 3D NURBS curves, keypoint curves, section curves, and Class-A blend curves
//! deserializing canonical `oblikovati_api::wire::featureargs::{CvCurve, EditPointCurve, BlendCurve}`
//! (#4250, #4261).
//! Dependent curves (`sectionCurve`, `blendCurve`) resolve parent surfaces and curves via
//! canonical `(FeatureId, ReferenceKey)` selectors and record `reads()`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingCurveKind, SurfacingInputRefs, SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedCurveInput, collect_refs, eval_scalar_expr_or, finalize_with_curve_recipe,
            is_empty_ref, opt_f64, opt_name, opt_str, opt_usize, opt_vec3, parse_canonical_points,
            parse_continuity_str, resolve_curve_input, resolve_required_curve,
            resolve_target_surface, single_body_refs,
        },
    },
    surfacing::{
        NurbsCurve3D,
        blend_curve::{BlendBetweenCurvesOptions, CurveEnd, build_blend_between_curves},
        keypoint_curves::{
            keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
        },
        trim_extend::surface_plane_section_curve,
    },
};
use oblikovati_api::wire::featureargs::{
    BlendCurve, CvCurve, EditPointCurve, KIND_BLEND_CURVE, KIND_CV_CURVE, KIND_EDIT_POINT_CURVE,
    SurfacingEntityRef,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type ParsedSurfacing = (
    Option<String>,
    SurfacingOperation,
    SurfacingInputRefs,
    Option<CurveEditRecipe>,
);

/// Parse `features.add` for F03 curve kinds (`curve3d`, `cvCurve`, `editPointCurve`, `sectionCurve`, `keypointCurve`, `blendCurve`).
pub(crate) fn wire_add_surfacing_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs, recipe) = match kind {
        "curve3d" => parse_curve3d(doc, eval, None, p)?,
        KIND_CV_CURVE => parse_curve3d(doc, eval, Some("cv"), p)?,
        KIND_EDIT_POINT_CURVE => parse_curve3d(doc, eval, Some("editPoint"), p)?,
        "sectionCurve" => parse_curve3d(doc, eval, Some("section"), p)?,
        "keypointCurve" => parse_keypoint_curve(p)?,
        KIND_BLEND_CURVE => parse_blend_curve(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "surfacing curve kind",
                format!(
                    "curve3d|cvCurve|editPointCurve|sectionCurve|keypointCurve|blendCurve, got {other:?}"
                ),
            ));
        }
    };
    finalize_with_curve_recipe(doc, kind, requested, op, refs, recipe)
}

fn parse_curve3d(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    default_mode: Option<&str>,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let mode = opt_str(p, "mode")
        .or(default_mode)
        .map(str::trim)
        .unwrap_or_else(|| infer_curve_mode(p));
    match mode {
        "cv" | KIND_CV_CURVE => build_cv_curve(p),
        "editPoint" | KIND_EDIT_POINT_CURVE | "interpolated" | "interpolate" => {
            build_edit_point_curve(p)
        }
        "section" | "sectionCurve" => build_section_curve(doc, eval, p),
        other => Err(wire_err(
            "curve3d.mode",
            format!("cv|editPoint|section, got {other:?}"),
        )),
    }
}

fn build_cv_curve(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let args: CvCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_CV_CURVE, e))?;
    let pts = parse_canonical_points(args.points, "cvCurve.points")?;
    if pts.len() < 2 {
        return Err(wire_err(KIND_CV_CURVE, "at least 2 points"));
    }
    let deg = resolve_curve_degree(args.degree, pts.len(), "cvCurve.degree")?;
    let curve = match args.knots.filter(|k| !k.is_empty()) {
        Some(k) => NurbsCurve3D::from_explicit(deg, pts, args.weights, k)
            .map_err(|e| wire_err(KIND_CV_CURVE, e))?,
        None => NurbsCurve3D::from_cvs(deg, pts, args.weights)
            .map_err(|e| wire_err(KIND_CV_CURVE, e))?,
    };
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve,
    };
    Ok((opt_name(p), op, SurfacingInputRefs::default(), None))
}

fn build_edit_point_curve(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let args: EditPointCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    let pts = parse_canonical_points(args.points, "editPointCurve.points")?;
    if pts.len() < 2 {
        return Err(wire_err(KIND_EDIT_POINT_CURVE, "at least 2 points"));
    }
    let deg = resolve_curve_degree(args.degree, pts.len(), "editPointCurve.degree")?;
    let curve = NurbsCurve3D::interpolate_edit_points(deg, &pts)
        .map_err(|e| wire_err(KIND_EDIT_POINT_CURVE, e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::EditPointCurve,
        curve,
    };
    Ok((opt_name(p), op, SurfacingInputRefs::default(), None))
}

fn resolve_curve_degree(raw: i64, point_count: usize, label: &str) -> Result<usize, DomainError> {
    if raw < 0 {
        return Err(wire_err(label, format!("non-negative degree, got {raw}")));
    }
    if raw == 0 {
        return Ok(3.min(point_count - 1));
    }
    usize::try_from(raw).map_err(|_| wire_err(label, format!("valid degree, got {raw}")))
}

fn build_section_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let base = resolve_target_surface(doc, eval, p, "curve3d (section)")?;
    let origin = req_vec3(p, "planeOrigin", "curve3d (section)")?;
    let normal = req_vec3(p, "planeNormal", "curve3d (section)")?;
    let degree = opt_usize(p, "degree").unwrap_or(3);
    let samples = opt_usize(p, "samples").unwrap_or(25);
    let curve = surface_plane_section_curve(&base.patch, origin, normal, degree, samples)
        .map_err(|e| wire_err("curve3d (section)", e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::SectionCurve,
        curve,
    };
    let recipe = CurveEditRecipe::Section {
        plane_origin: origin,
        plane_normal: normal,
        degree,
        samples,
    };
    Ok((
        opt_name(p),
        op,
        single_body_refs(base.geom_ref),
        Some(recipe),
    ))
}

fn parse_keypoint_curve(p: &Value) -> Result<ParsedSurfacing, DomainError> {
    let shape = opt_str(p, "shape")
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let curve = match shape.as_str() {
        "" | "line" => build_keypoint_line(p)?,
        "arc" | "arc3point" => build_keypoint_arc(p)?,
        "circle" => build_keypoint_circle(p)?,
        "ellipse" => build_keypoint_ellipse(p)?,
        other => {
            return Err(wire_err(
                "keypointCurve.shape",
                format!("line|arc|circle|ellipse, got {other:?}"),
            ));
        }
    };
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::KeypointCurve,
        curve,
    };
    Ok((opt_name(p), op, SurfacingInputRefs::default(), None))
}

fn build_keypoint_line(p: &Value) -> Result<NurbsCurve3D, DomainError> {
    let p0 = req_vec3(p, "start", "keypointCurve (line)")?;
    let p1 = req_vec3(p, "end", "keypointCurve (line)")?;
    keypoint_line(p0, p1).map_err(|e| wire_err("keypointCurve (line)", e))
}

fn build_keypoint_arc(p: &Value) -> Result<NurbsCurve3D, DomainError> {
    let p0 = req_vec3(p, "start", "keypointCurve (arc)")?;
    let mid = req_vec3(p, "mid", "keypointCurve (arc)")?;
    let p1 = req_vec3(p, "end", "keypointCurve (arc)")?;
    keypoint_arc_three_point(p0, mid, p1).map_err(|e| wire_err("keypointCurve (arc)", e))
}

fn build_keypoint_circle(p: &Value) -> Result<NurbsCurve3D, DomainError> {
    let radius = opt_f64(p, "radius")
        .ok_or_else(|| wire_err("keypointCurve (circle)", "positive radius"))?;
    let center = opt_vec3(p, "center").unwrap_or([0.0; 3]);
    let normal = opt_vec3(p, "normal").unwrap_or([0.0, 0.0, 1.0]);
    keypoint_circle(center, normal, radius).map_err(|e| wire_err("keypointCurve (circle)", e))
}

fn build_keypoint_ellipse(p: &Value) -> Result<NurbsCurve3D, DomainError> {
    let major = req_vec3(p, "majorAxis", "keypointCurve (ellipse)")?;
    let minor = req_vec3(p, "minorAxis", "keypointCurve (ellipse)")?;
    let center = opt_vec3(p, "center").unwrap_or([0.0; 3]);
    keypoint_ellipse(center, major, minor).map_err(|e| wire_err("keypointCurve (ellipse)", e))
}

fn parse_blend_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    let args: BlendCurve =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_BLEND_CURVE, e))?;
    let a = resolve_blend_side(
        doc,
        eval,
        p,
        &args.curve_a,
        &["curveA", "curveARef"],
        "blendCurve.curveA",
    )?;
    let b = resolve_blend_side(
        doc,
        eval,
        p,
        &args.curve_b,
        &["curveB", "curveBRef"],
        "blendCurve.curveB",
    )?;
    let opts = parse_blend_options(doc, &args)?;
    let built = build_blend_between_curves(&a.curve, &b.curve, &opts)
        .map_err(|e| wire_err(KIND_BLEND_CURVE, e))?;
    let op = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::BlendCurve,
        curve: built.curve,
    };
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        op,
        refs,
        Some(CurveEditRecipe::Blend { options: opts }),
    ))
}

fn resolve_blend_side(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    canonical: &SurfacingEntityRef,
    keys: &[&str],
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    if !is_empty_ref(canonical) {
        return resolve_curve_input(doc, eval, canonical, label);
    }
    resolve_required_curve(doc, eval, p, keys, label)
}

fn parse_blend_options(
    doc: &PartDocument,
    args: &BlendCurve,
) -> Result<BlendBetweenCurvesOptions, DomainError> {
    let start_c = parse_continuity_str(&args.continuity_a, "blendCurve.continuityA")?;
    let end_c = parse_continuity_str(&args.continuity_b, "blendCurve.continuityB")?;
    let scale_a = eval_scalar_expr_or(doc, &args.scale_a, 1.0, "blendCurve.scaleA")?;
    let scale_b = eval_scalar_expr_or(doc, &args.scale_b, 1.0, "blendCurve.scaleB")?;
    Ok(BlendBetweenCurvesOptions {
        continuity: None,
        scale: None,
        start_continuity: Some(start_c),
        end_continuity: Some(end_c),
        start_scale: Some(scale_a),
        end_scale: Some(scale_b),
        flip_start: args.flip_a,
        flip_end: args.flip_b,
        end_a: parse_blend_end(&args.at_a, "blendCurve.atA")?,
        end_b: parse_blend_end(&args.at_b, "blendCurve.atB")?,
    })
}

fn parse_blend_end(raw: &str, label: &str) -> Result<Option<CurveEnd>, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => Ok(None),
        "start" => Ok(Some(CurveEnd::Start)),
        "end" => Ok(Some(CurveEnd::End)),
        other => Err(wire_err(label, format!("start|end, got {other:?}"))),
    }
}

fn infer_curve_mode(p: &Value) -> &'static str {
    if p.get("baseSurface").is_some()
        || p.get("baseRef").is_some()
        || p.get("targetFeatureId").is_some()
        || p.get("planeOrigin").is_some()
    {
        return "section";
    }
    "cv"
}

fn req_vec3(p: &Value, key: &str, label: &str) -> Result<[f64; 3], DomainError> {
    let pt = opt_vec3(p, key).ok_or_else(|| wire_err(label, format!("{key} [x, y, z]")))?;
    if pt.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            label,
            format!("finite {key} [x, y, z], got {pt:?}"),
        ));
    }
    Ok(pt)
}
